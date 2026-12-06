//! `softfern-api` binary.
//!
//! ```text
//! softfern-api            Run the HTTP server (default)
//! softfern-api serve      Run the HTTP server
//! softfern-api migrate    Apply database migrations and exit
//! softfern-api healthcheck  Exit 0 if the local server answers /api/v1/health
//! ```

use std::net::SocketAddr;
use std::process::ExitCode;
use std::time::Duration;

use softfern_api::catalog::Catalog;
use softfern_api::config::{Config, LogFormat};
use softfern_api::github::GithubClient;
use softfern_api::{build_state, db, routes, sync};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> ExitCode {
    let command = std::env::args().nth(1).unwrap_or_else(|| "serve".into());

    if command == "healthcheck" {
        return healthcheck().await;
    }

    // Local development convenience: values from `.env` files never override
    // variables that are already set, and production images ship no such file.
    for path in [".env", "services/api/.env"] {
        let _ = dotenvy::from_path(path);
    }

    let config = match Config::from_env() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("configuration error: {error}");
            return ExitCode::FAILURE;
        }
    };
    init_tracing(config.log_format);

    let result = match command.as_str() {
        "serve" => serve(config).await,
        "migrate" => migrate(config).await,
        other => Err(format!(
            "unknown command '{other}'. Expected serve, migrate or healthcheck."
        )),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "fatal error");
            ExitCode::FAILURE
        }
    }
}

fn init_tracing(format: LogFormat) {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        EnvFilter::new("info,tower_http=info,sqlx=warn,hyper=warn,reqwest=warn")
    });
    let builder = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false);
    match format {
        LogFormat::Json => builder.json().flatten_event(true).init(),
        LogFormat::Pretty => builder.init(),
    }
}

async fn migrate(config: Config) -> Result<(), String> {
    let pool = db::connect(&config).map_err(|e| e.to_string())?;
    db::migrate(&pool)
        .await
        .map_err(|e| format!("migration failed: {e}"))?;
    tracing::info!("migrations applied");
    Ok(())
}

async fn serve(config: Config) -> Result<(), String> {
    let catalog = Catalog::load(config.catalog_path.as_deref(), &config.github_org)
        .map_err(|e| e.to_string())?;
    let pool = db::connect(&config).map_err(|e| e.to_string())?;

    // Wait for PostgreSQL (it may still be starting in a fresh deployment).
    let mut attempt = 0;
    while !db::ping(&pool).await {
        attempt += 1;
        if attempt >= 30 {
            return Err("database did not become available within 60 seconds".into());
        }
        tracing::warn!(attempt, "waiting for the database");
        tokio::time::sleep(Duration::from_secs(2)).await;
    }

    if config.run_migrations {
        db::migrate(&pool)
            .await
            .map_err(|e| format!("migration failed: {e}"))?;
        tracing::info!("migrations applied");
    }
    db::apps::sync_catalog(&pool, &catalog, &config.github_org)
        .await
        .map_err(|e| format!("catalog sync failed: {e}"))?;
    tracing::info!(applications = catalog.apps.len(), "catalog loaded");

    let state = build_state(config.clone(), pool.clone()).map_err(|e| e.to_string())?;

    if config.github_sync_enabled {
        let github = GithubClient::new(&config.github_api_url, config.github_token.clone())
            .map_err(|e| e.to_string())?;
        tokio::spawn(sync::run(
            pool.clone(),
            github,
            config.github_sync_interval,
            state.sync.clone(),
        ));
    } else {
        tracing::warn!("GitHub synchronisation is disabled; serving cached releases only");
    }

    let app = routes::router(state).into_make_service_with_connect_info::<SocketAddr>();
    let listener = tokio::net::TcpListener::bind(config.bind_addr)
        .await
        .map_err(|e| e.to_string())?;
    tracing::info!(address = %config.bind_addr, "listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|e| e.to_string())?;
    pool.close().await;
    tracing::info!("shut down");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {}
        () = terminate => {}
    }
}

/// Minimal HTTP probe for container health checks, so the runtime image does
/// not need curl or wget.
async fn healthcheck() -> ExitCode {
    let port = std::env::var("API_PORT")
        .or_else(|_| std::env::var("PORT"))
        .unwrap_or_else(|_| "8080".into());
    let probe = async {
        let mut stream = tokio::net::TcpStream::connect(format!("127.0.0.1:{port}")).await?;
        stream
            .write_all(
                b"GET /api/v1/health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
            )
            .await?;
        let mut buffer = Vec::new();
        stream.read_to_end(&mut buffer).await?;
        Ok::<_, std::io::Error>(buffer.starts_with(b"HTTP/1.1 200"))
    };
    match tokio::time::timeout(Duration::from_secs(3), probe).await {
        Ok(Ok(true)) => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}

//! Liveness and readiness probes.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::db;
use crate::models::{Health, Readiness};
use crate::state::AppState;

/// Liveness: the process is running and serving HTTP.
#[utoipa::path(get, path = "/api/v1/health", tag = "health",
    responses((status = 200, description = "The service is running.", body = Health)))]
pub async fn health() -> Json<Health> {
    Json(Health {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}

/// Readiness: the service can reach PostgreSQL.
///
/// GitHub availability does not affect readiness, because cached release data
/// keeps being served while GitHub is unreachable.
#[utoipa::path(get, path = "/api/v1/ready", tag = "health",
    responses(
        (status = 200, description = "Ready to serve traffic.", body = Readiness),
        (status = 503, description = "The database is unreachable.", body = Readiness),
    ))]
pub async fn ready(State(state): State<AppState>) -> Response {
    if !db::ping(&state.db).await {
        let body = Readiness {
            status: "not_ready",
            database: "unavailable",
            releases_synced_at: None,
        };
        return (StatusCode::SERVICE_UNAVAILABLE, Json(body)).into_response();
    }
    let synced = db::releases::last_synced_at(&state.db)
        .await
        .unwrap_or(None);
    Json(Readiness {
        status: "ready",
        database: "ok",
        releases_synced_at: synced,
    })
    .into_response()
}

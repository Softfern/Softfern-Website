//! Background synchronisation of GitHub releases into the release cache.
//!
//! Requests from website visitors never call GitHub directly: endpoints read
//! the PostgreSQL cache, and this task refreshes it on an interval using
//! conditional requests. When GitHub is unavailable or rate limited, the last
//! successfully synchronised data keeps being served.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use sqlx::PgPool;
use tokio::sync::Notify;

use crate::db;
use crate::github::{
    FetchOutcome, GhRelease, GithubClient, GithubError, is_checksum_file, parse_checksums,
};

/// Summary of one synchronisation run.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SyncReport {
    /// Applications whose releases changed.
    pub updated: usize,
    /// Applications whose releases were unchanged.
    pub unchanged: usize,
    /// Applications whose repository was not found.
    pub missing: usize,
    /// Applications that failed.
    pub failed: usize,
    /// Set when GitHub's rate limit stopped the run early.
    pub rate_limited_until: Option<chrono::DateTime<Utc>>,
}

/// Handle used to request an immediate synchronisation.
#[derive(Debug, Default, Clone)]
pub struct SyncTrigger(Arc<Notify>);

impl SyncTrigger {
    /// Requests a synchronisation as soon as possible.
    pub fn trigger(&self) {
        self.0.notify_one();
    }
}

/// Synchronises releases for every catalog application once.
///
/// `use_etags = false` forces a full refresh (used on startup, so changes in
/// asset classification are applied after a deploy).
pub async fn sync_once(
    pool: &PgPool,
    github: &GithubClient,
    use_etags: bool,
) -> Result<SyncReport, sqlx::Error> {
    let mut report = SyncReport::default();
    for app in db::apps::list_rows(pool).await? {
        if !app.sync_releases {
            continue;
        }
        let etag = if use_etags {
            db::releases::sync_state(pool, app.id).await?.etag
        } else {
            None
        };
        let outcome = github
            .fetch_releases(&app.repository_owner, &app.repository_name, etag.as_deref())
            .await;
        match outcome {
            Ok(FetchOutcome::NotModified) => {
                report.unchanged += 1;
                db::releases::record_sync(pool, app.id, "not_modified", None, None).await?;
            }
            Ok(FetchOutcome::NotFound) => {
                // Missing or private repository: treat as having no releases.
                tracing::warn!(app = %app.slug, "repository not found on GitHub");
                report.missing += 1;
                db::releases::replace_for_app(pool, app.id, &[], &HashMap::new()).await?;
                db::releases::record_sync(pool, app.id, "not_found", None, None).await?;
            }
            Ok(FetchOutcome::Releases { releases, etag }) => {
                let checksums = collect_checksums(github, &releases).await;
                db::releases::replace_for_app(pool, app.id, &releases, &checksums).await?;
                db::releases::record_sync(pool, app.id, "ok", etag.as_deref(), None).await?;
                tracing::info!(app = %app.slug, releases = releases.len(), "synchronised releases");
                report.updated += 1;
            }
            Err(GithubError::RateLimited { reset_at }) => {
                tracing::warn!(app = %app.slug, ?reset_at, "GitHub rate limit reached; keeping cached releases");
                db::releases::record_sync(
                    pool,
                    app.id,
                    "rate_limited",
                    None,
                    Some("GitHub rate limit reached"),
                )
                .await?;
                report.rate_limited_until =
                    reset_at.or_else(|| Some(Utc::now() + chrono::Duration::minutes(15)));
                break;
            }
            Err(error) => {
                tracing::warn!(app = %app.slug, %error, "release synchronisation failed; keeping cached releases");
                db::releases::record_sync(pool, app.id, "error", None, Some(&error.to_string()))
                    .await?;
                report.failed += 1;
            }
        }
    }
    Ok(report)
}

/// Reads checksum files for assets without a GitHub-provided digest.
async fn collect_checksums(
    github: &GithubClient,
    releases: &[GhRelease],
) -> HashMap<i64, HashMap<String, String>> {
    let mut result = HashMap::new();
    for release in releases {
        let needs_checksums = release.assets.iter().any(|a| {
            !is_checksum_file(&a.name)
                && crate::github::digest_sha256(a.digest.as_deref()).is_none()
        });
        if !needs_checksums {
            continue;
        }
        let mut map = HashMap::new();
        for asset in release.assets.iter().filter(|a| is_checksum_file(&a.name)) {
            let fallback = asset
                .name
                .strip_suffix(".sha256")
                .or_else(|| asset.name.strip_suffix(".sha256sum"));
            match github.fetch_checksum_file(asset).await {
                Ok(text) => map.extend(parse_checksums(&text, fallback)),
                Err(error) => {
                    tracing::warn!(asset = %asset.name, %error, "could not read checksum file")
                }
            }
        }
        result.insert(release.id, map);
    }
    result
}

/// Runs synchronisation forever: immediately, then on every interval tick or
/// manual trigger. Backs off until the reset time when rate limited.
pub async fn run(pool: PgPool, github: GithubClient, interval: Duration, trigger: SyncTrigger) {
    let mut first = true;
    loop {
        let report = sync_once(&pool, &github, !first).await;
        first = false;
        let mut wait = interval;
        match report {
            Ok(report) => {
                tracing::info!(?report, "release synchronisation finished");
                if let Some(reset) = report.rate_limited_until {
                    let until_reset =
                        (reset - Utc::now()).to_std().unwrap_or_default() + Duration::from_secs(5);
                    wait = wait.max(until_reset);
                }
            }
            Err(error) => {
                tracing::error!(%error, "release synchronisation could not access the database");
                wait = Duration::from_secs(60).min(interval);
            }
        }
        tokio::select! {
            () = tokio::time::sleep(wait) => {}
            () = trigger.0.notified() => tracing::info!("manual synchronisation requested"),
        }
    }
}

//! Softfern website API.
//!
//! A versioned REST API (`/api/v1`) that serves Softfern application
//! metadata from a local catalog, release data synchronised from GitHub, and
//! documentation metadata from the website's Markdown content.

pub mod catalog;
pub mod config;
pub mod db;
pub mod docs;
pub mod error;
pub mod github;
pub mod middleware;
pub mod models;
pub mod openapi;
pub mod routes;
pub mod state;
pub mod sync;

use std::sync::Arc;

use sqlx::PgPool;

use crate::config::Config;
use crate::docs::DocsIndex;
use crate::middleware::RateLimiter;
use crate::state::AppState;
use crate::sync::SyncTrigger;

/// Builds shared state from configuration and an existing pool.
pub fn build_state(config: Config, db: PgPool) -> Result<AppState, docs::DocsError> {
    let docs = DocsIndex::embedded(&config.site_url)?;
    let rate_limiter = RateLimiter::new(config.rate_limit_per_minute, true);
    Ok(AppState {
        db,
        config: Arc::new(config),
        docs: Arc::new(docs),
        sync: SyncTrigger::default(),
        rate_limiter: Arc::new(rate_limiter),
    })
}

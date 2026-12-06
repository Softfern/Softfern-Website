//! Shared application state.

use std::sync::Arc;

use sqlx::PgPool;

use crate::config::Config;
use crate::docs::DocsIndex;
use crate::middleware::RateLimiter;
use crate::sync::SyncTrigger;

/// State shared by every request handler.
#[derive(Clone)]
pub struct AppState {
    /// Database pool.
    pub db: PgPool,
    /// Configuration.
    pub config: Arc<Config>,
    /// Documentation index.
    pub docs: Arc<DocsIndex>,
    /// Manual synchronisation trigger.
    pub sync: SyncTrigger,
    /// Per-client rate limiter.
    pub rate_limiter: Arc<RateLimiter>,
}

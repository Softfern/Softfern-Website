//! Runtime site settings.

use sqlx::PgPool;

use crate::models::Announcement;

/// Reads the optional announcement. Malformed values are logged and ignored
/// rather than breaking the configuration endpoint.
pub async fn announcement(pool: &PgPool) -> Result<Option<Announcement>, sqlx::Error> {
    let value: Option<sqlx::types::Json<serde_json::Value>> =
        sqlx::query_scalar("SELECT value FROM site_settings WHERE key = 'announcement'")
            .fetch_optional(pool)
            .await?;
    let Some(sqlx::types::Json(value)) = value else {
        return Ok(None);
    };
    if value.is_null() {
        return Ok(None);
    }
    match serde_json::from_value::<Announcement>(value) {
        Ok(announcement) if !announcement.message.trim().is_empty() => Ok(Some(announcement)),
        Ok(_) => Ok(None),
        Err(error) => {
            tracing::warn!(%error, "ignoring malformed announcement setting");
            Ok(None)
        }
    }
}

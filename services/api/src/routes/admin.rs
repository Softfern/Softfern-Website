//! Administrative endpoints, protected by a bearer token.
//!
//! These are disabled entirely (404) unless `ADMIN_TOKEN` is configured.

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};

use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::state::AppState;

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn authorize(state: &AppState, headers: &HeaderMap) -> ApiResult<()> {
    let Some(expected) = &state.config.admin_token else {
        return Err(ApiError::NotFound(
            "No such endpoint. See /api/v1/openapi.json.".into(),
        ));
    };
    let provided = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(ApiError::Unauthorized)?;
    if constant_time_eq(provided.trim().as_bytes(), expected.expose().as_bytes()) {
        Ok(())
    } else {
        Err(ApiError::Unauthorized)
    }
}

/// Requests an immediate GitHub release synchronisation, for example from a
/// release workflow. Returns immediately; the sync runs in the background.
#[utoipa::path(post, path = "/api/v1/admin/sync", tag = "admin",
    security(("bearer" = [])),
    responses(
        (status = 202, description = "Synchronisation scheduled."),
        (status = 401, description = "Missing or invalid token.", body = ErrorBody),
        (status = 404, description = "Admin endpoints are disabled.", body = ErrorBody),
    ))]
pub async fn sync(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Response> {
    authorize(&state, &headers)?;
    state.sync.trigger();
    Ok((
        StatusCode::ACCEPTED,
        Json(serde_json::json!({ "data": { "status": "scheduled" } })),
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use super::constant_time_eq;

    #[test]
    fn compares_tokens() {
        assert!(constant_time_eq(b"abc", b"abc"));
        assert!(!constant_time_eq(b"abc", b"abd"));
        assert!(!constant_time_eq(b"abc", b"abcd"));
    }
}

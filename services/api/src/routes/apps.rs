//! Application endpoints.

use axum::extract::State;
use axum::response::Response;
use serde::Deserialize;
use utoipa::IntoParams;

use super::{ApiPath, ApiQuery, cached, validate_slug};
use crate::db;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::models::{AppKind, Application, Data};
use crate::state::AppState;

/// Filters for the application list.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub struct AppFilter {
    /// Only return applications or libraries.
    pub kind: Option<AppKind>,
}

/// Lists Softfern applications and libraries in catalog order.
#[utoipa::path(get, path = "/api/v1/apps", tag = "applications", params(AppFilter),
    responses(
        (status = 200, description = "All configured applications.", body = Data<Vec<Application>>),
        (status = 400, description = "Invalid filter.", body = ErrorBody),
    ))]
pub async fn list(
    State(state): State<AppState>,
    ApiQuery(filter): ApiQuery<AppFilter>,
) -> ApiResult<Response> {
    let mut apps = db::apps::list(&state.db).await?;
    if let Some(kind) = filter.kind {
        apps.retain(|a| a.kind == kind);
    }
    Ok(cached(60, Data { data: apps }))
}

/// Returns one application.
#[utoipa::path(get, path = "/api/v1/apps/{slug}", tag = "applications",
    params(("slug" = String, Path, description = "Application slug", example = "softfern-notes")),
    responses(
        (status = 200, description = "The application.", body = Data<Application>),
        (status = 400, description = "Invalid slug.", body = ErrorBody),
        (status = 404, description = "Unknown application.", body = ErrorBody),
    ))]
pub async fn show(
    State(state): State<AppState>,
    ApiPath(slug): ApiPath<String>,
) -> ApiResult<Response> {
    validate_slug(&slug)?;
    let app = db::apps::find(&state.db, &slug)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("Application '{slug}' was not found.")))?;
    Ok(cached(60, Data { data: app }))
}

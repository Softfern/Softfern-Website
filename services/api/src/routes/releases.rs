//! Release endpoints.

use axum::extract::State;
use axum::response::Response;
use serde::Deserialize;
use utoipa::IntoParams;

use super::{ApiPath, ApiQuery, cached, validate_slug, validate_version};
use crate::db;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::models::{Data, PageParams, Paginated, Pagination, Release};
use crate::state::AppState;

/// Release list parameters.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub struct ReleaseQuery {
    /// Page number, starting at 1.
    #[param(minimum = 1, default = 1)]
    pub page: Option<u32>,
    /// Items per page (1–100).
    #[param(minimum = 1, maximum = 100, default = 20)]
    pub per_page: Option<u32>,
    /// Filter by application slug.
    pub app: Option<String>,
    /// Include prereleases (default `true`).
    pub prerelease: Option<bool>,
}

/// Lists releases across all applications, newest first.
#[utoipa::path(get, path = "/api/v1/releases", tag = "releases", params(ReleaseQuery),
    responses(
        (status = 200, description = "A page of releases.", body = Paginated<Release>),
        (status = 400, description = "Invalid parameters.", body = ErrorBody),
    ))]
pub async fn list(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<ReleaseQuery>,
) -> ApiResult<Response> {
    if let Some(app) = &query.app {
        validate_slug(app)?;
    }
    page(
        &state,
        query.app.as_deref(),
        query.prerelease.unwrap_or(true),
        PageParams {
            page: query.page,
            per_page: query.per_page,
        },
    )
    .await
}

/// Release list parameters for one application.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub struct AppReleaseQuery {
    /// Page number, starting at 1.
    #[param(minimum = 1, default = 1)]
    pub page: Option<u32>,
    /// Items per page (1–100).
    #[param(minimum = 1, maximum = 100, default = 20)]
    pub per_page: Option<u32>,
    /// Include prereleases (default `true`).
    pub prerelease: Option<bool>,
}

/// Lists releases of one application, newest first.
#[utoipa::path(get, path = "/api/v1/releases/{app}", tag = "releases",
    params(("app" = String, Path, description = "Application slug", example = "softfern-notes"), AppReleaseQuery),
    responses(
        (status = 200, description = "A page of releases.", body = Paginated<Release>),
        (status = 400, description = "Invalid parameters.", body = ErrorBody),
        (status = 404, description = "Unknown application.", body = ErrorBody),
    ))]
pub async fn list_for_app(
    State(state): State<AppState>,
    ApiPath(app): ApiPath<String>,
    ApiQuery(query): ApiQuery<AppReleaseQuery>,
) -> ApiResult<Response> {
    validate_slug(&app)?;
    if db::apps::find_row(&state.db, &app).await?.is_none() {
        return Err(ApiError::NotFound(format!(
            "Application '{app}' was not found."
        )));
    }
    page(
        &state,
        Some(&app),
        query.prerelease.unwrap_or(true),
        PageParams {
            page: query.page,
            per_page: query.per_page,
        },
    )
    .await
}

async fn page(
    state: &AppState,
    app: Option<&str>,
    prerelease: bool,
    params: PageParams,
) -> ApiResult<Response> {
    let (page, per_page, offset) = params.resolve()?;
    let (rows, total) = db::releases::list(&state.db, app, prerelease, per_page, offset).await?;
    let data = db::releases::with_assets(&state.db, rows).await?;
    Ok(cached(
        60,
        Paginated {
            data,
            pagination: Pagination::new(page, per_page, total),
        },
    ))
}

/// Returns one release by tag (`v0.1.0`) or version (`0.1.0`).
#[utoipa::path(get, path = "/api/v1/releases/{app}/{version}", tag = "releases",
    params(
        ("app" = String, Path, description = "Application slug", example = "softfern-notes"),
        ("version" = String, Path, description = "Tag or version", example = "v0.1.0"),
    ),
    responses(
        (status = 200, description = "The release.", body = Data<Release>),
        (status = 400, description = "Invalid parameters.", body = ErrorBody),
        (status = 404, description = "Unknown application or release.", body = ErrorBody),
    ))]
pub async fn show(
    State(state): State<AppState>,
    ApiPath((app, version)): ApiPath<(String, String)>,
) -> ApiResult<Response> {
    validate_slug(&app)?;
    validate_version(&version)?;
    let row = db::apps::find_row(&state.db, &app)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("Application '{app}' was not found.")))?;
    let release = db::releases::find_by_version(&state.db, row.id, &version)
        .await?
        .ok_or_else(|| {
            ApiError::NotFound(format!("Release '{version}' of '{app}' was not found."))
        })?;
    let release = db::releases::with_assets(&state.db, vec![release])
        .await?
        .pop()
        .ok_or_else(|| ApiError::Internal("release vanished".into()))?;
    Ok(cached(300, Data { data: release }))
}

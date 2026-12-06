//! Documentation metadata endpoints.

use axum::extract::State;
use axum::response::Response;
use serde::Deserialize;
use utoipa::IntoParams;

use super::{ApiQuery, cached};
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::models::{Data, DocCategory, DocPage};
use crate::state::AppState;

/// Documentation filters.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub struct DocsFilter {
    /// Only pages in this category.
    pub category: Option<String>,
}

/// Lists documentation pages.
#[utoipa::path(get, path = "/api/v1/docs", tag = "documentation", params(DocsFilter),
    responses(
        (status = 200, description = "Documentation pages in navigation order.", body = Data<Vec<DocPage>>),
        (status = 404, description = "Unknown category.", body = ErrorBody),
    ))]
pub async fn list(
    State(state): State<AppState>,
    ApiQuery(filter): ApiQuery<DocsFilter>,
) -> ApiResult<Response> {
    let pages: Vec<DocPage> = match &filter.category {
        None => state.docs.pages.clone(),
        Some(category) => {
            if !state.docs.categories.iter().any(|c| &c.slug == category) {
                return Err(ApiError::NotFound(format!(
                    "Documentation category '{category}' was not found."
                )));
            }
            state
                .docs
                .pages
                .iter()
                .filter(|p| &p.category == category)
                .cloned()
                .collect()
        }
    };
    Ok(cached(3600, Data { data: pages }))
}

/// Lists documentation categories.
#[utoipa::path(get, path = "/api/v1/docs/categories", tag = "documentation",
    responses((status = 200, description = "Documentation categories.", body = Data<Vec<DocCategory>>)))]
pub async fn categories(State(state): State<AppState>) -> Response {
    cached(
        3600,
        Data {
            data: state.docs.categories.clone(),
        },
    )
}

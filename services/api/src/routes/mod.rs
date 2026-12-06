//! HTTP routes for `/api/v1`.

pub mod admin;
pub mod apps;
pub mod config;
pub mod docs;
pub mod downloads;
pub mod health;
pub mod releases;

use std::time::Duration;

use axum::extract::FromRequestParts;
use axum::http::{HeaderName, HeaderValue, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router, middleware as axum_mw};
use tower::ServiceBuilder;
use tower_http::compression::CompressionLayer;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::{DefaultOnResponse, TraceLayer};
use tracing::Level;

use crate::catalog::is_valid_slug;
use crate::error::ApiError;
use crate::middleware::rate_limit;
use crate::openapi;
use crate::state::AppState;

/// Query extractor that reports failures in the standard error format.
#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Query), rejection(ApiError))]
pub struct ApiQuery<T>(pub T);

/// Path extractor that reports failures in the standard error format.
#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Path), rejection(ApiError))]
pub struct ApiPath<T>(pub T);

/// Validates an application slug path parameter.
pub fn validate_slug(slug: &str) -> Result<(), ApiError> {
    if is_valid_slug(slug) {
        Ok(())
    } else {
        Err(ApiError::BadRequest(
            "Application slugs contain only lowercase letters, digits and hyphens.".into(),
        ))
    }
}

/// Validates a version or tag path parameter.
pub fn validate_version(version: &str) -> Result<(), ApiError> {
    let valid = !version.is_empty()
        && version.len() <= 64
        && version.starts_with(|c: char| c.is_ascii_alphanumeric())
        && version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'));
    if valid {
        Ok(())
    } else {
        Err(ApiError::BadRequest("Invalid version.".into()))
    }
}

/// Adds a public cache header to a JSON response.
pub fn cached<T: serde::Serialize>(max_age: u32, body: T) -> Response {
    let mut response = Json(body).into_response();
    let value = format!(
        "public, max-age={max_age}, stale-while-revalidate={}",
        max_age * 5
    );
    if let Ok(value) = HeaderValue::from_str(&value) {
        response.headers_mut().insert(header::CACHE_CONTROL, value);
    }
    response
}

async fn not_found() -> ApiError {
    ApiError::NotFound("No such endpoint. See /api/v1/openapi.json.".into())
}

async fn index(axum::extract::State(state): axum::extract::State<AppState>) -> Response {
    let base = &state.config.public_api_url;
    cached(
        3600,
        serde_json::json!({
            "name": "Softfern API",
            "version": env!("CARGO_PKG_VERSION"),
            "documentation": format!("{}/docs/api/overview", state.config.site_url),
            "openapi": format!("{base}/api/v1/openapi.json"),
        }),
    )
}

/// Builds the complete router with middleware.
pub fn router(state: AppState) -> Router {
    let request_id = HeaderName::from_static("x-request-id");

    let v1 = Router::new()
        .route("/apps", get(apps::list))
        .route("/apps/{slug}", get(apps::show))
        .route("/downloads", get(downloads::list))
        .route("/downloads/{app}", get(downloads::show))
        .route("/releases", get(releases::list))
        .route("/releases/{app}", get(releases::list_for_app))
        .route("/releases/{app}/{version}", get(releases::show))
        .route("/docs", get(docs::list))
        .route("/docs/categories", get(docs::categories))
        .route("/config", get(config::show))
        .route("/admin/sync", post(admin::sync))
        .route_layer(axum_mw::from_fn_with_state(state.clone(), rate_limit))
        // Health checks are exempt from rate limiting.
        .route("/health", get(health::health))
        .route("/ready", get(health::ready))
        .route("/openapi.json", get(openapi::serve));

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(
            state
                .config
                .cors_allowed_origins
                .iter()
                .filter_map(|o| HeaderValue::from_str(o).ok()),
        ))
        .allow_methods([Method::GET, Method::HEAD, Method::OPTIONS])
        .allow_headers([header::ACCEPT, header::CONTENT_TYPE])
        .max_age(Duration::from_secs(3600));

    let middleware = ServiceBuilder::new()
        .layer(SetRequestIdLayer::new(request_id.clone(), MakeRequestUuid))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|request: &axum::http::Request<_>| {
                    let id = request.headers().get("x-request-id").and_then(|v| v.to_str().ok()).unwrap_or("-");
                    // Only method, path and request id are logged: no query strings or headers.
                    tracing::info_span!("request", method = %request.method(), path = %request.uri().path(), request_id = %id)
                })
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .layer(PropagateRequestIdLayer::new(request_id))
        .layer(TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, Duration::from_secs(15)))
        .layer(RequestBodyLimitLayer::new(16 * 1024))
        .layer(CompressionLayer::new())
        .layer(cors)
        .layer(SetResponseHeaderLayer::overriding(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")))
        .layer(SetResponseHeaderLayer::overriding(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY")))
        .layer(SetResponseHeaderLayer::overriding(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer")))
        .layer(SetResponseHeaderLayer::overriding(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static("default-src 'none'; frame-ancestors 'none'"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(header::CACHE_CONTROL, HeaderValue::from_static("no-store")));

    Router::new()
        .route("/", get(index))
        .nest("/api/v1", v1)
        .fallback(not_found)
        .layer(middleware)
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_validation() {
        assert!(validate_version("v0.1.0").is_ok());
        assert!(validate_version("1.0.0-beta.1+build").is_ok());
        assert!(validate_version("../etc").is_err());
        assert!(validate_version("").is_err());
        assert!(validate_version(&"1".repeat(65)).is_err());
    }
}

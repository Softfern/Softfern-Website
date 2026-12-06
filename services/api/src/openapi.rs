//! OpenAPI 3.1 description of the API, served at `/api/v1/openapi.json`.

use axum::extract::State;
use axum::response::Response;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::openapi::server::Server;
use utoipa::{Modify, OpenApi};

use crate::error::{ErrorBody, ErrorDetail};
use crate::models::*;
use crate::routes::{self, cached};
use crate::state::AppState;

struct BearerAuth;

impl Modify for BearerAuth {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearer",
            SecurityScheme::Http(HttpBuilder::new().scheme(HttpAuthScheme::Bearer).build()),
        );
    }
}

/// The OpenAPI document.
#[derive(OpenApi)]
#[openapi(
    info(
        title = "Softfern API",
        description = "Public, read-only API for Softfern applications, releases, downloads and documentation metadata. \
            Release data is synchronised from GitHub Releases, the authoritative source. No authentication is required \
            for public endpoints.",
        license(name = "MIT", identifier = "MIT"),
    ),
    paths(
        routes::health::health,
        routes::health::ready,
        routes::apps::list,
        routes::apps::show,
        routes::downloads::list,
        routes::downloads::show,
        routes::releases::list,
        routes::releases::list_for_app,
        routes::releases::show,
        routes::docs::list,
        routes::docs::categories,
        routes::config::show,
        routes::admin::sync,
    ),
    components(schemas(
        ErrorBody, ErrorDetail, Application, Platform, Repository, Screenshot, Requirement, InstallGuide, Package,
        Release, ReleaseSummary, Asset, AppDownloads, AppDownloadsDetail, AppRef, DocPage, DocCategory, SiteConfig,
        GithubInfo, Announcement, Health, Readiness, Pagination, Os, Arch, AppKind, AppStatus, AssetKind,
    )),
    modifiers(&BearerAuth),
    tags(
        (name = "health", description = "Liveness and readiness probes."),
        (name = "applications", description = "Softfern applications and libraries."),
        (name = "downloads", description = "Official release files hosted on GitHub."),
        (name = "releases", description = "Releases and changelogs synchronised from GitHub."),
        (name = "documentation", description = "Documentation page metadata."),
        (name = "site", description = "Public site configuration."),
        (name = "admin", description = "Operational endpoints. Disabled unless ADMIN_TOKEN is set."),
    )
)]
pub struct ApiDoc;

/// Builds the document with the configured public server URL.
pub fn document(public_api_url: &str) -> utoipa::openapi::OpenApi {
    let mut doc = ApiDoc::openapi();
    doc.info.version = env!("CARGO_PKG_VERSION").to_owned();
    doc.servers = Some(vec![Server::new(public_api_url)]);
    doc
}

/// Serves the OpenAPI document.
pub async fn serve(State(state): State<AppState>) -> Response {
    cached(3600, document(&state.config.public_api_url))
}

#[cfg(test)]
mod tests {
    use super::document;

    #[test]
    fn document_lists_all_public_paths() {
        let doc = document("https://api.softfern.sumox.net");
        let json = serde_json::to_value(&doc).unwrap();
        let paths = json["paths"].as_object().unwrap();
        for path in [
            "/api/v1/health",
            "/api/v1/ready",
            "/api/v1/apps",
            "/api/v1/apps/{slug}",
            "/api/v1/downloads",
            "/api/v1/downloads/{app}",
            "/api/v1/releases",
            "/api/v1/releases/{app}",
            "/api/v1/releases/{app}/{version}",
            "/api/v1/docs",
            "/api/v1/docs/categories",
            "/api/v1/config",
        ] {
            assert!(paths.contains_key(path), "missing {path}");
        }
    }
}

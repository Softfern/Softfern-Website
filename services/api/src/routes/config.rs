//! Public site configuration.

use axum::extract::State;
use axum::response::Response;

use super::cached;
use crate::db;
use crate::error::ApiResult;
use crate::models::{Data, GithubInfo, SiteConfig};
use crate::state::AppState;

/// Returns public site configuration. Contains no secrets.
#[utoipa::path(get, path = "/api/v1/config", tag = "site",
    responses((status = 200, description = "Site configuration.", body = Data<SiteConfig>)))]
pub async fn show(State(state): State<AppState>) -> ApiResult<Response> {
    let announcement = db::settings::announcement(&state.db).await?;
    let synced = db::releases::last_synced_at(&state.db).await?;
    let config = &state.config;
    Ok(cached(
        60,
        Data {
            data: SiteConfig {
                name: "Softfern".into(),
                slogan: "Simple software for everyone.".into(),
                description: "Open-source applications built with simplicity, performance, and reliability in mind.".into(),
                site_url: config.site_url.clone(),
                api_url: config.public_api_url.clone(),
                github: GithubInfo {
                    organization: config.github_org.clone(),
                    url: format!("https://github.com/{}", config.github_org),
                },
                license: "MIT".into(),
                announcement,
                releases_synced_at: synced,
            },
        },
    ))
}

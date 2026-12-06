//! Download endpoints.
//!
//! Download URLs always point to the official GitHub release assets. When an
//! application has no release, `release` is `null` and `assets` is empty; the
//! API never fabricates download links.

use std::collections::HashMap;

use axum::extract::State;
use axum::response::Response;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use super::{ApiPath, ApiQuery, cached, validate_slug, validate_version};
use crate::db::{self, releases::ReleaseRow};
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::models::{AppDownloads, AppDownloadsDetail, AppRef, Arch, Asset, AssetKind, Data, Os};
use crate::state::AppState;

/// Asset filters.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub struct DownloadFilter {
    /// Only assets for this operating system.
    pub os: Option<Os>,
    /// Only assets for this architecture.
    pub arch: Option<Arch>,
}

/// Parameters for one application's downloads.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub struct AppDownloadQuery {
    /// Only assets for this operating system.
    pub os: Option<Os>,
    /// Only assets for this architecture.
    pub arch: Option<Arch>,
    /// A specific tag or version instead of the latest release.
    pub version: Option<String>,
}

fn split_assets(
    assets: Vec<Asset>,
    os: Option<Os>,
    arch: Option<Arch>,
) -> (Vec<Asset>, Vec<Asset>) {
    let (checksums, files): (Vec<Asset>, Vec<Asset>) = assets
        .into_iter()
        .partition(|a| a.kind == AssetKind::Checksum);
    let files = files
        .into_iter()
        .filter(|a| os.is_none_or(|os| a.os == Some(os)))
        .filter(|a| arch.is_none_or(|arch| a.architecture == Some(arch)))
        .collect();
    (files, checksums)
}

fn build(
    app: AppRef,
    release: Option<ReleaseRow>,
    assets: &mut HashMap<Uuid, Vec<Asset>>,
    os: Option<Os>,
    arch: Option<Arch>,
) -> AppDownloads {
    match release {
        None => AppDownloads {
            app,
            release: None,
            assets: Vec::new(),
            checksum_files: Vec::new(),
        },
        Some(row) => {
            let (files, checksums) =
                split_assets(assets.remove(&row.id).unwrap_or_default(), os, arch);
            AppDownloads {
                app,
                release: Some(row.to_summary()),
                assets: files,
                checksum_files: checksums,
            }
        }
    }
}

/// Latest downloads for every application.
#[utoipa::path(get, path = "/api/v1/downloads", tag = "downloads", params(DownloadFilter),
    responses(
        (status = 200, description = "Latest release files per application.", body = Data<Vec<AppDownloads>>),
        (status = 400, description = "Invalid filter.", body = ErrorBody),
    ))]
pub async fn list(
    State(state): State<AppState>,
    ApiQuery(filter): ApiQuery<DownloadFilter>,
) -> ApiResult<Response> {
    let apps = db::apps::list_rows(&state.db).await?;
    let ids: Vec<Uuid> = apps.iter().map(|a| a.id).collect();
    let mut latest: HashMap<Uuid, ReleaseRow> = db::releases::latest_for(&state.db, &ids)
        .await?
        .into_iter()
        .map(|r| (r.application_id, r))
        .collect();
    let release_ids: Vec<Uuid> = latest.values().map(|r| r.id).collect();
    let mut assets = db::releases::assets_for(&state.db, &release_ids).await?;

    let data = apps
        .iter()
        .map(|app| {
            build(
                app.to_ref(),
                latest.remove(&app.id),
                &mut assets,
                filter.os,
                filter.arch,
            )
        })
        .collect::<Vec<_>>();
    Ok(cached(60, Data { data }))
}

/// Downloads for one application, with the list of other releases.
#[utoipa::path(get, path = "/api/v1/downloads/{app}", tag = "downloads",
    params(("app" = String, Path, description = "Application slug", example = "softfern-calc"), AppDownloadQuery),
    responses(
        (status = 200, description = "Release files for the application.", body = Data<AppDownloadsDetail>),
        (status = 400, description = "Invalid parameters.", body = ErrorBody),
        (status = 404, description = "Unknown application or version.", body = ErrorBody),
    ))]
pub async fn show(
    State(state): State<AppState>,
    ApiPath(slug): ApiPath<String>,
    ApiQuery(query): ApiQuery<AppDownloadQuery>,
) -> ApiResult<Response> {
    validate_slug(&slug)?;
    let app = db::apps::find_row(&state.db, &slug)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("Application '{slug}' was not found.")))?;

    let selected = match &query.version {
        Some(version) => {
            validate_version(version)?;
            Some(
                db::releases::find_by_version(&state.db, app.id, version)
                    .await?
                    .ok_or_else(|| {
                        ApiError::NotFound(format!(
                            "Release '{version}' of '{slug}' was not found."
                        ))
                    })?,
            )
        }
        None => db::releases::latest_for(&state.db, &[app.id]).await?.pop(),
    };

    let (all, _) = db::releases::list(&state.db, Some(&slug), true, 100, 0).await?;
    let other_releases = all
        .iter()
        .filter(|r| selected.as_ref().is_none_or(|s| s.id != r.id))
        .map(ReleaseRow::to_summary)
        .collect();

    let release_ids: Vec<Uuid> = selected.iter().map(|r| r.id).collect();
    let mut assets = db::releases::assets_for(&state.db, &release_ids).await?;
    let current = build(app.to_ref(), selected, &mut assets, query.os, query.arch);
    Ok(cached(
        60,
        Data {
            data: AppDownloadsDetail {
                current,
                other_releases,
            },
        },
    ))
}

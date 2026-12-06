//! Release cache queries.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::github::{self, GhRelease};
use crate::models::{Arch, Asset, AssetKind, Os, Release, ReleaseSummary};

/// A release row joined with its application.
#[derive(Debug, Clone, FromRow)]
pub struct ReleaseRow {
    /// Primary key.
    pub id: Uuid,
    /// Application id.
    pub application_id: Uuid,
    /// Application slug.
    pub app_slug: String,
    /// Application name.
    pub app_name: String,
    /// Tag.
    pub tag_name: String,
    /// Version.
    pub version: String,
    /// Title.
    pub name: Option<String>,
    /// Markdown body.
    pub body: String,
    /// GitHub URL.
    pub html_url: String,
    /// Prerelease flag.
    pub is_prerelease: bool,
    /// Publication time.
    pub published_at: DateTime<Utc>,
}

impl ReleaseRow {
    /// Converts to a summary.
    pub fn to_summary(&self) -> ReleaseSummary {
        ReleaseSummary {
            app_slug: self.app_slug.clone(),
            app_name: self.app_name.clone(),
            tag: self.tag_name.clone(),
            version: self.version.clone(),
            title: self
                .name
                .clone()
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| self.tag_name.clone()),
            published_at: self.published_at,
            prerelease: self.is_prerelease,
            summary: github::summarize_markdown(&self.body),
            html_url: self.html_url.clone(),
        }
    }

    /// Converts to a full release with the given assets.
    pub fn into_release(self, assets: Vec<Asset>) -> Release {
        Release {
            summary: self.to_summary(),
            body: self.body,
            assets,
        }
    }
}

#[derive(Debug, FromRow)]
struct AssetRow {
    release_id: Uuid,
    name: String,
    label: String,
    os: Option<String>,
    architecture: Option<String>,
    kind: String,
    size_bytes: i64,
    content_type: Option<String>,
    download_url: String,
    sha256: Option<String>,
    download_count: i64,
}

impl From<AssetRow> for Asset {
    fn from(row: AssetRow) -> Self {
        Self {
            name: row.name,
            label: row.label,
            os: row.os.as_deref().and_then(Os::parse),
            architecture: row.architecture.as_deref().and_then(Arch::parse),
            kind: AssetKind::parse(&row.kind),
            size_bytes: row.size_bytes,
            content_type: row.content_type,
            download_url: row.download_url,
            sha256: row.sha256,
            download_count: row.download_count,
        }
    }
}

macro_rules! release_select {
    () => {
        "SELECT r.id, r.application_id, a.slug AS app_slug, a.name AS app_name, r.tag_name, \
         r.version, r.name, r.body, r.html_url, r.is_prerelease, r.published_at \
         FROM releases r JOIN applications a ON a.id = r.application_id "
    };
}

macro_rules! release_filter {
    () => {
        " WHERE ($1::text IS NULL OR a.slug = $1) AND ($2 OR NOT r.is_prerelease) "
    };
}

/// The latest release per application: the newest stable release, or the
/// newest prerelease when no stable release exists.
pub async fn latest_for(pool: &PgPool, app_ids: &[Uuid]) -> Result<Vec<ReleaseRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT DISTINCT ON (r.application_id) r.id, r.application_id, a.slug AS app_slug, a.name AS app_name, \
         r.tag_name, r.version, r.name, r.body, r.html_url, r.is_prerelease, r.published_at \
         FROM releases r JOIN applications a ON a.id = r.application_id \
         WHERE r.application_id = ANY($1) \
         ORDER BY r.application_id, r.is_prerelease ASC, r.published_at DESC",
    )
    .bind(app_ids)
    .fetch_all(pool)
    .await
}

/// Paginated releases across applications, newest first.
pub async fn list(
    pool: &PgPool,
    app_slug: Option<&str>,
    include_prereleases: bool,
    limit: u32,
    offset: i64,
) -> Result<(Vec<ReleaseRow>, i64), sqlx::Error> {
    let rows = sqlx::query_as(concat!(
        release_select!(),
        release_filter!(),
        "ORDER BY r.published_at DESC, r.id LIMIT $3 OFFSET $4"
    ))
    .bind(app_slug)
    .bind(include_prereleases)
    .bind(i64::from(limit))
    .bind(offset)
    .fetch_all(pool)
    .await?;
    let total: i64 = sqlx::query_scalar(concat!(
        "SELECT COUNT(*) FROM releases r JOIN applications a ON a.id = r.application_id",
        release_filter!()
    ))
    .bind(app_slug)
    .bind(include_prereleases)
    .fetch_one(pool)
    .await?;
    Ok((rows, total))
}

/// Finds a release by tag (`v0.1.0`) or version (`0.1.0`).
pub async fn find_by_version(
    pool: &PgPool,
    app_id: Uuid,
    version: &str,
) -> Result<Option<ReleaseRow>, sqlx::Error> {
    let normalized = github::version_from_tag(version);
    sqlx::query_as(concat!(
        release_select!(),
        "WHERE r.application_id = $1 AND (r.tag_name = $2 OR r.version = $3) ORDER BY (r.tag_name = $2) DESC LIMIT 1"
    ))
    .bind(app_id)
    .bind(version)
    .bind(normalized)
    .fetch_optional(pool)
    .await
}

/// Loads assets for the given releases, grouped by release id.
pub async fn assets_for(
    pool: &PgPool,
    release_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<Asset>>, sqlx::Error> {
    let rows: Vec<AssetRow> = sqlx::query_as(
        "SELECT release_id, name, label, os, architecture, kind, size_bytes, content_type, download_url, sha256, \
         download_count FROM release_assets WHERE release_id = ANY($1) \
         ORDER BY os NULLS LAST, architecture DESC NULLS LAST, kind, name",
    )
    .bind(release_ids)
    .fetch_all(pool)
    .await?;
    let mut grouped: HashMap<Uuid, Vec<Asset>> = HashMap::new();
    for row in rows {
        grouped.entry(row.release_id).or_default().push(row.into());
    }
    Ok(grouped)
}

/// Attaches assets to release rows.
pub async fn with_assets(
    pool: &PgPool,
    rows: Vec<ReleaseRow>,
) -> Result<Vec<Release>, sqlx::Error> {
    let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let mut assets = assets_for(pool, &ids).await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let list = assets.remove(&row.id).unwrap_or_default();
            row.into_release(list)
        })
        .collect())
}

/// Replaces the cached releases of one application with GitHub's current list.
///
/// `checksums` maps asset file names to SHA-256 hashes read from checksum
/// files; GitHub's own asset digest takes precedence when present.
pub async fn replace_for_app(
    pool: &PgPool,
    app_id: Uuid,
    releases: &[GhRelease],
    checksums: &HashMap<i64, HashMap<String, String>>,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    let github_ids: Vec<i64> = releases.iter().map(|r| r.id).collect();
    sqlx::query("DELETE FROM releases WHERE application_id = $1 AND NOT (github_id = ANY($2))")
        .bind(app_id)
        .bind(&github_ids)
        .execute(&mut *tx)
        .await?;

    for release in releases {
        let release_id: Uuid = sqlx::query_scalar(
            "INSERT INTO releases (application_id, github_id, tag_name, version, name, body, html_url, is_prerelease, published_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
             ON CONFLICT (github_id) DO UPDATE SET
                 tag_name = EXCLUDED.tag_name, version = EXCLUDED.version, name = EXCLUDED.name, body = EXCLUDED.body,
                 html_url = EXCLUDED.html_url, is_prerelease = EXCLUDED.is_prerelease, published_at = EXCLUDED.published_at
             RETURNING id",
        )
        .bind(app_id)
        .bind(release.id)
        .bind(&release.tag_name)
        .bind(github::version_from_tag(&release.tag_name))
        .bind(&release.name)
        .bind(release.body.as_deref().unwrap_or_default())
        .bind(&release.html_url)
        .bind(release.prerelease)
        .bind(release.published_at.unwrap_or(release.created_at))
        .fetch_one(&mut *tx)
        .await?;

        let uploaded: Vec<_> = release
            .assets
            .iter()
            .filter(|a| a.state.as_deref().is_none_or(|s| s == "uploaded"))
            .filter(|a| a.browser_download_url.starts_with("https://"))
            .collect();
        let asset_ids: Vec<i64> = uploaded.iter().map(|a| a.id).collect();
        sqlx::query(
            "DELETE FROM release_assets WHERE release_id = $1 AND NOT (github_id = ANY($2))",
        )
        .bind(release_id)
        .bind(&asset_ids)
        .execute(&mut *tx)
        .await?;

        let release_checksums = checksums.get(&release.id);
        for asset in uploaded {
            let class = github::classify_asset(&asset.name);
            let sha256 = github::digest_sha256(asset.digest.as_deref())
                .or_else(|| release_checksums.and_then(|map| map.get(&asset.name).cloned()));
            sqlx::query(
                "INSERT INTO release_assets (release_id, github_id, name, label, os, architecture, kind, size_bytes,
                     content_type, download_url, sha256, download_count)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
                 ON CONFLICT (github_id) DO UPDATE SET
                     release_id = EXCLUDED.release_id, name = EXCLUDED.name, label = EXCLUDED.label, os = EXCLUDED.os,
                     architecture = EXCLUDED.architecture, kind = EXCLUDED.kind, size_bytes = EXCLUDED.size_bytes,
                     content_type = EXCLUDED.content_type, download_url = EXCLUDED.download_url,
                     sha256 = EXCLUDED.sha256, download_count = EXCLUDED.download_count",
            )
            .bind(release_id)
            .bind(asset.id)
            .bind(&asset.name)
            .bind(&class.label)
            .bind(class.os.map(Os::as_str))
            .bind(class.arch.map(Arch::as_str))
            .bind(class.kind.as_str())
            .bind(asset.size.max(0))
            .bind(&asset.content_type)
            .bind(&asset.browser_download_url)
            .bind(sha256)
            .bind(asset.download_count.max(0))
            .execute(&mut *tx)
            .await?;
        }
    }
    tx.commit().await
}

/// Synchronisation state stored per application.
#[derive(Debug, Clone, FromRow)]
pub struct SyncState {
    /// ETag of the last successful response.
    pub etag: Option<String>,
}

/// Reads the sync state for an application.
pub async fn sync_state(pool: &PgPool, app_id: Uuid) -> Result<SyncState, sqlx::Error> {
    Ok(
        sqlx::query_as("SELECT etag FROM github_sync_state WHERE application_id = $1")
            .bind(app_id)
            .fetch_optional(pool)
            .await?
            .unwrap_or(SyncState { etag: None }),
    )
}

/// Records the outcome of a synchronisation attempt.
pub async fn record_sync(
    pool: &PgPool,
    app_id: Uuid,
    status: &str,
    etag: Option<&str>,
    error: Option<&str>,
) -> Result<(), sqlx::Error> {
    let success = matches!(status, "ok" | "not_modified" | "not_found");
    sqlx::query(
        "INSERT INTO github_sync_state (application_id, etag, last_attempt_at, last_success_at, last_status, last_error)
         VALUES ($1, $2, now(), CASE WHEN $3 THEN now() END, $4, $5)
         ON CONFLICT (application_id) DO UPDATE SET
             etag = CASE WHEN $3 THEN COALESCE($2, github_sync_state.etag) ELSE github_sync_state.etag END,
             last_attempt_at = now(),
             last_success_at = CASE WHEN $3 THEN now() ELSE github_sync_state.last_success_at END,
             last_status = $4,
             last_error = $5",
    )
    .bind(app_id)
    .bind(etag)
    .bind(success)
    .bind(status)
    .bind(error)
    .execute(pool)
    .await?;
    Ok(())
}

/// The most recent successful synchronisation across all applications.
pub async fn last_synced_at(pool: &PgPool) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    sqlx::query_scalar("SELECT MAX(last_success_at) FROM github_sync_state")
        .fetch_one(pool)
        .await
}

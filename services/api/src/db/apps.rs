//! Application queries and catalog synchronisation.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::catalog::Catalog;
use crate::db::releases::{self, ReleaseRow};
use crate::models::{
    AppKind, AppRef, AppStatus, Application, Arch, InstallGuide, Os, Package, Platform, Repository,
    Requirement, Screenshot,
};

/// Display-only catalog content stored as JSONB.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Details {
    #[serde(default)]
    screenshots: Vec<Screenshot>,
    #[serde(default)]
    requirements: Vec<Requirement>,
    #[serde(default)]
    installation: Vec<InstallGuide>,
    #[serde(default)]
    packages: Vec<Package>,
}

/// Columns of `applications`.
#[derive(Debug, Clone, FromRow)]
pub struct AppRow {
    /// Primary key.
    pub id: Uuid,
    /// Slug.
    pub slug: String,
    /// Name.
    pub name: String,
    /// Kind.
    pub kind: String,
    /// Status.
    pub status: String,
    /// Tagline.
    pub tagline: String,
    /// Description.
    pub description: String,
    /// Repository owner.
    pub repository_owner: String,
    /// Repository name.
    pub repository_name: String,
    /// Homepage.
    pub homepage: Option<String>,
    /// License.
    pub license: String,
    /// Icon path.
    pub icon: String,
    /// Docs path.
    pub docs_path: Option<String>,
    /// Whether releases are synchronised.
    pub sync_releases: bool,
    /// Features.
    pub features: Vec<String>,
    /// Details JSON.
    pub details: sqlx::types::Json<serde_json::Value>,
}

#[derive(Debug, FromRow)]
struct PlatformRow {
    application_id: Uuid,
    os: String,
    architecture: String,
    minimum_version: Option<String>,
    notes: Option<String>,
}

macro_rules! app_columns {
    () => {
        "id, slug, name, kind, status, tagline, description, repository_owner, repository_name, \
         homepage, license, icon, docs_path, sync_releases, features, details"
    };
}

impl AppRow {
    /// Minimal reference for nested responses.
    pub fn to_ref(&self) -> AppRef {
        AppRef {
            slug: self.slug.clone(),
            name: self.name.clone(),
            icon: self.icon.clone(),
            kind: parse_kind(&self.kind),
        }
    }
}

fn parse_kind(value: &str) -> AppKind {
    if value == "library" {
        AppKind::Library
    } else {
        AppKind::Application
    }
}

fn parse_status(value: &str) -> AppStatus {
    match value {
        "maintenance" => AppStatus::Maintenance,
        "experimental" => AppStatus::Experimental,
        "archived" => AppStatus::Archived,
        _ => AppStatus::Active,
    }
}

/// Writes the catalog into the database in one transaction.
///
/// Entries are upserted by slug, platforms are replaced, and applications no
/// longer present in the catalog are removed (their cached releases cascade).
pub async fn sync_catalog(
    pool: &PgPool,
    catalog: &Catalog,
    default_owner: &str,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    let slugs: Vec<String> = catalog.apps.iter().map(|a| a.slug.clone()).collect();
    sqlx::query("DELETE FROM applications WHERE NOT (slug = ANY($1))")
        .bind(&slugs)
        .execute(&mut *tx)
        .await?;

    for (index, app) in catalog.apps.iter().enumerate() {
        let (owner, repo) = app.repository_parts(default_owner);
        let details = Details {
            screenshots: app.screenshots.clone(),
            requirements: app.requirements.clone(),
            installation: app.installation.clone(),
            packages: app.packages.clone(),
        };
        let details =
            serde_json::to_value(details).map_err(|e| sqlx::Error::Encode(Box::new(e)))?;

        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO applications (slug, name, kind, status, tagline, description, repository_owner, repository_name,
                 homepage, license, icon, docs_path, sync_releases, features, details, sort_order)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
             ON CONFLICT (slug) DO UPDATE SET
                 name = EXCLUDED.name, kind = EXCLUDED.kind, status = EXCLUDED.status, tagline = EXCLUDED.tagline,
                 description = EXCLUDED.description, repository_owner = EXCLUDED.repository_owner,
                 repository_name = EXCLUDED.repository_name, homepage = EXCLUDED.homepage, license = EXCLUDED.license,
                 icon = EXCLUDED.icon, docs_path = EXCLUDED.docs_path, sync_releases = EXCLUDED.sync_releases,
                 features = EXCLUDED.features, details = EXCLUDED.details, sort_order = EXCLUDED.sort_order
             RETURNING id",
        )
        .bind(&app.slug)
        .bind(&app.name)
        .bind(app.kind.as_str())
        .bind(app.status.as_str())
        .bind(&app.tagline)
        .bind(app.description.trim())
        .bind(owner)
        .bind(repo)
        .bind(&app.homepage)
        .bind(&app.license)
        .bind(&app.icon)
        .bind(&app.docs_path)
        .bind(app.sync_releases)
        .bind(&app.features)
        .bind(sqlx::types::Json(details))
        .bind(i32::try_from(index).unwrap_or(i32::MAX))
        .fetch_one(&mut *tx)
        .await?;

        sqlx::query("DELETE FROM application_platforms WHERE application_id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        for platform in &app.platforms {
            for arch in &platform.architectures {
                sqlx::query(
                    "INSERT INTO application_platforms (application_id, os, architecture, minimum_version, notes)
                     VALUES ($1, $2, $3, $4, $5)",
                )
                .bind(id)
                .bind(platform.os.as_str())
                .bind(arch.as_str())
                .bind(&platform.minimum_version)
                .bind(&platform.notes)
                .execute(&mut *tx)
                .await?;
            }
        }
        sqlx::query(
            "INSERT INTO github_sync_state (application_id) VALUES ($1) ON CONFLICT DO NOTHING",
        )
        .bind(id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await
}

/// Returns application rows in catalog order.
pub async fn list_rows(pool: &PgPool) -> Result<Vec<AppRow>, sqlx::Error> {
    sqlx::query_as(concat!(
        "SELECT ",
        app_columns!(),
        " FROM applications ORDER BY sort_order, name"
    ))
    .fetch_all(pool)
    .await
}

/// Returns one application row by slug.
pub async fn find_row(pool: &PgPool, slug: &str) -> Result<Option<AppRow>, sqlx::Error> {
    sqlx::query_as(concat!(
        "SELECT ",
        app_columns!(),
        " FROM applications WHERE slug = $1"
    ))
    .bind(slug)
    .fetch_optional(pool)
    .await
}

/// Returns all applications with platforms and latest releases.
pub async fn list(pool: &PgPool) -> Result<Vec<Application>, sqlx::Error> {
    let rows = list_rows(pool).await?;
    assemble(pool, rows).await
}

/// Returns one application with platforms and latest release.
pub async fn find(pool: &PgPool, slug: &str) -> Result<Option<Application>, sqlx::Error> {
    let Some(row) = find_row(pool, slug).await? else {
        return Ok(None);
    };
    Ok(assemble(pool, vec![row]).await?.pop())
}

async fn assemble(pool: &PgPool, rows: Vec<AppRow>) -> Result<Vec<Application>, sqlx::Error> {
    let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let platform_rows: Vec<PlatformRow> = sqlx::query_as(
        "SELECT application_id, os, architecture, minimum_version, notes FROM application_platforms
         WHERE application_id = ANY($1) ORDER BY os, architecture DESC",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    let latest: HashMap<Uuid, ReleaseRow> = releases::latest_for(pool, &ids)
        .await?
        .into_iter()
        .map(|r| (r.application_id, r))
        .collect();

    let mut platforms: HashMap<Uuid, Vec<Platform>> = HashMap::new();
    for row in platform_rows {
        let (Some(os), Some(arch)) = (Os::parse(&row.os), Arch::parse(&row.architecture)) else {
            continue;
        };
        let list = platforms.entry(row.application_id).or_default();
        if let Some(existing) = list.iter_mut().find(|p| p.os == os) {
            existing.architectures.push(arch);
        } else {
            list.push(Platform {
                os,
                architectures: vec![arch],
                minimum_version: row.minimum_version,
                notes: row.notes,
            });
        }
    }

    Ok(rows
        .into_iter()
        .map(|row| {
            let details: Details =
                serde_json::from_value(row.details.0.clone()).unwrap_or_default();
            let mut app_platforms = platforms.remove(&row.id).unwrap_or_default();
            app_platforms.sort_by_key(|p| p.os);
            for p in &mut app_platforms {
                p.architectures.sort();
            }
            Application {
                repository: Repository {
                    url: format!(
                        "https://github.com/{}/{}",
                        row.repository_owner, row.repository_name
                    ),
                    owner: row.repository_owner.clone(),
                    name: row.repository_name.clone(),
                },
                latest_release: latest.get(&row.id).map(ReleaseRow::to_summary),
                slug: row.slug,
                name: row.name,
                kind: parse_kind(&row.kind),
                status: parse_status(&row.status),
                tagline: row.tagline,
                description: row.description,
                homepage: row.homepage,
                license: row.license,
                icon: row.icon,
                docs_path: row.docs_path,
                features: row.features,
                platforms: app_platforms,
                screenshots: details.screenshots,
                requirements: details.requirements,
                installation: details.installation,
                packages: details.packages,
            }
        })
        .collect())
}

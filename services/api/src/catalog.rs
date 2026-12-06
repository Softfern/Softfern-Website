//! The applications catalog.
//!
//! Which repositories are Softfern applications, and how they are described,
//! is configured locally in `catalog/applications.toml` rather than guessed
//! from the GitHub organization. Release data (versions, changelogs, assets)
//! is never written here: it is synchronised from GitHub.

use std::collections::HashSet;
use std::path::Path;

use serde::Deserialize;

use crate::config::is_github_name;
use crate::models::{AppKind, AppStatus, Arch, InstallGuide, Os, Package, Requirement, Screenshot};

/// The catalog bundled into the binary at compile time.
pub const BUNDLED_CATALOG: &str = include_str!("../catalog/applications.toml");

/// Errors produced while loading the catalog.
#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    /// The file could not be read.
    #[error("failed to read catalog {path}: {source}")]
    Io {
        /// Path that failed.
        path: String,
        /// Underlying error.
        source: std::io::Error,
    },
    /// The TOML was invalid.
    #[error("failed to parse catalog: {0}")]
    Parse(#[from] toml::de::Error),
    /// The catalog content failed validation.
    #[error("invalid catalog: {0}")]
    Invalid(String),
}

/// The parsed catalog.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    /// Configured applications, in display order.
    #[serde(rename = "applications", default)]
    pub apps: Vec<CatalogApp>,
}

/// A platform entry in the catalog.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogPlatform {
    /// Operating system.
    pub os: Os,
    /// Supported architectures.
    pub architectures: Vec<Arch>,
    /// Minimum OS version.
    #[serde(default)]
    pub minimum_version: Option<String>,
    /// Notes.
    #[serde(default)]
    pub notes: Option<String>,
}

/// An application entry in the catalog.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogApp {
    /// URL-safe identifier.
    pub slug: String,
    /// Display name.
    pub name: String,
    /// Application or library.
    pub kind: AppKind,
    /// Development status.
    pub status: AppStatus,
    /// One-line summary.
    pub tagline: String,
    /// Longer description.
    pub description: String,
    /// Repository as `name` (owner defaults to `GITHUB_ORG`) or `owner/name`.
    pub repository: String,
    /// Homepage.
    #[serde(default)]
    pub homepage: Option<String>,
    /// SPDX license.
    pub license: String,
    /// Icon path on the website.
    pub icon: String,
    /// Documentation path on the website.
    #[serde(default)]
    pub docs_path: Option<String>,
    /// Whether GitHub releases are synchronised for this entry.
    #[serde(default = "default_true")]
    pub sync_releases: bool,
    /// Feature highlights.
    #[serde(default)]
    pub features: Vec<String>,
    /// Supported platforms.
    #[serde(default)]
    pub platforms: Vec<CatalogPlatform>,
    /// Screenshots.
    #[serde(default)]
    pub screenshots: Vec<Screenshot>,
    /// System requirements.
    #[serde(default)]
    pub requirements: Vec<Requirement>,
    /// Installation guides.
    #[serde(default)]
    pub installation: Vec<InstallGuide>,
    /// Registry packages.
    #[serde(default)]
    pub packages: Vec<Package>,
}

const fn default_true() -> bool {
    true
}

impl CatalogApp {
    /// Returns `(owner, name)` for the repository.
    pub fn repository_parts<'a>(&'a self, default_owner: &'a str) -> (&'a str, &'a str) {
        match self.repository.split_once('/') {
            Some((owner, name)) => (owner, name),
            None => (default_owner, self.repository.as_str()),
        }
    }
}

impl Catalog {
    /// Parses and validates catalog TOML.
    pub fn parse(source: &str, default_owner: &str) -> Result<Self, CatalogError> {
        let catalog: Self = toml::from_str(source)?;
        catalog.validate(default_owner)?;
        Ok(catalog)
    }

    /// Loads the catalog from `path`, or the bundled catalog when `None`.
    pub fn load(path: Option<&Path>, default_owner: &str) -> Result<Self, CatalogError> {
        match path {
            None => Self::parse(BUNDLED_CATALOG, default_owner),
            Some(path) => {
                let source = std::fs::read_to_string(path).map_err(|source| CatalogError::Io {
                    path: path.display().to_string(),
                    source,
                })?;
                Self::parse(&source, default_owner)
            }
        }
    }

    fn validate(&self, default_owner: &str) -> Result<(), CatalogError> {
        let mut slugs = HashSet::new();
        let mut repos = HashSet::new();
        for app in &self.apps {
            if !is_valid_slug(&app.slug) {
                return Err(CatalogError::Invalid(format!(
                    "invalid slug '{}'",
                    app.slug
                )));
            }
            if !slugs.insert(app.slug.as_str()) {
                return Err(CatalogError::Invalid(format!(
                    "duplicate slug '{}'",
                    app.slug
                )));
            }
            let (owner, name) = app.repository_parts(default_owner);
            if !is_github_name(owner) || !is_github_name(name) {
                return Err(CatalogError::Invalid(format!(
                    "invalid repository '{}' for '{}'",
                    app.repository, app.slug
                )));
            }
            if !repos.insert((owner.to_ascii_lowercase(), name.to_ascii_lowercase())) {
                return Err(CatalogError::Invalid(format!(
                    "repository '{}' is listed twice",
                    app.repository
                )));
            }
            if app.name.trim().is_empty() || app.tagline.trim().is_empty() {
                return Err(CatalogError::Invalid(format!(
                    "'{}' needs a name and tagline",
                    app.slug
                )));
            }
            let mut oses = HashSet::new();
            for platform in &app.platforms {
                if !oses.insert(platform.os) {
                    return Err(CatalogError::Invalid(format!(
                        "'{}' lists {:?} twice",
                        app.slug, platform.os
                    )));
                }
                if platform.architectures.is_empty() {
                    return Err(CatalogError::Invalid(format!(
                        "'{}' has a platform without architectures",
                        app.slug
                    )));
                }
            }
        }
        Ok(())
    }
}

/// Returns true for lowercase, hyphenated slugs of at most 64 characters.
pub fn is_valid_slug(value: &str) -> bool {
    let bytes = value.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 64
        && bytes[0].is_ascii_alphanumeric()
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_catalog_is_valid() {
        let catalog =
            Catalog::parse(BUNDLED_CATALOG, "Softfern").expect("bundled catalog must be valid");
        assert!(!catalog.apps.is_empty());
        for app in &catalog.apps {
            assert!(
                app.icon.starts_with('/'),
                "{} icon must be a site path",
                app.slug
            );
        }
    }

    #[test]
    fn rejects_duplicates_and_bad_slugs() {
        let base = |slug: &str, repo: &str| {
            format!(
                "[[applications]]\nslug = \"{slug}\"\nname = \"A\"\nkind = \"application\"\nstatus = \"active\"\n\
                 tagline = \"t\"\ndescription = \"d\"\nrepository = \"{repo}\"\nlicense = \"MIT\"\nicon = \"/a.svg\"\n"
            )
        };
        assert!(Catalog::parse(&base("Bad Slug", "x"), "o").is_err());
        let dup = format!("{}{}", base("a", "x"), base("a", "y"));
        assert!(Catalog::parse(&dup, "o").is_err());
        let dup_repo = format!("{}{}", base("a", "x"), base("b", "o/x"));
        assert!(Catalog::parse(&dup_repo, "o").is_err());
        assert!(Catalog::parse(&base("ok", "Org/Repo"), "o").is_ok());
    }

    #[test]
    fn repository_owner_defaults_to_org() {
        let catalog = Catalog::parse(BUNDLED_CATALOG, "Softfern").unwrap();
        let app = &catalog.apps[0];
        let (owner, _) = app.repository_parts("Softfern");
        assert_eq!(owner, "Softfern");
    }

    #[test]
    fn slug_validation() {
        assert!(is_valid_slug("softfern-notes"));
        assert!(!is_valid_slug("-x"));
        assert!(!is_valid_slug("UPPER"));
        assert!(!is_valid_slug(""));
        assert!(!is_valid_slug(&"a".repeat(65)));
    }
}

//! Public API data types.
//!
//! Field names follow `snake_case`. Optional values are serialized as `null`
//! rather than omitted so clients can rely on a stable shape.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

/// Operating systems that Softfern publishes builds for.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ToSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Os {
    /// Microsoft Windows.
    Windows,
    /// Linux distributions.
    Linux,
    /// Apple macOS.
    Macos,
}

impl Os {
    /// Database / wire representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Windows => "windows",
            Self::Linux => "linux",
            Self::Macos => "macos",
        }
    }

    /// Parses the database representation.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "windows" => Some(Self::Windows),
            "linux" => Some(Self::Linux),
            "macos" => Some(Self::Macos),
            _ => None,
        }
    }
}

/// CPU architectures.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Arch {
    /// 64-bit x86 (also called amd64 or x64).
    #[serde(rename = "x86_64")]
    X86_64,
    /// 64-bit ARM (also called aarch64 or Apple silicon).
    #[serde(rename = "arm64")]
    Arm64,
}

impl Arch {
    /// Database / wire representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::X86_64 => "x86_64",
            Self::Arm64 => "arm64",
        }
    }

    /// Parses the database representation.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "x86_64" => Some(Self::X86_64),
            "arm64" => Some(Self::Arm64),
            _ => None,
        }
    }
}

/// Whether a project is an end-user application or a developer library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum AppKind {
    /// A downloadable application.
    Application,
    /// A library distributed through a package registry.
    Library,
}

impl AppKind {
    /// Database representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Application => "application",
            Self::Library => "library",
        }
    }
}

/// Development status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum AppStatus {
    /// Actively developed.
    Active,
    /// Receives fixes but no new features.
    Maintenance,
    /// Early, may change significantly.
    Experimental,
    /// No longer maintained.
    Archived,
}

impl AppStatus {
    /// Database representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Maintenance => "maintenance",
            Self::Experimental => "experimental",
            Self::Archived => "archived",
        }
    }
}

/// Kind of a release asset, derived from its file name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AssetKind {
    /// An installer (`-setup.exe`, `.msi`, `.pkg`).
    Installer,
    /// A portable archive containing the application.
    Portable,
    /// A standalone executable.
    Executable,
    /// A Linux AppImage.
    Appimage,
    /// A generic archive (`.tar.gz`, `.zip`).
    Archive,
    /// A macOS disk image.
    DiskImage,
    /// A distribution package (`.deb`, `.rpm`).
    Package,
    /// A checksum file.
    Checksum,
    /// Anything else.
    Other,
}

impl AssetKind {
    /// Database representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Installer => "installer",
            Self::Portable => "portable",
            Self::Executable => "executable",
            Self::Appimage => "appimage",
            Self::Archive => "archive",
            Self::DiskImage => "disk_image",
            Self::Package => "package",
            Self::Checksum => "checksum",
            Self::Other => "other",
        }
    }

    /// Parses the database representation.
    pub fn parse(value: &str) -> Self {
        match value {
            "installer" => Self::Installer,
            "portable" => Self::Portable,
            "executable" => Self::Executable,
            "appimage" => Self::Appimage,
            "archive" => Self::Archive,
            "disk_image" => Self::DiskImage,
            "package" => Self::Package,
            "checksum" => Self::Checksum,
            _ => Self::Other,
        }
    }
}

/// A source repository.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Repository {
    /// Owner (organization) name.
    pub owner: String,
    /// Repository name.
    pub name: String,
    /// Web URL of the repository.
    pub url: String,
}

/// Supported architectures for one operating system.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Platform {
    /// Operating system.
    pub os: Os,
    /// Supported architectures.
    pub architectures: Vec<Arch>,
    /// Minimum supported OS version, when documented.
    pub minimum_version: Option<String>,
    /// Additional notes, such as required system libraries.
    pub notes: Option<String>,
}

/// A real screenshot taken from a release build.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Screenshot {
    /// Image path or URL.
    pub src: String,
    /// Alternative text.
    pub alt: String,
    /// Intrinsic width in pixels.
    pub width: u32,
    /// Intrinsic height in pixels.
    pub height: u32,
    /// Optional caption.
    #[serde(default)]
    pub caption: Option<String>,
}

/// One system requirement row.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Requirement {
    /// Requirement label.
    pub label: String,
    /// Requirement value.
    pub value: String,
}

/// Installation instructions for one platform or method.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct InstallGuide {
    /// Short identifier, e.g. `windows` or `cargo`.
    pub id: String,
    /// Display title.
    pub title: String,
    /// Instructions in Markdown.
    pub instructions: String,
}

/// A package published to a registry (libraries).
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Package {
    /// Registry name, e.g. `crates.io`.
    pub registry: String,
    /// Package name.
    pub name: String,
    /// Registry URL for the package.
    pub url: String,
    /// Documentation URL, when published.
    #[serde(default)]
    pub docs_url: Option<String>,
    /// Short description.
    #[serde(default)]
    pub description: Option<String>,
}

/// A Softfern application or library.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Application {
    /// URL-safe identifier.
    #[schema(example = "softfern-notes")]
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
    /// Source repository.
    pub repository: Repository,
    /// Project homepage, when different from the website.
    pub homepage: Option<String>,
    /// SPDX license identifier.
    pub license: String,
    /// Icon path, relative to the website.
    pub icon: String,
    /// Website documentation path.
    pub docs_path: Option<String>,
    /// Feature highlights.
    pub features: Vec<String>,
    /// Supported platforms.
    pub platforms: Vec<Platform>,
    /// Screenshots from release builds.
    pub screenshots: Vec<Screenshot>,
    /// System requirements.
    pub requirements: Vec<Requirement>,
    /// Installation guides.
    pub installation: Vec<InstallGuide>,
    /// Registry packages (libraries).
    pub packages: Vec<Package>,
    /// The most recent published release, if any.
    pub latest_release: Option<ReleaseSummary>,
}

/// A downloadable file attached to a GitHub release.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Asset {
    /// File name.
    pub name: String,
    /// Human-readable label, e.g. "Installer".
    pub label: String,
    /// Target operating system, when it can be determined.
    pub os: Option<Os>,
    /// Target architecture, when it can be determined.
    pub architecture: Option<Arch>,
    /// Asset kind.
    pub kind: AssetKind,
    /// Size in bytes.
    pub size_bytes: i64,
    /// MIME type reported by GitHub.
    pub content_type: Option<String>,
    /// Official GitHub download URL.
    pub download_url: String,
    /// SHA-256 checksum, when published.
    pub sha256: Option<String>,
    /// Download count reported by GitHub.
    pub download_count: i64,
}

/// A short description of a release.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ReleaseSummary {
    /// Application slug.
    pub app_slug: String,
    /// Application name.
    pub app_name: String,
    /// Git tag, e.g. `v0.1.0`.
    pub tag: String,
    /// Version without a leading `v`.
    pub version: String,
    /// Release title.
    pub title: String,
    /// Publication time.
    pub published_at: DateTime<Utc>,
    /// Whether GitHub marks the release as a prerelease.
    pub prerelease: bool,
    /// Plain-text summary of the changelog.
    pub summary: String,
    /// GitHub release page.
    pub html_url: String,
}

/// A release with changelog and assets.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Release {
    /// Summary fields.
    #[serde(flatten)]
    pub summary: ReleaseSummary,
    /// Full changelog in GitHub-flavoured Markdown.
    pub body: String,
    /// Attached files.
    pub assets: Vec<Asset>,
}

/// Minimal application identity used in nested responses.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AppRef {
    /// Application slug.
    pub slug: String,
    /// Application name.
    pub name: String,
    /// Icon path.
    pub icon: String,
    /// Application or library.
    pub kind: AppKind,
}

/// Downloads for one application.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AppDownloads {
    /// The application.
    pub app: AppRef,
    /// The selected (latest by default) release, or `null` when none exists.
    pub release: Option<ReleaseSummary>,
    /// Downloadable files (checksum files excluded).
    pub assets: Vec<Asset>,
    /// Checksum files published with the release.
    pub checksum_files: Vec<Asset>,
}

/// Downloads for one application including older releases.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AppDownloadsDetail {
    /// The selected release and its files.
    #[serde(flatten)]
    pub current: AppDownloads,
    /// Other published releases, newest first.
    pub other_releases: Vec<ReleaseSummary>,
}

/// A documentation page.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct DocPage {
    /// Path below `/docs`, e.g. `getting-started/introduction`.
    pub slug: String,
    /// Page title.
    pub title: String,
    /// Page description.
    pub description: String,
    /// Category identifier.
    pub category: String,
    /// Sort order within the category.
    pub order: i32,
    /// Absolute URL on the website.
    pub url: String,
}

/// A documentation category.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct DocCategory {
    /// Category identifier (directory name).
    pub slug: String,
    /// Display title.
    pub title: String,
    /// Sort order.
    pub order: i32,
    /// Number of pages.
    pub page_count: usize,
}

/// An optional site-wide announcement.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Announcement {
    /// Message text.
    pub message: String,
    /// Optional link target.
    #[serde(default)]
    pub href: Option<String>,
}

/// GitHub organization details.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct GithubInfo {
    /// Organization login.
    pub organization: String,
    /// Organization URL.
    pub url: String,
}

/// Public site configuration.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SiteConfig {
    /// Organization name.
    pub name: String,
    /// Slogan.
    pub slogan: String,
    /// Short description.
    pub description: String,
    /// Canonical website URL.
    pub site_url: String,
    /// Public API URL.
    pub api_url: String,
    /// GitHub organization.
    pub github: GithubInfo,
    /// Default license.
    pub license: String,
    /// Optional announcement from `site_settings`.
    pub announcement: Option<Announcement>,
    /// Time of the last successful GitHub synchronisation.
    pub releases_synced_at: Option<DateTime<Utc>>,
}

/// Liveness response.
#[derive(Debug, Serialize, ToSchema)]
pub struct Health {
    /// Always `ok` when the process is serving requests.
    pub status: &'static str,
    /// API version.
    pub version: &'static str,
}

/// Readiness response.
#[derive(Debug, Serialize, ToSchema)]
pub struct Readiness {
    /// `ready` or `not_ready`.
    pub status: &'static str,
    /// Database connectivity.
    pub database: &'static str,
    /// Time of the last successful GitHub synchronisation.
    pub releases_synced_at: Option<DateTime<Utc>>,
}

/// Response wrapper for single resources.
#[derive(Debug, Serialize, ToSchema)]
pub struct Data<T> {
    /// The resource.
    pub data: T,
}

/// Pagination metadata.
#[derive(Debug, Serialize, ToSchema)]
pub struct Pagination {
    /// Current page, starting at 1.
    pub page: u32,
    /// Items per page.
    pub per_page: u32,
    /// Total number of items.
    pub total: i64,
    /// Total number of pages.
    pub total_pages: u32,
}

/// Response wrapper for paginated lists.
#[derive(Debug, Serialize, ToSchema)]
pub struct Paginated<T> {
    /// Items on this page.
    pub data: Vec<T>,
    /// Pagination metadata.
    pub pagination: Pagination,
}

/// Pagination query parameters.
#[derive(Debug, Clone, Copy, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PageParams {
    /// Page number, starting at 1.
    #[param(minimum = 1, default = 1)]
    pub page: Option<u32>,
    /// Items per page (1–100).
    #[param(minimum = 1, maximum = 100, default = 20)]
    pub per_page: Option<u32>,
}

impl PageParams {
    /// Validates and returns `(page, per_page, offset)`.
    pub fn resolve(self) -> Result<(u32, u32, i64), crate::error::ApiError> {
        let page = self.page.unwrap_or(1);
        let per_page = self.per_page.unwrap_or(20);
        if page == 0 || page > 10_000 {
            return Err(crate::error::ApiError::BadRequest(
                "page must be between 1 and 10000".into(),
            ));
        }
        if !(1..=100).contains(&per_page) {
            return Err(crate::error::ApiError::BadRequest(
                "per_page must be between 1 and 100".into(),
            ));
        }
        Ok((page, per_page, i64::from(page - 1) * i64::from(per_page)))
    }
}

impl Pagination {
    /// Builds pagination metadata.
    pub fn new(page: u32, per_page: u32, total: i64) -> Self {
        let total_pages = if total <= 0 {
            0
        } else {
            u32::try_from((total - 1) / i64::from(per_page) + 1).unwrap_or(u32::MAX)
        };
        Self {
            page,
            per_page,
            total,
            total_pages,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pagination_math() {
        assert_eq!(Pagination::new(1, 20, 0).total_pages, 0);
        assert_eq!(Pagination::new(1, 20, 20).total_pages, 1);
        assert_eq!(Pagination::new(1, 20, 21).total_pages, 2);
    }

    #[test]
    fn page_params_validate() {
        assert!(
            PageParams {
                page: Some(0),
                per_page: None
            }
            .resolve()
            .is_err()
        );
        assert!(
            PageParams {
                page: None,
                per_page: Some(101)
            }
            .resolve()
            .is_err()
        );
        assert_eq!(
            PageParams {
                page: Some(3),
                per_page: Some(10)
            }
            .resolve()
            .unwrap(),
            (3, 10, 20)
        );
    }

    #[test]
    fn enums_round_trip() {
        for os in [Os::Windows, Os::Linux, Os::Macos] {
            assert_eq!(Os::parse(os.as_str()), Some(os));
        }
        for arch in [Arch::X86_64, Arch::Arm64] {
            assert_eq!(Arch::parse(arch.as_str()), Some(arch));
        }
        assert_eq!(serde_json::to_string(&Arch::X86_64).unwrap(), "\"x86_64\"");
    }
}

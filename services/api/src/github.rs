//! GitHub REST API client for public release data.
//!
//! GitHub is the authoritative source for releases, changelogs and assets.
//! Requests are made server-side only. A token is optional (public data does
//! not need one) and is never exposed to clients or logs.

use std::collections::HashMap;
use std::time::Duration;

use chrono::{DateTime, TimeZone, Utc};
use reqwest::header::{
    ACCEPT, AUTHORIZATION, ETAG, HeaderMap, HeaderValue, IF_NONE_MATCH, LINK, USER_AGENT,
};
use reqwest::{Client, StatusCode};
use serde::Deserialize;

use crate::config::Secret;
use crate::models::{Arch, AssetKind, Os};

const MAX_PAGES: usize = 5;
const MAX_CHECKSUM_FILE_BYTES: i64 = 64 * 1024;

/// A release as returned by the GitHub API.
#[derive(Debug, Clone, Deserialize)]
pub struct GhRelease {
    /// GitHub release id.
    pub id: i64,
    /// Git tag.
    pub tag_name: String,
    /// Release title.
    pub name: Option<String>,
    /// Release notes (Markdown).
    pub body: Option<String>,
    /// Release page URL.
    pub html_url: String,
    /// Whether the release is a draft.
    #[serde(default)]
    pub draft: bool,
    /// Whether the release is a prerelease.
    #[serde(default)]
    pub prerelease: bool,
    /// Publication time.
    pub published_at: Option<DateTime<Utc>>,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Attached assets.
    #[serde(default)]
    pub assets: Vec<GhAsset>,
}

/// A release asset as returned by the GitHub API.
#[derive(Debug, Clone, Deserialize)]
pub struct GhAsset {
    /// GitHub asset id.
    pub id: i64,
    /// File name.
    pub name: String,
    /// Size in bytes.
    pub size: i64,
    /// MIME type.
    pub content_type: Option<String>,
    /// Public download URL.
    pub browser_download_url: String,
    /// Download count.
    #[serde(default)]
    pub download_count: i64,
    /// `sha256:<hex>` digest, provided by GitHub for newer uploads.
    #[serde(default)]
    pub digest: Option<String>,
    /// Upload state (`uploaded` when complete).
    #[serde(default)]
    pub state: Option<String>,
}

/// Result of fetching releases for a repository.
#[derive(Debug)]
pub enum FetchOutcome {
    /// Releases were returned.
    Releases {
        /// Published (non-draft) releases.
        releases: Vec<GhRelease>,
        /// ETag of the first page, for conditional requests.
        etag: Option<String>,
    },
    /// The data has not changed since the given ETag.
    NotModified,
    /// The repository does not exist or is not public.
    NotFound,
}

/// Errors from the GitHub client.
#[derive(Debug, thiserror::Error)]
pub enum GithubError {
    /// GitHub's rate limit was reached.
    #[error("GitHub rate limit reached; resets at {reset_at:?}")]
    RateLimited {
        /// When the limit resets, if reported.
        reset_at: Option<DateTime<Utc>>,
    },
    /// An unexpected HTTP status.
    #[error("GitHub returned HTTP {0}")]
    Status(u16),
    /// A transport error.
    #[error("GitHub request failed: {0}")]
    Transport(String),
    /// The response could not be decoded.
    #[error("GitHub response could not be decoded: {0}")]
    Decode(String),
}

impl From<reqwest::Error> for GithubError {
    fn from(error: reqwest::Error) -> Self {
        // `without_url` keeps query strings and hosts out of logs.
        Self::Transport(error.without_url().to_string())
    }
}

/// A minimal client for the endpoints the website needs.
#[derive(Clone)]
pub struct GithubClient {
    http: Client,
    api_url: String,
    token: Option<Secret>,
}

impl GithubClient {
    /// Creates a client. `api_url` is normally `https://api.github.com`.
    pub fn new(api_url: impl Into<String>, token: Option<Secret>) -> Result<Self, GithubError> {
        let mut headers = HeaderMap::new();
        headers.insert(
            USER_AGENT,
            HeaderValue::from_static(concat!("softfern-website-api/", env!("CARGO_PKG_VERSION"))),
        );
        headers.insert(
            "X-GitHub-Api-Version",
            HeaderValue::from_static("2022-11-28"),
        );
        let http = Client::builder()
            .default_headers(headers)
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .build()?;
        Ok(Self {
            http,
            api_url: api_url.into().trim_end_matches('/').to_owned(),
            token,
        })
    }

    fn api_request(&self, url: &str) -> reqwest::RequestBuilder {
        let mut request = self
            .http
            .get(url)
            .header(ACCEPT, "application/vnd.github+json");
        if let Some(token) = &self.token {
            request = request.header(AUTHORIZATION, format!("Bearer {}", token.expose()));
        }
        request
    }

    /// Fetches all published releases of `owner/repo`, newest first.
    ///
    /// When `etag` is given and GitHub reports the first page unchanged,
    /// returns [`FetchOutcome::NotModified`]; such requests do not count
    /// against GitHub's rate limit.
    pub async fn fetch_releases(
        &self,
        owner: &str,
        repo: &str,
        etag: Option<&str>,
    ) -> Result<FetchOutcome, GithubError> {
        let mut url = format!(
            "{}/repos/{owner}/{repo}/releases?per_page=100",
            self.api_url
        );
        let mut releases = Vec::new();
        let mut first_etag = None;

        for page in 0..MAX_PAGES {
            let mut request = self.api_request(&url);
            if page == 0
                && let Some(tag) = etag
            {
                request = request.header(IF_NONE_MATCH, tag);
            }
            let response = request.send().await?;
            let status = response.status();

            if status == StatusCode::NOT_MODIFIED {
                return Ok(FetchOutcome::NotModified);
            }
            if status == StatusCode::NOT_FOUND {
                return Ok(FetchOutcome::NotFound);
            }
            if is_rate_limited(status, response.headers()) {
                return Err(GithubError::RateLimited {
                    reset_at: rate_limit_reset(response.headers()),
                });
            }
            if !status.is_success() {
                return Err(GithubError::Status(status.as_u16()));
            }

            if page == 0 {
                first_etag = response
                    .headers()
                    .get(ETAG)
                    .and_then(|v| v.to_str().ok())
                    .map(str::to_owned);
            }
            let next = response
                .headers()
                .get(LINK)
                .and_then(|v| v.to_str().ok())
                .and_then(next_link);
            let batch: Vec<GhRelease> = response
                .json()
                .await
                .map_err(|e| GithubError::Decode(e.without_url().to_string()))?;
            releases.extend(batch.into_iter().filter(|r| !r.draft));

            match next {
                Some(next) if next.starts_with(&self.api_url) => url = next,
                _ => break,
            }
        }

        Ok(FetchOutcome::Releases {
            releases,
            etag: first_etag,
        })
    }

    /// Downloads a small checksum file attached to a release.
    ///
    /// The API token is deliberately not sent: download URLs redirect to a
    /// different host.
    pub async fn fetch_checksum_file(&self, asset: &GhAsset) -> Result<String, GithubError> {
        if asset.size > MAX_CHECKSUM_FILE_BYTES {
            return Err(GithubError::Decode(
                "checksum file is unexpectedly large".into(),
            ));
        }
        let response = self.http.get(&asset.browser_download_url).send().await?;
        if !response.status().is_success() {
            return Err(GithubError::Status(response.status().as_u16()));
        }
        let bytes = response.bytes().await?;
        if bytes.len() as i64 > MAX_CHECKSUM_FILE_BYTES {
            return Err(GithubError::Decode(
                "checksum file is unexpectedly large".into(),
            ));
        }
        String::from_utf8(bytes.to_vec()).map_err(|e| GithubError::Decode(e.to_string()))
    }
}

fn is_rate_limited(status: StatusCode, headers: &HeaderMap) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS
        || (status == StatusCode::FORBIDDEN
            && headers
                .get("x-ratelimit-remaining")
                .and_then(|v| v.to_str().ok())
                == Some("0"))
}

fn rate_limit_reset(headers: &HeaderMap) -> Option<DateTime<Utc>> {
    if let Some(seconds) = headers
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<i64>().ok())
    {
        return Some(Utc::now() + chrono::Duration::seconds(seconds));
    }
    headers
        .get("x-ratelimit-reset")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<i64>().ok())
        .and_then(|epoch| Utc.timestamp_opt(epoch, 0).single())
}

/// Extracts the `rel="next"` URL from a `Link` header.
pub fn next_link(header: &str) -> Option<String> {
    header.split(',').find_map(|part| {
        let mut sections = part.split(';');
        let url = sections
            .next()?
            .trim()
            .strip_prefix('<')?
            .strip_suffix('>')?;
        sections
            .any(|s| s.trim() == "rel=\"next\"")
            .then(|| url.to_owned())
    })
}

/// Classification of a release asset derived from its file name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetClass {
    /// Target OS.
    pub os: Option<Os>,
    /// Target architecture.
    pub arch: Option<Arch>,
    /// Asset kind.
    pub kind: AssetKind,
    /// Human-readable label.
    pub label: String,
}

/// Returns true if the asset is a checksum file.
pub fn is_checksum_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".sha256")
        || lower.ends_with(".sha256sum")
        || lower.starts_with("sha256sums")
        || lower == "checksums.txt"
}

/// Classifies an asset by file name. Unknown files are kept as `Other`
/// rather than guessed.
pub fn classify_asset(name: &str) -> AssetClass {
    let lower = name.to_ascii_lowercase();
    let tokens: Vec<&str> = lower
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|t| !t.is_empty())
        .collect();
    let has = |needle: &str| tokens.contains(&needle);

    let os = if has("windows") || has("win64") || has("win") || lower.ends_with(".msi") {
        Some(Os::Windows)
    } else if has("macos") || has("darwin") || has("mac") || has("osx") || lower.ends_with(".dmg") {
        Some(Os::Macos)
    } else if has("linux")
        || lower.ends_with(".appimage")
        || lower.ends_with(".deb")
        || lower.ends_with(".rpm")
    {
        Some(Os::Linux)
    } else {
        None
    };

    let arch = if has("x86_64") || has("amd64") || has("x64") {
        Some(Arch::X86_64)
    } else if has("aarch64") || has("arm64") {
        Some(Arch::Arm64)
    } else {
        None
    };

    let (kind, label) = if is_checksum_file(&lower) {
        (AssetKind::Checksum, "SHA-256 checksums")
    } else if lower.ends_with("-setup.exe")
        || lower.ends_with("_setup.exe")
        || lower.ends_with(".msi")
        || lower.ends_with(".pkg")
    {
        (AssetKind::Installer, "Installer")
    } else if lower.ends_with(".appimage") {
        (AssetKind::Appimage, "AppImage")
    } else if lower.ends_with(".dmg") {
        (AssetKind::DiskImage, "Disk image")
    } else if lower.ends_with(".deb") {
        (AssetKind::Package, "Debian package")
    } else if lower.ends_with(".rpm") {
        (AssetKind::Package, "RPM package")
    } else if lower.ends_with(".exe") {
        (AssetKind::Executable, "Standalone executable")
    } else if lower.ends_with(".app.zip") || (os == Some(Os::Macos) && lower.ends_with(".zip")) {
        (AssetKind::Portable, "App bundle (ZIP)")
    } else if lower.ends_with(".zip") {
        (AssetKind::Portable, "Portable ZIP")
    } else if lower.ends_with(".tar.gz")
        || lower.ends_with(".tgz")
        || lower.ends_with(".tar.xz")
        || lower.ends_with(".tar.zst")
    {
        (AssetKind::Archive, "Archive (tar)")
    } else {
        (AssetKind::Other, "File")
    };

    AssetClass {
        os,
        arch,
        kind,
        label: label.to_owned(),
    }
}

/// Parses `sha256sum`-style lines (`<hex>  <file>` or `<hex> *<file>`).
///
/// A file containing only a hash is attributed to `fallback_name`, which is
/// the checksum file name without its `.sha256` suffix.
pub fn parse_checksums(text: &str, fallback_name: Option<&str>) -> HashMap<String, String> {
    let mut result = HashMap::new();
    for line in text.lines() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else { continue };
        if !is_sha256_hex(hash) {
            continue;
        }
        let file = parts.collect::<Vec<_>>().join(" ");
        let file = file
            .trim_start_matches('*')
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or_default()
            .to_owned();
        let file = if file.is_empty() {
            fallback_name.map(str::to_owned)
        } else {
            Some(file)
        };
        if let Some(file) = file {
            result.insert(file, hash.to_ascii_lowercase());
        }
    }
    result
}

/// Returns the hex digest from GitHub's `sha256:<hex>` digest field.
pub fn digest_sha256(digest: Option<&str>) -> Option<String> {
    let hex = digest?.strip_prefix("sha256:")?;
    is_sha256_hex(hex).then(|| hex.to_ascii_lowercase())
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Normalizes a tag into a version (`v1.2.0` → `1.2.0`).
pub fn version_from_tag(tag: &str) -> String {
    let trimmed = tag.trim();
    match trimmed.strip_prefix(['v', 'V']) {
        Some(rest) if rest.starts_with(|c: char| c.is_ascii_digit()) => rest.to_owned(),
        _ => trimmed.to_owned(),
    }
}

/// Produces a short plain-text summary of release notes.
///
/// Uses the first paragraph of prose, or the first few list items, with
/// Markdown syntax removed. Truncated to about 280 characters.
pub fn summarize_markdown(body: &str) -> String {
    const LIMIT: usize = 280;
    let mut paragraph = String::new();
    let mut bullets: Vec<String> = Vec::new();
    let mut in_code = false;

    for raw in body.lines() {
        let line = raw.trim();
        if line.starts_with("```") || line.starts_with("~~~") {
            in_code = !in_code;
            continue;
        }
        if in_code || line.starts_with('|') || line.starts_with("<!--") || line.starts_with('>') {
            continue;
        }
        if line.is_empty() || line.starts_with('#') {
            if !paragraph.is_empty() {
                break;
            }
            if !bullets.is_empty() && line.starts_with('#') {
                break;
            }
            continue;
        }
        if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            if paragraph.is_empty() {
                bullets.push(strip_inline_markdown(item));
                if bullets.len() == 3 {
                    break;
                }
                continue;
            }
            break;
        }
        if !bullets.is_empty() {
            break;
        }
        if !paragraph.is_empty() {
            paragraph.push(' ');
        }
        paragraph.push_str(&strip_inline_markdown(line));
    }

    let text = if paragraph.is_empty() {
        bullets
            .iter()
            .map(|b| b.trim_end_matches('.').to_owned())
            .collect::<Vec<_>>()
            .join("; ")
    } else {
        paragraph
    };
    truncate(&text, LIMIT)
}

fn strip_inline_markdown(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '*' | '_' | '`' => {}
            '!' if chars.peek() == Some(&'[') => {}
            '[' => {
                let mut label = String::new();
                for inner in chars.by_ref() {
                    if inner == ']' {
                        break;
                    }
                    label.push(inner);
                }
                if chars.peek() == Some(&'(') {
                    for inner in chars.by_ref() {
                        if inner == ')' {
                            break;
                        }
                    }
                }
                out.push_str(&label);
            }
            _ => out.push(c),
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    let cut: String = text.chars().take(limit).collect();
    let cut = cut.rsplit_once(' ').map_or(cut.as_str(), |(head, _)| head);
    format!("{}…", cut.trim_end_matches([',', ';', '.', ' ']))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_softfern_assets() {
        let c = classify_asset("softfern-notes-windows-x86_64-setup.exe");
        assert_eq!(
            (c.os, c.arch, c.kind),
            (Some(Os::Windows), Some(Arch::X86_64), AssetKind::Installer)
        );

        let c = classify_asset("softfern-notes-windows-x86_64-portable.zip");
        assert_eq!((c.os, c.kind), (Some(Os::Windows), AssetKind::Portable));

        let c = classify_asset("softfern-calc-windows-x86_64.exe");
        assert_eq!(c.kind, AssetKind::Executable);

        let c = classify_asset("softfern-notes-linux-x86_64.AppImage");
        assert_eq!((c.os, c.kind), (Some(Os::Linux), AssetKind::Appimage));

        let c = classify_asset("softfern-calc-linux-x86_64.tar.gz");
        assert_eq!((c.os, c.kind), (Some(Os::Linux), AssetKind::Archive));

        let c = classify_asset("softfern-notes-macos-aarch64.app.zip");
        assert_eq!(
            (c.os, c.arch, c.kind),
            (Some(Os::Macos), Some(Arch::Arm64), AssetKind::Portable)
        );

        let c = classify_asset("softfern-calc-macos-x86_64.zip");
        assert_eq!(
            (c.os, c.arch, c.label.as_str()),
            (Some(Os::Macos), Some(Arch::X86_64), "App bundle (ZIP)")
        );

        assert_eq!(classify_asset("SHA256SUMS.txt").kind, AssetKind::Checksum);
        assert_eq!(
            classify_asset("softfern-notes-linux-x86_64.sha256").kind,
            AssetKind::Checksum
        );
        assert_eq!(classify_asset("notes.pdf").kind, AssetKind::Other);
        assert_eq!(classify_asset("notes.pdf").os, None);
    }

    #[test]
    fn darwin_is_not_windows() {
        // "darwin" contains "win"; token matching must not misclassify it.
        assert_eq!(
            classify_asset("tool-darwin-arm64.tar.gz").os,
            Some(Os::Macos)
        );
    }

    #[test]
    fn parses_checksum_files() {
        let hash = "a".repeat(64);
        let text = format!(
            "{hash}  softfern-calc-linux-x86_64.tar.gz\n{} *dist/other.zip\n# comment\n",
            "B".repeat(64)
        );
        let map = parse_checksums(&text, None);
        assert_eq!(map.get("softfern-calc-linux-x86_64.tar.gz"), Some(&hash));
        assert_eq!(map.get("other.zip"), Some(&"b".repeat(64)));

        let map = parse_checksums(&format!("{hash}\n"), Some("file.exe"));
        assert_eq!(map.get("file.exe"), Some(&hash));

        assert!(parse_checksums("not-a-hash  file", None).is_empty());
    }

    #[test]
    fn reads_github_digest() {
        let hex = "0123456789abcdef".repeat(4);
        assert_eq!(digest_sha256(Some(&format!("sha256:{hex}"))), Some(hex));
        assert_eq!(digest_sha256(Some("md5:abc")), None);
        assert_eq!(digest_sha256(None), None);
    }

    #[test]
    fn parses_link_header() {
        let header = r#"<https://api.github.com/repos/a/b/releases?page=2>; rel="next", <https://api.github.com/repos/a/b/releases?page=5>; rel="last""#;
        assert_eq!(
            next_link(header).as_deref(),
            Some("https://api.github.com/repos/a/b/releases?page=2")
        );
        assert_eq!(next_link(r#"<https://x>; rel="prev""#), None);
    }

    #[test]
    fn normalizes_versions() {
        assert_eq!(version_from_tag("v0.1.0"), "0.1.0");
        assert_eq!(version_from_tag("0.2.0"), "0.2.0");
        assert_eq!(version_from_tag("version-1"), "version-1");
    }

    #[test]
    fn summarizes_release_notes() {
        let body = "# Softfern Notes v0.1.0\n\nThe **first** official release, built on [Softfern Core](https://x).\n\n## Highlights\n- a";
        assert_eq!(
            summarize_markdown(body),
            "The first official release, built on Softfern Core."
        );

        let body =
            "## Added\n\n- Standard calculator.\n- Scientific mode.\n- Programmer mode.\n- Units.";
        assert_eq!(
            summarize_markdown(body),
            "Standard calculator; Scientific mode; Programmer mode"
        );

        assert_eq!(summarize_markdown(""), "");
        let long = "word ".repeat(200);
        assert!(summarize_markdown(&long).chars().count() <= 281);
    }
}

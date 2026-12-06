//! Environment-based configuration.
//!
//! Every setting is read from the process environment so the service can be
//! configured by Dokploy, Docker Compose or a local `.env` loader without code
//! changes. Secrets are wrapped in [`Secret`] so they never appear in logs.

use std::fmt;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::time::Duration;

/// A string that must never be printed.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    /// Wraps a secret value.
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Returns the secret value. Call only where the value is actually used.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(***)")
    }
}

/// Log output format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    /// Human-readable, coloured output for local development.
    Pretty,
    /// One JSON object per line, for production log collectors.
    Json,
}

/// Errors produced while reading configuration.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// A required variable is not set.
    #[error("required environment variable {0} is not set")]
    Missing(&'static str),
    /// A variable has an invalid value.
    #[error("environment variable {name} is invalid: {reason}")]
    Invalid {
        /// Variable name.
        name: &'static str,
        /// Why the value was rejected.
        reason: String,
    },
}

/// Runtime configuration for the API service.
#[derive(Debug, Clone)]
pub struct Config {
    /// Address the HTTP server binds to.
    pub bind_addr: SocketAddr,
    /// PostgreSQL connection string.
    pub database_url: Secret,
    /// Maximum number of pooled database connections.
    pub database_max_connections: u32,
    /// Run pending migrations when the server starts.
    pub run_migrations: bool,
    /// Origins allowed to call the API from a browser.
    pub cors_allowed_origins: Vec<String>,
    /// Public canonical website URL.
    pub site_url: String,
    /// Public API URL.
    pub public_api_url: String,
    /// Default GitHub organization for catalog repositories.
    pub github_org: String,
    /// Optional GitHub token for higher rate limits. Never sent to the browser.
    pub github_token: Option<Secret>,
    /// GitHub REST API base URL (overridable for tests).
    pub github_api_url: String,
    /// Whether the background GitHub synchronisation runs.
    pub github_sync_enabled: bool,
    /// Interval between GitHub synchronisations.
    pub github_sync_interval: Duration,
    /// Requests allowed per client IP per minute. `0` disables rate limiting.
    pub rate_limit_per_minute: u32,
    /// Trust `X-Real-IP` / `X-Forwarded-For` set by a reverse proxy (Traefik in Dokploy).
    pub trust_proxy_headers: bool,
    /// Bearer token for administrative endpoints. Admin routes are disabled when unset.
    pub admin_token: Option<Secret>,
    /// Optional path to an applications catalog that overrides the bundled one.
    pub catalog_path: Option<PathBuf>,
    /// Log format.
    pub log_format: LogFormat,
}

impl Config {
    /// Reads configuration from the process environment.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Reads configuration through a lookup function. Used by tests.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let get = |key: &str| {
            lookup(key)
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
        };

        let host: IpAddr = parse_or(&get("API_HOST"), "API_HOST", "0.0.0.0".parse().unwrap())?;
        // Dokploy and most platforms set PORT; API_PORT takes precedence when both exist.
        let port_raw = get("API_PORT").or_else(|| get("PORT"));
        let port: u16 = parse_or(&port_raw, "API_PORT", 8080)?;

        let database_url = get("DATABASE_URL").ok_or(ConfigError::Missing("DATABASE_URL"))?;
        if !(database_url.starts_with("postgres://") || database_url.starts_with("postgresql://")) {
            return Err(ConfigError::Invalid {
                name: "DATABASE_URL",
                reason: "must start with postgres:// or postgresql://".into(),
            });
        }

        let site_url = normalize_url(
            get("SITE_URL").unwrap_or_else(|| "https://softfern.sumox.net".into()),
            "SITE_URL",
        )?;
        let public_api_url = normalize_url(
            get("PUBLIC_API_URL").unwrap_or_else(|| "https://api.softfern.sumox.net".into()),
            "PUBLIC_API_URL",
        )?;

        let cors_allowed_origins = match get("CORS_ALLOWED_ORIGINS") {
            Some(raw) => raw
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| normalize_url(s.to_owned(), "CORS_ALLOWED_ORIGINS"))
                .collect::<Result<Vec<_>, _>>()?,
            None => vec![site_url.clone()],
        };

        let github_org = get("GITHUB_ORG").unwrap_or_else(|| "Softfern".into());
        if !is_github_name(&github_org) {
            return Err(ConfigError::Invalid {
                name: "GITHUB_ORG",
                reason: "must be a valid GitHub organization name".into(),
            });
        }

        let interval_secs: u64 = parse_or(
            &get("GITHUB_SYNC_INTERVAL_SECS"),
            "GITHUB_SYNC_INTERVAL_SECS",
            900,
        )?;
        if interval_secs < 60 {
            return Err(ConfigError::Invalid {
                name: "GITHUB_SYNC_INTERVAL_SECS",
                reason: "must be at least 60 seconds to respect GitHub rate limits".into(),
            });
        }

        let log_format = match get("LOG_FORMAT").as_deref() {
            None | Some("json") => LogFormat::Json,
            Some("pretty") => LogFormat::Pretty,
            Some(other) => {
                return Err(ConfigError::Invalid {
                    name: "LOG_FORMAT",
                    reason: format!("expected 'json' or 'pretty', got '{other}'"),
                });
            }
        };

        Ok(Self {
            bind_addr: SocketAddr::new(host, port),
            database_url: Secret::new(database_url),
            database_max_connections: parse_or(
                &get("DATABASE_MAX_CONNECTIONS"),
                "DATABASE_MAX_CONNECTIONS",
                10,
            )?,
            run_migrations: parse_bool(&get("RUN_MIGRATIONS"), "RUN_MIGRATIONS", true)?,
            cors_allowed_origins,
            site_url,
            public_api_url,
            github_org,
            github_token: get("GITHUB_TOKEN").map(Secret::new),
            github_api_url: normalize_url(
                get("GITHUB_API_URL").unwrap_or_else(|| "https://api.github.com".into()),
                "GITHUB_API_URL",
            )?,
            github_sync_enabled: parse_bool(
                &get("GITHUB_SYNC_ENABLED"),
                "GITHUB_SYNC_ENABLED",
                true,
            )?,
            github_sync_interval: Duration::from_secs(interval_secs),
            rate_limit_per_minute: parse_or(
                &get("RATE_LIMIT_PER_MINUTE"),
                "RATE_LIMIT_PER_MINUTE",
                120,
            )?,
            trust_proxy_headers: parse_bool(
                &get("TRUST_PROXY_HEADERS"),
                "TRUST_PROXY_HEADERS",
                false,
            )?,
            admin_token: match get("ADMIN_TOKEN") {
                Some(token) if token.len() < 32 => {
                    return Err(ConfigError::Invalid {
                        name: "ADMIN_TOKEN",
                        reason: "must be at least 32 characters".into(),
                    });
                }
                other => other.map(Secret::new),
            },
            catalog_path: get("CATALOG_PATH").map(PathBuf::from),
            log_format,
        })
    }
}

fn parse_or<T: std::str::FromStr>(
    raw: &Option<String>,
    name: &'static str,
    default: T,
) -> Result<T, ConfigError>
where
    T::Err: fmt::Display,
{
    match raw {
        None => Ok(default),
        Some(value) => value.parse().map_err(|e: T::Err| ConfigError::Invalid {
            name,
            reason: e.to_string(),
        }),
    }
}

fn parse_bool(
    raw: &Option<String>,
    name: &'static str,
    default: bool,
) -> Result<bool, ConfigError> {
    match raw.as_deref().map(str::to_ascii_lowercase).as_deref() {
        None => Ok(default),
        Some("1" | "true" | "yes" | "on") => Ok(true),
        Some("0" | "false" | "no" | "off") => Ok(false),
        Some(other) => Err(ConfigError::Invalid {
            name,
            reason: format!("expected a boolean, got '{other}'"),
        }),
    }
}

fn normalize_url(value: String, name: &'static str) -> Result<String, ConfigError> {
    let trimmed = value.trim().trim_end_matches('/').to_owned();
    if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
        Ok(trimmed)
    } else {
        Err(ConfigError::Invalid {
            name,
            reason: format!("'{trimmed}' must be an http(s) URL"),
        })
    }
}

/// Returns true for valid GitHub user, organization and repository names.
pub fn is_github_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 100
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && !value.starts_with('.')
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn config(vars: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let map: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| ((*k).into(), (*v).into()))
            .collect();
        Config::from_lookup(|key| map.get(key).cloned())
    }

    #[test]
    fn requires_database_url() {
        assert!(matches!(
            config(&[]),
            Err(ConfigError::Missing("DATABASE_URL"))
        ));
    }

    #[test]
    fn applies_defaults() {
        let cfg = config(&[("DATABASE_URL", "postgres://u:p@localhost/db")]).unwrap();
        assert_eq!(cfg.bind_addr.port(), 8080);
        assert_eq!(cfg.github_org, "Softfern");
        assert_eq!(
            cfg.cors_allowed_origins,
            vec!["https://softfern.sumox.net".to_string()]
        );
        assert!(cfg.github_token.is_none());
        assert!(cfg.admin_token.is_none());
    }

    #[test]
    fn port_falls_back_to_platform_port() {
        let cfg = config(&[("DATABASE_URL", "postgres://x"), ("PORT", "9000")]).unwrap();
        assert_eq!(cfg.bind_addr.port(), 9000);
        let cfg = config(&[
            ("DATABASE_URL", "postgres://x"),
            ("PORT", "9000"),
            ("API_PORT", "8081"),
        ])
        .unwrap();
        assert_eq!(cfg.bind_addr.port(), 8081);
    }

    #[test]
    fn secrets_are_redacted_in_debug_output() {
        let cfg = config(&[
            ("DATABASE_URL", "postgres://user:hunter2@db/x"),
            ("GITHUB_TOKEN", "ghp_secret"),
        ])
        .unwrap();
        let debug = format!("{cfg:?}");
        assert!(!debug.contains("hunter2"));
        assert!(!debug.contains("ghp_secret"));
    }

    #[test]
    fn rejects_short_admin_token_and_fast_sync() {
        assert!(config(&[("DATABASE_URL", "postgres://x"), ("ADMIN_TOKEN", "short")]).is_err());
        assert!(
            config(&[
                ("DATABASE_URL", "postgres://x"),
                ("GITHUB_SYNC_INTERVAL_SECS", "5")
            ])
            .is_err()
        );
    }

    #[test]
    fn parses_cors_list() {
        let cfg = config(&[
            ("DATABASE_URL", "postgres://x"),
            (
                "CORS_ALLOWED_ORIGINS",
                "https://a.example/, http://localhost:3000",
            ),
        ])
        .unwrap();
        assert_eq!(
            cfg.cors_allowed_origins,
            vec!["https://a.example", "http://localhost:3000"]
        );
    }
}

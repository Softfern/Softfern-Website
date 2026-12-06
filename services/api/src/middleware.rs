//! Rate limiting and client address resolution.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, Request, State};
use axum::http::HeaderMap;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::error::ApiError;
use crate::state::AppState;

const WINDOW: Duration = Duration::from_secs(60);
const MAX_TRACKED_CLIENTS: usize = 50_000;

/// A fixed-window, per-IP request counter held in memory.
///
/// One API instance is expected; the limit is a safety net against abuse, not
/// a billing mechanism, so per-instance counting is sufficient.
#[derive(Debug)]
pub struct RateLimiter {
    limit: u32,
    exempt_private: bool,
    windows: Mutex<HashMap<IpAddr, (Instant, u32)>>,
}

impl RateLimiter {
    /// Creates a limiter allowing `limit` requests per minute (0 disables it).
    /// Requests from private network addresses are exempt when
    /// `exempt_private` is set, so the website's server-side requests over the
    /// internal Docker network are never throttled.
    pub fn new(limit: u32, exempt_private: bool) -> Self {
        Self {
            limit,
            exempt_private,
            windows: Mutex::new(HashMap::new()),
        }
    }

    /// Records a request; returns the seconds to wait when over the limit.
    pub fn check(&self, ip: IpAddr, now: Instant) -> Result<(), u64> {
        if self.limit == 0 || (self.exempt_private && is_private(ip)) {
            return Ok(());
        }
        let mut windows = self
            .windows
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if windows.len() > MAX_TRACKED_CLIENTS {
            windows.retain(|_, (start, _)| now.duration_since(*start) < WINDOW);
        }
        let entry = windows.entry(ip).or_insert((now, 0));
        if now.duration_since(entry.0) >= WINDOW {
            *entry = (now, 0);
        }
        entry.1 += 1;
        if entry.1 > self.limit {
            let remaining = WINDOW.saturating_sub(now.duration_since(entry.0));
            Err(remaining.as_secs().max(1))
        } else {
            Ok(())
        }
    }
}

/// Returns true for loopback, private, link-local and unique-local addresses.
pub fn is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback() || v4.is_private() || v4.is_link_local(),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_private(IpAddr::V4(v4));
            }
            v6.is_loopback()
                || (v6.segments()[0] & 0xfe00) == 0xfc00
                || (v6.segments()[0] & 0xffc0) == 0xfe80
        }
    }
}

/// Resolves the client address.
///
/// With `trust_proxy`, `X-Real-IP` (set by Traefik) or the right-most
/// `X-Forwarded-For` entry is used; the right-most entry is the one appended by
/// the trusted proxy, so clients cannot spoof it. Otherwise the socket peer is
/// used.
pub fn client_ip(headers: &HeaderMap, peer: Option<IpAddr>, trust_proxy: bool) -> Option<IpAddr> {
    if trust_proxy {
        let real_ip = headers
            .get("x-real-ip")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse().ok());
        if real_ip.is_some() {
            return real_ip;
        }
        let forwarded = headers
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.rsplit(',').next())
            .and_then(|v| v.trim().parse().ok());
        if forwarded.is_some() {
            return forwarded;
        }
    }
    peer
}

/// Axum middleware applying [`RateLimiter`].
pub async fn rate_limit(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let peer = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|c| c.0.ip());
    if let Some(ip) = client_ip(request.headers(), peer, state.config.trust_proxy_headers)
        && let Err(retry_after) = state.rate_limiter.check(ip, Instant::now())
    {
        return ApiError::RateLimited { retry_after }.into_response();
    }
    next.run(request).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_public_clients_per_window() {
        let limiter = RateLimiter::new(2, true);
        let ip: IpAddr = "203.0.113.7".parse().unwrap();
        let start = Instant::now();
        assert!(limiter.check(ip, start).is_ok());
        assert!(limiter.check(ip, start).is_ok());
        assert!(limiter.check(ip, start).is_err());
        assert!(limiter.check(ip, start + WINDOW).is_ok());
    }

    #[test]
    fn exempts_private_networks() {
        let limiter = RateLimiter::new(1, true);
        let ip: IpAddr = "10.0.1.5".parse().unwrap();
        for _ in 0..10 {
            assert!(limiter.check(ip, Instant::now()).is_ok());
        }
        let strict = RateLimiter::new(1, false);
        assert!(strict.check(ip, Instant::now()).is_ok());
        assert!(strict.check(ip, Instant::now()).is_err());
    }

    #[test]
    fn resolves_client_ip_from_trusted_proxy() {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", "1.1.1.1, 198.51.100.4".parse().unwrap());
        let peer = Some("172.18.0.2".parse().unwrap());
        assert_eq!(
            client_ip(&headers, peer, true),
            Some("198.51.100.4".parse().unwrap())
        );
        assert_eq!(client_ip(&headers, peer, false), peer);
        headers.insert("x-real-ip", "198.51.100.9".parse().unwrap());
        assert_eq!(
            client_ip(&headers, peer, true),
            Some("198.51.100.9".parse().unwrap())
        );
    }

    #[test]
    fn private_address_detection() {
        assert!(is_private("127.0.0.1".parse().unwrap()));
        assert!(is_private("192.168.1.1".parse().unwrap()));
        assert!(is_private("fd00::1".parse().unwrap()));
        assert!(!is_private("8.8.8.8".parse().unwrap()));
        assert!(!is_private("2001:db8::1".parse().unwrap()));
    }
}

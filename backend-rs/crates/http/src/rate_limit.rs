//! In-memory sliding-window limiter: a coarse abuse guard, reset on restart.

use std::collections::HashMap;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::StatusCode;
use axum::http::request::Parts;

use crate::ApiError;

pub struct RateLimiter {
    limit: usize,
    window: Duration,
    detail: &'static str,
    hits: Mutex<HashMap<String, Vec<Instant>>>,
}

impl RateLimiter {
    pub fn new(limit: usize, window: Duration, detail: &'static str) -> Self {
        Self {
            limit,
            window,
            detail,
            hits: Mutex::default(),
        }
    }

    /// Records a hit, or fails with 429. Without a key (no client address) nothing is limited.
    pub fn check(&self, key: Option<&str>) -> Result<(), ApiError> {
        self.check_at(key, Instant::now())
    }

    fn check_at(&self, key: Option<&str>, now: Instant) -> Result<(), ApiError> {
        let Some(key) = key else { return Ok(()) };
        let mut hits = self
            .hits
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        // Every key is pruned, so clients that went away do not accumulate.
        hits.retain(|_, times| {
            times.retain(|time| now.duration_since(*time) < self.window);
            !times.is_empty()
        });
        let times = hits.entry(key.to_owned()).or_default();
        if times.len() >= self.limit {
            return Err(ApiError::new(StatusCode::TOO_MANY_REQUESTS, self.detail));
        }
        times.push(now);
        Ok(())
    }
}

/// Who sent the request, for limits per address. A proxy on this machine is believed about whom
/// it speaks for, as uvicorn does by default; any other peer is taken as the client itself.
pub struct ClientAddress(pub Option<String>);

impl<S: Send + Sync> FromRequestParts<S> for ClientAddress {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        let Some(ConnectInfo(peer)) = parts.extensions.get::<ConnectInfo<SocketAddr>>() else {
            return Ok(Self(None));
        };
        let peer = peer.ip().to_string();
        let forwarded = parts.headers.get("x-forwarded-for");
        let forwarded = forwarded.and_then(|value| value.to_str().ok());
        Ok(Self(Some(client_address(peer, forwarded))))
    }
}

const LOCAL_PROXY: &str = "127.0.0.1";

fn client_address(peer: String, forwarded: Option<&str>) -> String {
    if peer != LOCAL_PROXY {
        return peer;
    }
    let hops = forwarded.unwrap_or_default().split(',').map(str::trim);
    // Each proxy appends the address it saw, so the nearest hop is the last one.
    let client = hops
        .rev()
        .find(|hop| !hop.is_empty() && *hop != LOCAL_PROXY);
    client.map_or(peer, str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_local_proxy_is_believed() {
        let address = |peer: &str, forwarded| client_address(peer.to_owned(), forwarded);
        assert_eq!(address("10.0.0.7", Some("1.2.3.4")), "10.0.0.7");
        assert_eq!(address("127.0.0.1", None), "127.0.0.1");
        assert_eq!(address("127.0.0.1", Some("9.9.9.9, 1.2.3.4")), "1.2.3.4");
        assert_eq!(address("127.0.0.1", Some("1.2.3.4, 127.0.0.1")), "1.2.3.4");
    }

    fn limiter(limit: usize) -> RateLimiter {
        RateLimiter::new(limit, Duration::from_secs(60), "slow down please")
    }

    #[test]
    fn allows_up_to_the_limit_then_429() {
        let (limiter, now) = (limiter(2), Instant::now());
        assert!(limiter.check_at(Some("ip"), now).is_ok());
        assert!(limiter.check_at(Some("ip"), now).is_ok());
        let Err(ApiError::Http { status, detail }) = limiter.check_at(Some("ip"), now) else {
            panic!("expected a rejection");
        };
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(detail, "slow down please");
    }

    #[test]
    fn window_slides() {
        let (limiter, now) = (limiter(1), Instant::now());
        assert!(limiter.check_at(Some("ip"), now).is_ok());
        assert!(
            limiter
                .check_at(Some("ip"), now + Duration::from_secs(30))
                .is_err()
        );
        assert!(
            limiter
                .check_at(Some("ip"), now + Duration::from_secs(61))
                .is_ok()
        );
    }

    #[test]
    fn keys_are_independent_and_no_key_is_allowed() {
        let (limiter, now) = (limiter(1), Instant::now());
        assert!(limiter.check_at(Some("a"), now).is_ok());
        assert!(limiter.check_at(Some("b"), now).is_ok());
        assert!(limiter.check_at(Some("a"), now).is_err());
        for _ in 0..5 {
            assert!(limiter.check_at(None, now).is_ok());
        }
    }
}

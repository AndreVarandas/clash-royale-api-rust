//! HTTP plumbing: authentication, retries, and status-to-error mapping.

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::header::{ACCEPT, AUTHORIZATION, RETRY_AFTER};
use reqwest::{Client as HttpClient, StatusCode, Url};
use serde_json::Value;
use tokio::time::sleep;

use crate::error::{ApiError, Error, Result};

pub(crate) const DEFAULT_BASE_URL: &str = "https://api.clashroyale.com/v1";
pub(crate) const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
pub(crate) const DEFAULT_MAX_RETRIES: u32 = 3;
pub(crate) const DEFAULT_RETRY_BACKOFF: Duration = Duration::from_millis(500);
pub(crate) const DEFAULT_MAX_RETRY_DELAY: Duration = Duration::from_secs(60);

/// The shared HTTP transport. Clone it behind an [`Arc`] to share a connection
/// pool and configuration across resources.
#[derive(Clone)]
pub(crate) struct Transport {
    http: HttpClient,
    base_url: Url,
    token: Option<String>,
    max_retries: u32,
    retry_backoff: Duration,
    max_retry_delay: Duration,
}

impl std::fmt::Debug for Transport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Transport")
            .field("base_url", &self.base_url)
            .field("token", &self.token.as_ref().map(|_| "<redacted>"))
            .field("max_retries", &self.max_retries)
            .field("retry_backoff", &self.retry_backoff)
            .field("max_retry_delay", &self.max_retry_delay)
            .finish_non_exhaustive()
    }
}

impl Transport {
    pub(crate) fn new(
        http: HttpClient,
        base_url: Url,
        token: Option<String>,
        max_retries: u32,
        retry_backoff: Duration,
        max_retry_delay: Duration,
    ) -> Self {
        Self {
            http,
            base_url,
            token,
            max_retries,
            retry_backoff,
            max_retry_delay,
        }
    }

    /// Resolve a caller-supplied path, refusing anything that could escape the
    /// configured API origin or inject a query/fragment.
    fn resolve_url(&self, path: &str) -> Result<Url> {
        let lowered = path.to_ascii_lowercase();
        let has_dot_segment = lowered
            .split('/')
            .any(|segment| matches!(segment, "." | ".."));

        if path.contains("://")
            || path.starts_with("//")
            || path.contains('\\')
            || path.contains('?')
            || path.contains('#')
            || lowered.contains("%2e")
            || lowered.contains("%2f")
            || lowered.contains("%5c")
            || has_dot_segment
        {
            return Err(Error::Config(format!(
                "invalid API path {path:?}: use a path relative to the base URL, \
                 without a scheme, query, fragment, or traversal"
            )));
        }

        let url = self
            .base_url
            .join(path.trim_start_matches('/'))
            .map_err(|error| Error::Config(format!("invalid request path {path:?}: {error}")))?;

        if url.origin() != self.base_url.origin() || !url.path().starts_with(self.base_url.path()) {
            return Err(Error::Config(format!(
                "invalid API path {path:?}: it escapes the configured base URL"
            )));
        }

        Ok(url)
    }

    /// GET a path relative to the base URL and decode the JSON body.
    pub(crate) async fn get_json(&self, path: &str, params: &[(String, String)]) -> Result<Value> {
        let mut url = self.resolve_url(path)?;

        if !params.is_empty() {
            let mut query = url.query_pairs_mut();
            for (key, value) in params {
                query.append_pair(key, value);
            }
        }

        let mut attempt = 0_u32;
        #[cfg(feature = "tracing")]
        let started = std::time::Instant::now();
        loop {
            let mut request = self
                .http
                .get(url.clone())
                .header(ACCEPT, "application/json");

            if let Some(token) = &self.token {
                request = request.header(AUTHORIZATION, format!("Bearer {token}"));
            }

            let response = request.send().await?;
            let status = response.status();
            let retry_after = response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .map(ToOwned::to_owned);
            let text = response.text().await?;

            #[cfg(feature = "tracing")]
            tracing::debug!(
                method = "GET",
                path,
                status = status.as_u16(),
                attempt,
                elapsed_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
                "Clash Royale API request finished"
            );

            if status.is_success() {
                if text.trim().is_empty() {
                    return Ok(Value::Null);
                }
                return serde_json::from_str(&text).map_err(|source| Error::Decode {
                    endpoint: path.to_owned(),
                    source,
                });
            }

            let body = match serde_json::from_str(&text) {
                Ok(value) => value,
                Err(_) => Value::String(text),
            };

            if is_retryable(status) && attempt < self.max_retries {
                let delay = retry_delay(
                    retry_after.as_deref(),
                    attempt,
                    self.retry_backoff,
                    self.max_retry_delay,
                );
                #[cfg(feature = "tracing")]
                tracing::debug!(
                    status = status.as_u16(),
                    attempt,
                    delay_ms = u64::try_from(delay.as_millis()).unwrap_or(u64::MAX),
                    path,
                    "retrying Clash Royale API request"
                );
                sleep(delay).await;
                attempt += 1;
                continue;
            }

            return Err(ApiError::from_body(status, body).into());
        }
    }
}

fn is_retryable(status: StatusCode) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error()
}

/// Seconds to wait before the next attempt.
///
/// `Retry-After` may be a number of seconds or an HTTP date. The result is
/// always capped to `max_delay` so a server cannot freeze the client.
fn retry_delay(
    retry_after: Option<&str>,
    attempt: u32,
    base: Duration,
    max_delay: Duration,
) -> Duration {
    if let Some(raw) = retry_after {
        if let Ok(seconds) = raw.trim().parse::<f64>() {
            return duration_from_secs_f64(seconds).min(max_delay);
        }
        if let Ok(when) = httpdate::parse_http_date(raw) {
            let remaining = when.duration_since(SystemTime::now()).unwrap_or_default();
            return remaining.min(max_delay);
        }
    }

    let factor = 1_u32.checked_shl(attempt).unwrap_or(u32::MAX);
    base.saturating_mul(factor)
        .saturating_add(jitter())
        .min(max_delay)
}

fn duration_from_secs_f64(seconds: f64) -> Duration {
    if !seconds.is_finite() || seconds <= 0.0 {
        return Duration::ZERO;
    }
    Duration::try_from_secs_f64(seconds).unwrap_or(Duration::MAX)
}

fn jitter() -> Duration {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| u64::from(elapsed.subsec_nanos()) % 250)
        .unwrap_or(0);
    Duration::from_millis(millis)
}

/// A shared transport handle used by every resource.
pub(crate) type SharedTransport = Arc<Transport>;

#[cfg(test)]
mod tests {
    use super::*;

    fn test_transport() -> Transport {
        Transport::new(
            HttpClient::new(),
            Url::parse("https://api.clashroyale.com/v1/").unwrap(),
            Some("secret-token".to_owned()),
            0,
            Duration::from_millis(1),
            Duration::from_millis(1),
        )
    }

    #[test]
    fn debug_redacts_the_token() {
        let debug = format!("{:?}", test_transport());
        assert!(!debug.contains("secret-token"));
        assert!(debug.contains("<redacted>"));
    }

    #[test]
    fn resolves_relative_paths_under_the_base() {
        let url = test_transport().resolve_url("players/%232PP").unwrap();
        assert_eq!(
            url.as_str(),
            "https://api.clashroyale.com/v1/players/%232PP"
        );
    }

    #[test]
    fn rejects_absolute_urls_and_path_traversal() {
        let transport = test_transport();
        for path in [
            "https://evil.example/steal",
            "//evil.example/steal",
            "../players",
            "..%2fplayers",
            "..\\players",
            "cards?injected=1",
            "cards#fragment",
        ] {
            assert!(
                matches!(transport.resolve_url(path), Err(Error::Config(_))),
                "{path:?} should be rejected"
            );
        }
    }

    #[test]
    fn retry_after_seconds_is_honoured() {
        let delay = retry_delay(
            Some("2.5"),
            0,
            Duration::from_millis(100),
            Duration::from_secs(60),
        );
        assert_eq!(delay, Duration::from_millis(2500));
    }

    #[test]
    fn retry_after_is_capped() {
        let delay = retry_delay(
            Some("3600"),
            0,
            Duration::from_millis(100),
            Duration::from_secs(5),
        );
        assert_eq!(delay, Duration::from_secs(5));
    }

    #[test]
    fn backoff_grows_with_attempts() {
        let first = retry_delay(None, 0, Duration::from_millis(100), Duration::from_secs(60));
        let second = retry_delay(None, 1, Duration::from_millis(100), Duration::from_secs(60));
        assert!(first >= Duration::from_millis(100));
        assert!(second >= Duration::from_millis(200));
    }
}

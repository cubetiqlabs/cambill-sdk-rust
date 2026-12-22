//! Internal hardened HTTP transport with TLS 1.2+, redirect rejection,
//! bounded response reads, automatic UUID v4 idempotency keys, and jittered retries.

use std::time::Duration;

use reqwest::header::{ACCEPT, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue};
use reqwest::{Method, Response};
use serde::Serialize;
use serde::de::DeserializeOwned;
use url::Url;
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::config::{
    ClientConfig, DEFAULT_KHQR_TIMEOUT, DEFAULT_MAX_RESPONSE_BYTES, DEFAULT_USER_AGENT, RETRY_CAP,
};
use crate::error::{Error, Result};

pub(crate) struct Transport {
    http: reqwest::Client,
    base_url: String,
    api_key: Zeroizing<String>,
    timeout: Duration,
    max_retries: u32,
    extra_headers: HeaderMap,
    max_response_bytes: usize,
}

impl Transport {
    pub(crate) fn new(cfg: ClientConfig) -> Result<Self> {
        let cfg = cfg.validate()?;

        let mut extra_headers = HeaderMap::new();
        for (k, v) in &cfg.headers {
            let name = HeaderName::from_bytes(k.as_bytes())
                .map_err(|e| Error::InvalidConfig(format!("invalid header name {k:?}: {e}")))?;
            let value = HeaderValue::from_str(v).map_err(|e| {
                Error::InvalidConfig(format!("invalid header value for {k:?}: {e}"))
            })?;
            extra_headers.insert(name, value);
        }

        // Built here, never supplied: a client that follows redirects would send the key on.
        let http = hardened_client()
            .pool_max_idle_per_host(32)
            .pool_idle_timeout(Duration::from_secs(90))
            .connect_timeout(Duration::from_secs(10))
            .user_agent(&cfg.user_agent)
            .build()?;

        Ok(Self {
            http,
            base_url: cfg.base_url,
            api_key: cfg.api_key,
            timeout: cfg.timeout,
            max_retries: cfg.max_retries,
            extra_headers,
            max_response_bytes: cfg.max_response_bytes,
        })
    }

    pub(crate) async fn request_json<B, T>(
        &self,
        method: Method,
        path: &str,
        query: &[(String, String)],
        body: Option<&B>,
        explicit_idempotency_key: Option<&str>,
    ) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        let raw = self
            .send_with_retries(method, path, query, body, explicit_idempotency_key)
            .await?;
        serde_json::from_slice(&raw).map_err(Error::Serialization)
    }

    pub(crate) async fn request_empty<B>(
        &self,
        method: Method,
        path: &str,
        query: &[(String, String)],
        body: Option<&B>,
        explicit_idempotency_key: Option<&str>,
    ) -> Result<()>
    where
        B: Serialize + ?Sized,
    {
        let _ = self
            .send_with_retries(method, path, query, body, explicit_idempotency_key)
            .await?;
        Ok(())
    }

    async fn send_with_retries<B>(
        &self,
        method: Method,
        path: &str,
        query: &[(String, String)],
        body: Option<&B>,
        explicit_idempotency_key: Option<&str>,
    ) -> Result<Vec<u8>>
    where
        B: Serialize + ?Sized,
    {
        let encoded_body = match body {
            Some(b) => Some(serde_json::to_vec(b)?),
            None => None,
        };

        // Generate Idempotency-Key once before the retry loop for POST requests.
        let idempotency_key = match explicit_idempotency_key
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(explicit) => Some(explicit.to_owned()),
            None if method == Method::POST => Some(Uuid::new_v4().to_string()),
            None => None,
        };

        let mut url = Url::parse(&format!("{}{}", self.base_url, path))
            .map_err(|e| Error::InvalidConfig(format!("failed to build request URL: {e}")))?;
        if !query.is_empty() {
            let mut pairs = url.query_pairs_mut();
            for (k, v) in query {
                pairs.append_pair(k, v);
            }
        }

        let mut last_err: Option<Error> = None;

        for attempt in 0..=self.max_retries {
            if attempt > 0 {
                let retry_after = last_err.as_ref().and_then(Error::retry_after);
                let delay = compute_backoff(attempt - 1, retry_after);
                tokio::time::sleep(delay).await;
            }

            match self
                .send_attempt(
                    method.clone(),
                    url.clone(),
                    encoded_body.as_deref(),
                    idempotency_key.as_deref(),
                )
                .await
            {
                Ok(bytes) => return Ok(bytes),
                Err(err) => {
                    let should_retry = err.retryable() && attempt < self.max_retries;
                    last_err = Some(err);
                    if !should_retry {
                        break;
                    }
                }
            }
        }

        Err(last_err.expect("at least one attempt must execute"))
    }

    async fn send_attempt(
        &self,
        method: Method,
        url: Url,
        body: Option<&[u8]>,
        idempotency_key: Option<&str>,
    ) -> Result<Vec<u8>> {
        let mut req = self
            .http
            .request(method, url)
            .timeout(self.timeout)
            .header("x-api-key", self.api_key.as_str())
            .header(ACCEPT, "application/json");

        for (k, v) in &self.extra_headers {
            req = req.header(k, v);
        }

        if let Some(key) = idempotency_key {
            req = req.header("Idempotency-Key", key);
        }

        if let Some(bytes) = body {
            req = req
                .header(CONTENT_TYPE, "application/json")
                .body(bytes.to_vec());
        }

        read_response(req.send().await?, self.max_response_bytes).await
    }
}

/// TLS 1.2+ and no redirects.
fn hardened_client() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .min_tls_version(reqwest::tls::Version::TLS_1_2)
        .redirect(reqwest::redirect::Policy::none())
}

/// Reads a public (keyless) URL: redirects rejected, size capped, problem+json as an [`Error`].
pub(crate) async fn public_get(
    url: &str,
    timeout: Option<Duration>,
    client: Option<&reqwest::Client>,
) -> Result<Vec<u8>> {
    let http = match client {
        Some(custom) => custom.clone(),
        None => hardened_client().user_agent(DEFAULT_USER_AGENT).build()?,
    };
    let resp = http
        .get(url)
        .timeout(timeout.unwrap_or(DEFAULT_KHQR_TIMEOUT))
        .send()
        .await?;
    read_response(resp, DEFAULT_MAX_RESPONSE_BYTES).await
}

/// The body of a 2xx answer; anything else is an [`Error`].
async fn read_response(resp: Response, max_bytes: usize) -> Result<Vec<u8>> {
    let status = resp.status();
    if status.is_redirection() {
        return Err(Error::RedirectRejected(status.as_u16()));
    }
    let headers = resp.headers().clone();
    let body = read_bounded_body(resp, max_bytes).await?;
    if !status.is_success() {
        return Err(Error::from_api_response(status.as_u16(), &headers, body));
    }
    Ok(body)
}

async fn read_bounded_body(mut resp: Response, max_bytes: usize) -> Result<Vec<u8>> {
    if let Some(len) = resp.content_length() {
        if len as usize > max_bytes {
            return Err(Error::ResponseTooLarge(max_bytes));
        }
    }

    let mut buf = Vec::new();
    while let Some(chunk) = resp.chunk().await? {
        if buf.len().saturating_add(chunk.len()) > max_bytes {
            return Err(Error::ResponseTooLarge(max_bytes));
        }
        buf.extend_from_slice(&chunk);
    }
    Ok(buf)
}

/// Computes retry backoff: honors `Retry-After` if present, otherwise uses exponential backoff
/// (`300ms * 2^attempt`, capped at 5s) with `0.5..=1.0` jitter, hard-capped at [`RETRY_CAP`].
pub(crate) fn compute_backoff(attempt: u32, retry_after: Option<Duration>) -> Duration {
    if let Some(ra) = retry_after {
        return ra.min(RETRY_CAP);
    }
    let exp = 2_f64.powi(attempt.min(16) as i32);
    let base_ms = (300.0 * exp).min(5000.0);
    let jitter = 0.5 + rand::random::<f64>() * 0.5;
    Duration::from_millis((base_ms * jitter) as u64).min(RETRY_CAP)
}

/// Validates a resource ID against path traversal and control characters, returning
/// an RFC 3986 percent-encoded path segment.
pub(crate) fn validate_resource_id(id: &str) -> Result<String> {
    if id.is_empty() || id == "." || id == ".." || id.chars().any(is_disallowed_id_char) {
        return Err(Error::InvalidId("Invalid resource id".to_owned()));
    }
    Ok(percent_encode_path_segment(id))
}

fn is_disallowed_id_char(c: char) -> bool {
    matches!(c, '/' | '\\' | '%') || c.is_whitespace() || (c as u32) <= 0x1f || (c as u32) == 0x7f
}

fn percent_encode_path_segment(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for &b in input.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push('%');
            out.push_str(&format!("{b:02X}"));
        }
    }
    out
}

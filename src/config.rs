//! Client configuration, builder, environment helpers, and SDK constants.

use std::collections::HashMap;
use std::fmt;
use std::time::Duration;

use url::Url;
use zeroize::Zeroizing;

use crate::client::Client;
use crate::error::{Error, Result};

/// Canonical SDK name.
pub const SDK_NAME: &str = "cambill-sdk-rust";

/// Current SDK semantic version.
pub const SDK_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Default `User-Agent` header value.
pub const DEFAULT_USER_AGENT: &str = concat!("cambill-sdk-rust/", env!("CARGO_PKG_VERSION"));

/// Production CamBill API base URL.
pub const DEFAULT_BASE_URL: &str = "https://cambill.cubis.tech";

/// Default per-attempt HTTP timeout (30 seconds).
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// Default timeout for the keyless calls: [`crate::render_khqr`] and open data (15 seconds).
pub const DEFAULT_KHQR_TIMEOUT: Duration = Duration::from_secs(15);

/// Default maximum retry attempts after transient 429, 5xx, or network failures.
pub const DEFAULT_MAX_RETRIES: u32 = 2;

/// Hard upper bound for `Retry-After` or exponential backoff delays (30 seconds).
pub const RETRY_CAP: Duration = Duration::from_secs(30);

/// Default maximum API response body size (10 MiB) to guard against memory exhaustion.
pub const DEFAULT_MAX_RESPONSE_BYTES: usize = 10 * 1024 * 1024;

/// Default replay-protection tolerance for webhook signatures (300 seconds).
pub const DEFAULT_WEBHOOK_TOLERANCE: Duration = Duration::from_secs(300);

/// Default maximum HTTP webhook body size (1 MiB).
pub const DEFAULT_MAX_WEBHOOK_BODY_BYTES: usize = 1024 * 1024;

/// HTTP header carrying CamBill webhook signatures.
pub const WEBHOOK_SIGNATURE_HEADER: &str = "X-Cambill-Signature";

/// Environment variable read by [`Client::from_env`] for the API key.
pub const ENV_API_KEY: &str = "CAMBILL_API_KEY";

/// Optional environment variable read by [`Client::from_env`] for the API base URL.
pub const ENV_BASE_URL: &str = "CAMBILL_BASE_URL";

/// Standard environment variable name for the CamBill webhook signing secret.
pub const ENV_WEBHOOK_SECRET: &str = "CAMBILL_WEBHOOK_SECRET";

/// Configuration for constructing a [`Client`].
///
/// The API key is stored in [`Zeroizing<String>`] so its heap memory is scrubbed on drop,
/// and redacted in [`fmt::Debug`] output.
#[derive(Clone)]
pub struct ClientConfig {
    pub(crate) api_key: Zeroizing<String>,
    /// Base URL for the CamBill API (defaults to [`DEFAULT_BASE_URL`]).
    pub base_url: String,
    /// Per-attempt HTTP timeout (defaults to [`DEFAULT_TIMEOUT`]).
    pub timeout: Duration,
    /// Maximum retries on 429, 5xx, or transport failures (defaults to [`DEFAULT_MAX_RETRIES`]).
    pub max_retries: u32,
    /// Extra static HTTP headers merged into every request.
    pub headers: HashMap<String, String>,
    /// Custom `User-Agent` header (defaults to [`DEFAULT_USER_AGENT`]).
    pub user_agent: String,
    /// Maximum allowed response body size in bytes (defaults to [`DEFAULT_MAX_RESPONSE_BYTES`]).
    pub max_response_bytes: usize,
}

impl fmt::Debug for ClientConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClientConfig")
            .field("api_key", &"[REDACTED]")
            .field("base_url", &self.base_url)
            .field("timeout", &self.timeout)
            .field("max_retries", &self.max_retries)
            .field("user_agent", &self.user_agent)
            .field("max_response_bytes", &self.max_response_bytes)
            .finish()
    }
}

impl ClientConfig {
    /// Creates a new [`ClientConfig`] with secure defaults for the given API key.
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: Zeroizing::new(api_key.into()),
            base_url: DEFAULT_BASE_URL.to_owned(),
            timeout: DEFAULT_TIMEOUT,
            max_retries: DEFAULT_MAX_RETRIES,
            headers: HashMap::new(),
            user_agent: DEFAULT_USER_AGENT.to_owned(),
            max_response_bytes: DEFAULT_MAX_RESPONSE_BYTES,
        }
    }

    /// Reads [`ENV_API_KEY`] and optional [`ENV_BASE_URL`] from process environment variables.
    pub fn from_env() -> Result<Self> {
        let api_key = std::env::var(ENV_API_KEY).map_err(|_| {
            Error::InvalidConfig(format!("{ENV_API_KEY} environment variable is not set"))
        })?;
        let mut cfg = Self::new(api_key);
        if let Ok(base_url) = std::env::var(ENV_BASE_URL) {
            if !base_url.trim().is_empty() {
                cfg.base_url = base_url;
            }
        }
        Ok(cfg)
    }

    /// Validates and normalizes configuration fields.
    pub(crate) fn validate(mut self) -> Result<Self> {
        let trimmed_key = self.api_key.trim().to_owned();
        if !is_valid_api_key(&trimmed_key) {
            return Err(Error::InvalidConfig(
                "api_key must start with khpay_test_ or khpay_live_".to_owned(),
            ));
        }
        self.api_key = Zeroizing::new(trimmed_key);

        self.base_url = normalize_base_url(&self.base_url)?;

        if self.timeout.is_zero() {
            self.timeout = DEFAULT_TIMEOUT;
        }
        if self.max_response_bytes == 0 {
            self.max_response_bytes = DEFAULT_MAX_RESPONSE_BYTES;
        }
        if self.user_agent.trim().is_empty() {
            self.user_agent = DEFAULT_USER_AGENT.to_owned();
        }
        Ok(self)
    }
}

/// Fluent builder for constructing a [`Client`].
#[derive(Debug, Clone)]
pub struct ClientBuilder {
    config: ClientConfig,
}

impl ClientBuilder {
    /// Starts a builder with the required CamBill API key (`khpay_test_...` or `khpay_live_...`).
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            config: ClientConfig::new(api_key),
        }
    }

    /// Overrides the CamBill API base URL.
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.config.base_url = base_url.into();
        self
    }

    /// Sets the per-attempt request timeout.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.config.timeout = timeout;
        self
    }

    /// Sets the maximum number of retries on 429, 5xx, or transport failures (`0` disables retries).
    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.config.max_retries = max_retries;
        self
    }

    /// Adds a static HTTP header included on every outgoing request.
    pub fn header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.config.headers.insert(key.into(), value.into());
        self
    }

    /// Overrides the default `User-Agent` header.
    pub fn user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.config.user_agent = user_agent.into();
        self
    }

    /// Caps the maximum API response body size in bytes.
    pub fn max_response_bytes(mut self, limit: usize) -> Self {
        self.config.max_response_bytes = limit;
        self
    }

    /// Validates configuration and builds the [`Client`].
    pub fn build(self) -> Result<Client> {
        Client::with_config(self.config)
    }
}

pub(crate) fn is_valid_api_key(key: &str) -> bool {
    (key.starts_with("khpay_test_") && key.len() > "khpay_test_".len())
        || (key.starts_with("khpay_live_") && key.len() > "khpay_live_".len())
}

pub(crate) fn normalize_base_url(raw: &str) -> Result<String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(Error::InvalidConfig("base_url is required".to_owned()));
    }
    let parsed = Url::parse(trimmed)
        .map_err(|e| Error::InvalidConfig(format!("invalid base_url {raw:?}: {e}")))?;

    match parsed.scheme() {
        "https" | "http" => {}
        other => {
            return Err(Error::InvalidConfig(format!(
                "base_url must use http or https scheme, got {other:?}"
            )));
        }
    }
    if parsed.host_str().is_none() {
        return Err(Error::InvalidConfig(format!(
            "base_url is missing a host: {raw:?}"
        )));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(Error::InvalidConfig(
            "base_url must not contain embedded credentials".to_owned(),
        ));
    }
    if parsed.query().is_some() || parsed.fragment().is_some() {
        return Err(Error::InvalidConfig(
            "base_url must not contain query parameters or fragments".to_owned(),
        ));
    }
    Ok(trimmed.to_owned())
}

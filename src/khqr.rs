//! Public KHQR image URL builder and renderer (`/v1/khqr`, no API key required).

use std::time::Duration;

use url::Url;

use crate::config::{DEFAULT_BASE_URL, normalize_base_url};
use crate::error::{Error, Result};
use crate::transport::public_get;

/// Output image format for KHQR card rendering.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum KhqrFormat {
    /// 300x450 SVG card (default).
    #[default]
    Svg,
    /// 600x900 PNG card.
    Png,
}

/// Options for [`khqr_image_url`] and [`render_khqr`].
#[derive(Debug, Clone, Default)]
pub struct KhqrOptions {
    /// Overrides [`DEFAULT_BASE_URL`].
    pub base_url: Option<String>,
    /// Output image format (`Svg` by default).
    pub format: KhqrFormat,
    /// Request timeout for [`render_khqr`] (defaults to [`crate::DEFAULT_KHQR_TIMEOUT`], 15s).
    pub timeout: Option<Duration>,
    /// Optional custom `reqwest::Client`.
    pub http_client: Option<reqwest::Client>,
}

/// Builds the public `GET /v1/khqr` image URL for a KHQR EMV string (no API key required).
pub fn khqr_image_url(qr_string: &str, opts: Option<&KhqrOptions>) -> Result<String> {
    let clean_qr = qr_string.trim();
    if clean_qr.is_empty() {
        return Err(Error::InvalidInput("qr_string is required".to_owned()));
    }

    let raw_base = opts
        .and_then(|o| o.base_url.as_deref())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(DEFAULT_BASE_URL);
    let base = normalize_base_url(raw_base)?;

    let mut url = Url::parse(&format!("{base}/v1/khqr"))
        .map_err(|e| Error::InvalidConfig(format!("failed to build KHQR URL: {e}")))?;

    {
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair("qr_string", clean_qr);
        if matches!(opts.map(|o| o.format), Some(KhqrFormat::Png)) {
            pairs.append_pair("format", "png");
        }
    }

    Ok(url.into())
}

/// Fetches the rendered KHQR card bytes (SVG XML or PNG binary) from `/v1/khqr`.
///
/// No API key is required. Redirects are rejected and response size is bounded.
pub async fn render_khqr(qr_string: &str, opts: Option<&KhqrOptions>) -> Result<Vec<u8>> {
    let target_url = khqr_image_url(qr_string, opts)?;
    public_get(
        &target_url,
        opts.and_then(|o| o.timeout),
        opts.and_then(|o| o.http_client.as_ref()),
    )
    .await
}

//! Constant-time HMAC-SHA256 webhook signing, verification, and typed event parsing.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hmac::{Hmac, KeyInit, Mac};
use serde::de::DeserializeOwned;
use sha2::Sha256;
use subtle::ConstantTimeEq;

use crate::config::DEFAULT_WEBHOOK_TOLERANCE;
use crate::error::{Error, Result};
use crate::types::Event;

type HmacSha256 = Hmac<Sha256>;

/// Input parameters for [`verify_webhook`] and [`construct_event`].
#[derive(Debug, Clone)]
pub struct VerifyWebhookInput<'a> {
    /// Exact raw HTTP request body bytes received from CamBill.
    pub payload: &'a [u8],
    /// Raw `X-Cambill-Signature` header value (`t=<unix>,v1=<hex>[,v1=<hex>]`).
    pub signature: &'a str,
    /// Webhook signing secret (`whsec_...`).
    pub secret: &'a str,
    /// Maximum allowed clock skew / replay window (defaults to [`DEFAULT_WEBHOOK_TOLERANCE`], 300s).
    pub tolerance: Option<Duration>,
    /// Optional timestamp override for deterministic testing (defaults to `SystemTime::now()`).
    pub now: Option<SystemTime>,
}

impl<'a> VerifyWebhookInput<'a> {
    /// The raw body, the `X-Cambill-Signature` header and the signing secret, with the
    /// default 300s tolerance.
    pub fn new(payload: &'a [u8], signature: &'a str, secret: &'a str) -> Self {
        Self {
            payload,
            signature,
            secret,
            tolerance: None,
            now: None,
        }
    }
}

/// Computes an `X-Cambill-Signature` header (`t=<unix>,v1=<hex>`) using HMAC-SHA256
/// over `<unix>.<payload>`. Useful for unit tests and local webhook fixtures.
pub fn sign_webhook(payload: &[u8], secret: &str, at: Option<SystemTime>) -> String {
    let ts = unix_seconds(at.unwrap_or_else(SystemTime::now));
    let mac = compute_webhook_mac(secret, ts, payload);
    format!("t={ts},v1={}", hex::encode(mac))
}

/// Verifies an `X-Cambill-Signature` header in constant time, supporting multiple `v1=`
/// signatures for zero-downtime secret rotation and enforcing replay-window tolerance.
pub fn verify_webhook(input: &VerifyWebhookInput<'_>) -> Result<()> {
    if input.secret.trim().is_empty() {
        return Err(Error::InvalidSignature(
            "webhook secret is required".to_owned(),
        ));
    }
    if input.signature.trim().is_empty() {
        return Err(Error::InvalidSignature(
            "missing X-Cambill-Signature header".to_owned(),
        ));
    }

    let (ts, v1_sigs) = parse_signature_header(input.signature).ok_or_else(|| {
        Error::InvalidSignature("malformed X-Cambill-Signature header".to_owned())
    })?;
    if v1_sigs.is_empty() {
        return Err(Error::InvalidSignature(
            "no v1 signature present in X-Cambill-Signature header".to_owned(),
        ));
    }

    let tolerance = input.tolerance.unwrap_or(DEFAULT_WEBHOOK_TOLERANCE);
    let now_ts = unix_seconds(input.now.unwrap_or_else(SystemTime::now));
    let diff = now_ts.abs_diff(ts);
    if diff > tolerance.as_secs() {
        return Err(Error::InvalidSignature(
            "webhook timestamp outside tolerance window".to_owned(),
        ));
    }

    let expected = compute_webhook_mac(input.secret, ts, input.payload);
    for sig_hex in v1_sigs {
        if sig_hex.len() != 64 {
            continue;
        }
        if let Ok(actual) = hex::decode(sig_hex) {
            if actual.len() == expected.len() && bool::from(expected.ct_eq(actual.as_slice())) {
                return Ok(());
            }
        }
    }

    Err(Error::InvalidSignature(
        "webhook signature verification failed".to_owned(),
    ))
}

/// Verifies the webhook signature and parses the raw JSON payload into an [`Event`].
pub fn construct_event(input: &VerifyWebhookInput<'_>) -> Result<Event> {
    verify_webhook(input)?;
    serde_json::from_slice(input.payload)
        .map_err(|e| Error::InvalidPayload(format!("webhook payload is not valid JSON: {e}")))
}

/// Decodes `event.data` into a strongly typed CamBill resource struct `T`.
pub fn decode_event_data<T: DeserializeOwned>(event: &Event) -> Result<T> {
    serde_json::from_value(event.data.clone())
        .map_err(|e| Error::InvalidPayload(format!("failed to decode event data: {e}")))
}

fn unix_seconds(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn compute_webhook_mac(secret: &str, ts: u64, payload: &[u8]) -> [u8; 32] {
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC-SHA256 accepts any key size");
    mac.update(ts.to_string().as_bytes());
    mac.update(b".");
    mac.update(payload);
    mac.finalize().into_bytes().into()
}

fn parse_signature_header(header: &str) -> Option<(u64, Vec<&str>)> {
    let mut ts: Option<u64> = None;
    let mut sigs = Vec::new();

    for part in header.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some((k, v)) = trimmed.split_once('=') else {
            continue;
        };
        let k = k.trim();
        let v = v.trim();
        match k {
            "t" => {
                let parsed = v.parse::<u64>().ok()?;
                ts = Some(parsed);
            }
            "v1" if !v.is_empty() => sigs.push(v),
            _ => {}
        }
    }

    ts.map(|t| (t, sigs))
}

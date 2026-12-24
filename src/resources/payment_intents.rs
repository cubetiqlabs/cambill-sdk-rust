//! Payment Intents API (`/v1/payment-intents`).

use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::transport::{Transport, validate_resource_id};
use crate::types::{Currency, Mode};

/// Lifecycle state of a [`PaymentIntent`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentIntentStatusValue {
    /// Waiting for customer payment.
    RequiresPaymentMethod,
    /// Payment settled successfully.
    Succeeded,
    /// Payment window expired before settlement.
    Expired,
    /// A value this SDK version does not know yet.
    #[serde(untagged)]
    Other(String),
}

/// Request payload for `POST /v1/payment-intents`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentIntentInput {
    /// Amount in minor units (USD cents or KHR riel).
    pub amount: i64,
    /// Currency code (`USD` or `KHR`).
    pub currency: Currency,
    /// Your own reference, such as an order number: plain text, up to 30 characters.
    /// Reusing an open or paid payment's returns that payment, with `reused` and
    /// `warning`; reusing an expired one's is a 409 without `reissue`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// When `external_id` belongs to an expired payment, create a new one with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reissue: Option<bool>,
    /// Your own id for the customer, up to 255 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<String>,
    /// Shown to the payer, up to 120 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Your own notes, never shown to the payer, up to 500 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<String>,
    /// Minutes until it expires (`5..=43200`, default 1440).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_in: Option<u32>,
    /// Return this method's QR with the payment: `bakong_khqr`, `abapay_khqr` or `aba_link`.
    /// Omitted: Bakong. `aba_link` moves real money even with a test key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qr_method: Option<String>,
    /// Redirect URL after successful payment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub success_url: Option<String>,
    /// Redirect URL if payment is canceled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancel_url: Option<String>,
}

impl PaymentIntentInput {
    /// Creates a minimal [`PaymentIntentInput`] with amount (minor units) and currency.
    pub fn new(amount: i64, currency: Currency) -> Self {
        Self {
            amount,
            currency,
            external_id: None,
            reissue: None,
            customer_id: None,
            description: None,
            metadata: None,
            expires_in: None,
            qr_method: None,
            success_url: None,
            cancel_url: None,
        }
    }
}

/// Lightweight status returned by `GET /v1/payment-intents/{id}/status`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentIntentStatus {
    /// PaymentIntent identifier.
    pub id: String,
    /// Current status.
    pub status: PaymentIntentStatusValue,
}

/// CamBill PaymentIntent resource.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentIntent {
    /// Unique identifier (`pi_...`).
    pub id: String,
    /// Object type (`"payment_intent"`).
    pub object: String,
    /// Environment mode (`test` or `live`).
    pub mode: Mode,
    /// Amount in minor units.
    pub amount: i64,
    /// Currency code.
    pub currency: Currency,
    /// Current lifecycle status.
    pub status: PaymentIntentStatusValue,
    /// Merchant external ID, if set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Associated customer ID, if set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<String>,
    /// Description, if set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Opaque metadata string, if set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<String>,
    /// Settling bank provider, if settled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bank_provider: Option<String>,
    /// Bank transaction reference ID, if settled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bank_tx_id: Option<String>,
    /// Receipt number, if issued.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt_no: Option<String>,
    /// Receipt URL, if issued.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt_url: Option<String>,
    /// Short address for `receipt_url`, when short links are on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_receipt_url: Option<String>,
    /// Campaign ID, if linked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub campaign_id: Option<String>,
    /// Configured success redirect URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub success_url: Option<String>,
    /// Configured cancel redirect URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancel_url: Option<String>,
    /// Client secret for frontend widgets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
    /// Hosted checkout link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_link: Option<String>,
    /// On create, `true` when `external_id` was already used: nothing new was created.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reused: Option<bool>,
    /// On create, with `reused`: what happened, for a person to read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
    /// KHQR EMV payload string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qr_string: Option<String>,
    /// KHQR method indicator.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qr_method: Option<String>,
    /// KHQR expiration timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qr_expires_at: Option<String>,
    /// Set on create when `qr_method` was asked for but no QR could be had.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qr_error: Option<String>,
    /// ISO-8601 creation timestamp.
    pub created_at: String,
    /// ISO-8601 expiration timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// ISO-8601 settlement timestamp, if paid.
    #[serde(default)]
    pub settled_at: Option<String>,
}

/// Service handle for `/v1/payment-intents`.
pub struct PaymentIntentsService<'a> {
    transport: &'a Transport,
    idempotency_key: Option<&'a str>,
}

impl<'a> PaymentIntentsService<'a> {
    pub(crate) fn new(transport: &'a Transport, idempotency_key: Option<&'a str>) -> Self {
        Self {
            transport,
            idempotency_key,
        }
    }

    /// Creates a new payment intent via `POST /v1/payment-intents`.
    pub async fn create(&self, input: &PaymentIntentInput) -> Result<PaymentIntent> {
        self.transport
            .request_json(
                Method::POST,
                "/v1/payment-intents",
                &[],
                Some(input),
                self.idempotency_key,
            )
            .await
    }

    /// Fetches a payment intent by ID via `GET /v1/payment-intents/{id}`.
    pub async fn retrieve(&self, id: &str) -> Result<PaymentIntent> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/payment-intents/{safe_id}");
        self.transport
            .request_json::<(), _>(Method::GET, &path, &[], None, self.idempotency_key)
            .await
    }

    /// Fetches the lightweight status via `GET /v1/payment-intents/{id}/status`.
    pub async fn status(&self, id: &str) -> Result<PaymentIntentStatus> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/payment-intents/{safe_id}/status");
        self.transport
            .request_json::<(), _>(Method::GET, &path, &[], None, self.idempotency_key)
            .await
    }
}

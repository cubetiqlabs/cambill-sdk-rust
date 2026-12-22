//! Prices API (`/v1/prices`).

use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::transport::{Transport, validate_resource_id};
use crate::types::{Currency, ListParams, Metadata, Mode, Page};

/// Distinguishes one-time and recurring prices.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PriceType {
    /// One-time charge.
    OneTime,
    /// Recurring subscription charge.
    Recurring,
    /// A value this SDK version does not know yet.
    #[serde(untagged)]
    Other(String),
}

impl PriceType {
    pub(crate) fn as_str(&self) -> &str {
        match self {
            Self::OneTime => "one_time",
            Self::Recurring => "recurring",
            Self::Other(v) => v,
        }
    }
}

/// Recurring billing cadence.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BillingInterval {
    /// Daily cadence.
    Day,
    /// Weekly cadence.
    Week,
    /// Monthly cadence.
    Month,
    /// Annual cadence.
    Year,
    /// A value this SDK version does not know yet.
    #[serde(untagged)]
    Other(String),
}

/// Recurring schedule attached to a recurring [`Price`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecurringInfo {
    /// Billing cadence interval.
    pub interval: BillingInterval,
    /// Number of intervals between billings.
    pub interval_count: u32,
}

/// Request payload for `POST /v1/prices`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceInput {
    /// Associated product ID.
    pub product: String,
    /// Currency code (`USD` or `KHR`).
    pub currency: Currency,
    /// Unit price in minor units.
    pub unit_amount: i64,
    /// Price type (`one_time` or `recurring`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<PriceType>,
    /// Recurring billing interval (required when `type` is `recurring`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interval: Option<BillingInterval>,
    /// Interval multiplier (defaults to `1`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interval_count: Option<u32>,
    /// Optional human-readable nickname.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    /// Custom string key-value metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

impl PriceInput {
    /// A one-time price; set `r#type` and `interval` for a recurring one.
    pub fn new(product: impl Into<String>, currency: Currency, unit_amount: i64) -> Self {
        Self {
            product: product.into(),
            currency,
            unit_amount,
            r#type: None,
            interval: None,
            interval_count: None,
            nickname: None,
            metadata: None,
        }
    }
}

/// Request payload for `PUT /v1/prices/{id}`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceUpdate {
    /// Toggle active status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Updated nickname.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    /// Updated metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

/// Filter parameters for `GET /v1/prices`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PriceListParams {
    /// Standard pagination and search parameters.
    pub list: ListParams,
    /// Filter by product ID.
    pub product: Option<String>,
    /// Filter by price type.
    pub r#type: Option<PriceType>,
    /// Filter by active status.
    pub active: Option<bool>,
}

/// CamBill Price resource.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Price {
    /// Unique price identifier (`price_...`).
    pub id: String,
    /// Object type (`"price"`).
    pub object: String,
    /// Environment mode.
    pub mode: Mode,
    /// Associated product ID.
    pub product: String,
    /// Currency code.
    pub currency: Currency,
    /// Unit price in minor units.
    pub unit_amount: i64,
    /// Price type.
    pub r#type: PriceType,
    /// Recurring schedule, if recurring.
    #[serde(default)]
    pub recurring: Option<RecurringInfo>,
    /// Optional nickname.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    /// Active status flag.
    pub active: bool,
    /// Custom metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    /// Creation timestamp.
    pub created_at: String,
}

/// Service handle for `/v1/prices`.
pub struct PricesService<'a> {
    transport: &'a Transport,
    idempotency_key: Option<&'a str>,
}

impl<'a> PricesService<'a> {
    pub(crate) fn new(transport: &'a Transport, idempotency_key: Option<&'a str>) -> Self {
        Self {
            transport,
            idempotency_key,
        }
    }

    /// Creates a price via `POST /v1/prices`.
    pub async fn create(&self, input: &PriceInput) -> Result<Price> {
        self.transport
            .request_json(
                Method::POST,
                "/v1/prices",
                &[],
                Some(input),
                self.idempotency_key,
            )
            .await
    }

    /// Retrieves a price by ID via `GET /v1/prices/{id}`.
    pub async fn retrieve(&self, id: &str) -> Result<Price> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/prices/{safe_id}");
        self.transport
            .request_json::<(), _>(Method::GET, &path, &[], None, self.idempotency_key)
            .await
    }

    /// Lists prices via `GET /v1/prices`.
    pub async fn list(&self, params: Option<&PriceListParams>) -> Result<Page<Price>> {
        let mut query = Vec::new();
        if let Some(p) = params {
            p.list.append_query(&mut query);
            if let Some(ref prod) = p.product {
                if !prod.is_empty() {
                    query.push(("product".to_owned(), prod.clone()));
                }
            }
            if let Some(ref t) = p.r#type {
                query.push(("type".to_owned(), t.as_str().to_owned()));
            }
            if let Some(active) = p.active {
                query.push(("active".to_owned(), active.to_string()));
            }
        }
        self.transport
            .request_json::<(), _>(
                Method::GET,
                "/v1/prices",
                &query,
                None,
                self.idempotency_key,
            )
            .await
    }

    /// Updates a price via `PUT /v1/prices/{id}`.
    pub async fn update(&self, id: &str, input: &PriceUpdate) -> Result<Price> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/prices/{safe_id}");
        self.transport
            .request_json(Method::PUT, &path, &[], Some(input), self.idempotency_key)
            .await
    }
}

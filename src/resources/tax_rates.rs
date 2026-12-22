//! Tax Rates API (`/v1/tax_rates`).

use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::transport::{Transport, validate_resource_id};
use crate::types::{ListParams, Mode, Page};

/// Request payload for `POST /v1/tax_rates`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxRateInput {
    /// Display name (e.g. `"VAT 10%"`).
    pub name: String,
    /// Tax percentage in basis points (e.g. `1000` = 10%).
    pub percent_bps: i64,
    /// Whether the tax is inclusive of the line item price.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inclusive: Option<bool>,
    /// Whether to apply this tax rate by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_default: Option<bool>,
}

/// Request payload for `PUT /v1/tax_rates/{id}`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxRateUpdate {
    /// Updated name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Updated basis points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percent_bps: Option<i64>,
    /// Updated inclusive flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inclusive: Option<bool>,
    /// Toggle active status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Toggle default flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_default: Option<bool>,
}

/// Filter parameters for `GET /v1/tax_rates`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaxRateListParams {
    /// Standard pagination and search parameters.
    pub list: ListParams,
    /// Filter by active status.
    pub active: Option<bool>,
}

/// CamBill TaxRate resource.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxRate {
    /// Unique tax rate identifier (`txr_...`).
    pub id: String,
    /// Object type (`"tax_rate"`).
    pub object: String,
    /// Environment mode.
    pub mode: Mode,
    /// Display name.
    pub name: String,
    /// Tax percentage in basis points.
    pub percent_bps: i64,
    /// Inclusive flag.
    pub inclusive: bool,
    /// Active status flag.
    pub active: bool,
    /// Default rate flag.
    pub is_default: bool,
    /// Creation timestamp.
    pub created_at: String,
}

/// Service handle for `/v1/tax_rates`.
pub struct TaxRatesService<'a> {
    transport: &'a Transport,
    idempotency_key: Option<&'a str>,
}

impl<'a> TaxRatesService<'a> {
    pub(crate) fn new(transport: &'a Transport, idempotency_key: Option<&'a str>) -> Self {
        Self {
            transport,
            idempotency_key,
        }
    }

    /// Creates a tax rate via `POST /v1/tax_rates`.
    pub async fn create(&self, input: &TaxRateInput) -> Result<TaxRate> {
        self.transport
            .request_json(
                Method::POST,
                "/v1/tax_rates",
                &[],
                Some(input),
                self.idempotency_key,
            )
            .await
    }

    /// Retrieves a tax rate by ID via `GET /v1/tax_rates/{id}`.
    pub async fn retrieve(&self, id: &str) -> Result<TaxRate> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/tax_rates/{safe_id}");
        self.transport
            .request_json::<(), _>(Method::GET, &path, &[], None, self.idempotency_key)
            .await
    }

    /// Lists tax rates via `GET /v1/tax_rates`.
    pub async fn list(&self, params: Option<&TaxRateListParams>) -> Result<Page<TaxRate>> {
        let mut query = Vec::new();
        if let Some(p) = params {
            p.list.append_query(&mut query);
            if let Some(active) = p.active {
                query.push(("active".to_owned(), active.to_string()));
            }
        }
        self.transport
            .request_json::<(), _>(
                Method::GET,
                "/v1/tax_rates",
                &query,
                None,
                self.idempotency_key,
            )
            .await
    }

    /// Updates a tax rate via `PUT /v1/tax_rates/{id}`.
    pub async fn update(&self, id: &str, input: &TaxRateUpdate) -> Result<TaxRate> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/tax_rates/{safe_id}");
        self.transport
            .request_json(Method::PUT, &path, &[], Some(input), self.idempotency_key)
            .await
    }

    /// Deletes a tax rate via `DELETE /v1/tax_rates/{id}`.
    pub async fn delete(&self, id: &str) -> Result<()> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/tax_rates/{safe_id}");
        self.transport
            .request_empty::<()>(Method::DELETE, &path, &[], None, self.idempotency_key)
            .await
    }
}

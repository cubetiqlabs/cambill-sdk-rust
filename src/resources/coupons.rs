//! Coupons API (`/v1/coupons`).

use reqwest::Method;
use serde::{Deserialize, Deserializer, Serialize};

use crate::error::Result;
use crate::resources::invoices::InvoiceStatus;
use crate::transport::{Transport, validate_resource_id};
use crate::types::{Currency, ListParams, Mode, Page};

/// Duration over which a coupon discount applies.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CouponDuration {
    /// Applies once to a single invoice.
    Once,
    /// Applies permanently to all invoices.
    Forever,
    /// Applies for `duration_months` billing cycles.
    Repeating,
    /// A value this SDK version does not know yet.
    #[serde(untagged)]
    Other(String),
}

/// Request payload for `POST /v1/coupons`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CouponInput {
    /// Coupon display name.
    pub name: String,
    /// Optional promotional code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Percentage discount in basis points (e.g. `1000` = 10%).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percent_bps: Option<i64>,
    /// Fixed amount discount in minor units.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount_off: Option<i64>,
    /// Currency for `amount_off`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<Currency>,
    /// Discount duration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<CouponDuration>,
    /// Number of months when `duration` is `repeating`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_months: Option<u32>,
    /// Maximum total redemptions allowed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_redemptions: Option<u32>,
    /// ISO-8601 expiration date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redeem_by: Option<String>,
    /// Minimum invoice subtotal required in minor units.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_subtotal: Option<i64>,
    /// Restrict coupon to specific product IDs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<String>>,
    /// Maximum redemptions per customer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_per_customer: Option<u32>,
    /// Restrict coupon to first-time customers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_time_only: Option<bool>,
    /// ISO-8601 start timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<String>,
}

/// Request payload for `PUT /v1/coupons/{id}`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CouponUpdate {
    /// Updated name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Toggle active status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Updated promo code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Updated minimum subtotal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_subtotal: Option<i64>,
    /// Updated product restrictions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<String>>,
    /// Updated per-customer redemption cap.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_per_customer: Option<u32>,
    /// Updated first-time-only flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_time_only: Option<bool>,
    /// Updated start timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<String>,
    /// Clears `starts_at` when `true`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clear_starts_at: Option<bool>,
    /// Updated total redemption cap.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_redemptions: Option<u32>,
    /// Updated expiration timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redeem_by: Option<String>,
    /// Clears `redeem_by` when `true`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clear_redeem_by: Option<bool>,
}

/// Filter parameters for `GET /v1/coupons`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CouponListParams {
    /// Standard pagination and search parameters.
    pub list: ListParams,
    /// Filter by active status.
    pub active: Option<bool>,
}

/// CamBill Coupon resource.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coupon {
    /// Unique coupon identifier (`cpn_...`).
    pub id: String,
    /// Object type (`"coupon"`).
    pub object: String,
    /// Environment mode.
    pub mode: Mode,
    /// Display name.
    pub name: String,
    /// Percentage discount in basis points.
    #[serde(default)]
    pub percent_bps: i64,
    /// Fixed amount discount in minor units.
    #[serde(default)]
    pub amount_off: i64,
    /// Currency for `amount_off`.
    #[serde(
        default,
        deserialize_with = "empty_as_none",
        skip_serializing_if = "Option::is_none"
    )]
    pub currency: Option<Currency>,
    /// Coupon duration.
    pub duration: CouponDuration,
    /// Duration months when repeating.
    #[serde(default)]
    pub duration_months: u32,
    /// Maximum redemptions allowed.
    #[serde(default)]
    pub max_redemptions: u32,
    /// Times redeemed so far.
    #[serde(default)]
    pub times_redeemed: u32,
    /// Active status flag.
    pub active: bool,
    /// Expiration timestamp, if set.
    #[serde(default)]
    pub redeem_by: Option<String>,
    /// Start timestamp, if set.
    #[serde(default)]
    pub starts_at: Option<String>,
    /// Promotional code, if set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Minimum subtotal requirement.
    #[serde(default)]
    pub min_subtotal: i64,
    /// Restricted product IDs.
    #[serde(default)]
    pub products: Vec<String>,
    /// Maximum redemptions per customer.
    #[serde(default)]
    pub max_per_customer: u32,
    /// First-time-only restriction flag.
    #[serde(default)]
    pub first_time_only: bool,
    /// Creation timestamp.
    pub created_at: String,
}

/// Invoice redemption record returned by `GET /v1/coupons/{id}/redemptions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CouponRedemption {
    /// Invoice ID.
    pub invoice: String,
    /// Invoice number.
    pub number: String,
    /// Invoice status.
    pub status: InvoiceStatus,
    /// Customer name, if set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_name: Option<String>,
    /// Invoice currency.
    pub currency: Currency,
    /// Discount applied in minor units.
    #[serde(default)]
    pub discount: i64,
    /// Final invoice total in minor units.
    #[serde(default)]
    pub total: i64,
    /// Redemption timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redeemed_at: Option<String>,
}

/// The API sends `""` for a percentage coupon, which has no currency.
fn empty_as_none<'de, D: Deserializer<'de>>(
    d: D,
) -> std::result::Result<Option<Currency>, D::Error> {
    let currency = Option::<Currency>::deserialize(d)?;
    Ok(currency.filter(|c| !matches!(c, Currency::Other(v) if v.is_empty())))
}

/// Service handle for `/v1/coupons`.
pub struct CouponsService<'a> {
    transport: &'a Transport,
    idempotency_key: Option<&'a str>,
}

impl<'a> CouponsService<'a> {
    pub(crate) fn new(transport: &'a Transport, idempotency_key: Option<&'a str>) -> Self {
        Self {
            transport,
            idempotency_key,
        }
    }

    /// Creates a coupon via `POST /v1/coupons`.
    pub async fn create(&self, input: &CouponInput) -> Result<Coupon> {
        self.transport
            .request_json(
                Method::POST,
                "/v1/coupons",
                &[],
                Some(input),
                self.idempotency_key,
            )
            .await
    }

    /// Retrieves a coupon by ID via `GET /v1/coupons/{id}`.
    pub async fn retrieve(&self, id: &str) -> Result<Coupon> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/coupons/{safe_id}");
        self.transport
            .request_json::<(), _>(Method::GET, &path, &[], None, self.idempotency_key)
            .await
    }

    /// Lists coupons via `GET /v1/coupons`.
    pub async fn list(&self, params: Option<&CouponListParams>) -> Result<Page<Coupon>> {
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
                "/v1/coupons",
                &query,
                None,
                self.idempotency_key,
            )
            .await
    }

    /// Updates a coupon via `PUT /v1/coupons/{id}`.
    pub async fn update(&self, id: &str, input: &CouponUpdate) -> Result<Coupon> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/coupons/{safe_id}");
        self.transport
            .request_json(Method::PUT, &path, &[], Some(input), self.idempotency_key)
            .await
    }

    /// Lists redemptions for a coupon via `GET /v1/coupons/{id}/redemptions`.
    pub async fn redemptions(
        &self,
        id: &str,
        params: Option<&ListParams>,
    ) -> Result<Page<CouponRedemption>> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/coupons/{safe_id}/redemptions");
        let mut query = Vec::new();
        if let Some(p) = params {
            p.append_query(&mut query);
        }
        self.transport
            .request_json::<(), _>(Method::GET, &path, &query, None, self.idempotency_key)
            .await
    }
}

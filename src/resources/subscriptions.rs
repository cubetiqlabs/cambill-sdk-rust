//! Subscriptions API (`/v1/subscriptions`).

use std::collections::BTreeMap;

use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::Result;
use crate::resources::coupons::CouponDuration;
use crate::resources::invoices::{InvoiceLine, InvoiceStatus, TaxBreakdownItem};
use crate::resources::prices::BillingInterval;
use crate::transport::{Transport, validate_resource_id};
use crate::types::{Currency, ListParams, Metadata, Mode, Page};

/// Lifecycle state of a [`Subscription`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SubscriptionStatus {
    /// Active subscription.
    Active,
    /// Temporarily paused subscription.
    Paused,
    /// Canceled subscription.
    Canceled,
    /// A value this SDK version does not know yet.
    #[serde(untagged)]
    Other(String),
}

impl SubscriptionStatus {
    pub(crate) fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Paused => "paused",
            Self::Canceled => "canceled",
            Self::Other(v) => v,
        }
    }
}

/// Price + quantity item bound to a [`Subscription`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionItem {
    /// Recurring price ID (`price_...`).
    pub price: String,
    /// Item quantity.
    pub quantity: u32,
}

/// The product behind a [`SubscriptionItemDetails`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionProduct {
    /// Product ID.
    pub id: String,
    /// Your own ID for the product: map it to your plan.
    #[serde(default)]
    pub external_id: String,
    /// Product name.
    #[serde(default)]
    pub name: String,
}

/// An item of a [`Subscription`]. Everything past `quantity` comes with `expand=items`, and in
/// webhooks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionItemDetails {
    /// Recurring price ID (`price_...`).
    pub price: String,
    /// Item quantity.
    pub quantity: u32,
    /// Price per unit, in minor units.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_amount: Option<i64>,
    /// Price currency.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<Currency>,
    /// Billing interval.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interval: Option<BillingInterval>,
    /// Intervals per period.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interval_count: Option<u32>,
    /// The price's nickname.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    /// The price's product.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product: Option<SubscriptionProduct>,
}

/// Who a [`Subscription`] is for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionCustomerDetails {
    /// Customer ID.
    pub id: String,
    /// Your own ID for them.
    #[serde(default)]
    pub external_id: String,
    /// Name.
    #[serde(default)]
    pub name: String,
    /// Email.
    #[serde(default)]
    pub email: String,
    /// Phone.
    #[serde(default)]
    pub phone: String,
}

/// Request payload for `POST /v1/subscriptions` and `PUT /v1/subscriptions/{id}`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionInput {
    /// Customer ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer: Option<String>,
    /// Customer external ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_external_id: Option<String>,
    /// Subscription items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<SubscriptionItem>>,
    /// Days until each generated invoice is due.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_until_due: Option<u32>,
    /// Automatically finalize generated invoices.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_issue: Option<bool>,
    /// Cancel at the end of the current billing period.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancel_at_period_end: Option<bool>,
    /// On create: when it starts (RFC 3339, default now). Up to a year ahead, or in the past
    /// if the first period is still running.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Optional coupon ID or code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coupon: Option<String>,
    /// Custom metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

/// Query options for `GET /v1/subscriptions/{id}`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SubscriptionRetrieveParams {
    /// Optional expand directive (`"customer"`, `"items"`, or `"customer,items"`).
    pub expand: Option<String>,
}

/// Filter parameters for `GET /v1/subscriptions`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SubscriptionListParams {
    /// Standard pagination and search parameters.
    pub list: ListParams,
    /// Filter by customer ID.
    pub customer: Option<String>,
    /// Filter by customer external ID.
    pub customer_external_id: Option<String>,
    /// Filter by product ID.
    pub product: Option<String>,
    /// Filter by product external ID.
    pub product_external_id: Option<String>,
    /// Filter by price ID.
    pub price: Option<String>,
    /// Filter by coupon ID.
    pub coupon: Option<String>,
    /// Filter by subscription status.
    pub status: Option<SubscriptionStatus>,
    /// Optional expand directive.
    pub expand: Option<String>,
}

/// Request payload for `POST /v1/subscriptions/{id}/cancel`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionCancelParams {
    /// When `true`, cancels at the end of the current period instead of immediately.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_period_end: Option<bool>,
}

/// Request payload for upgrade preview and execution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionUpgradeInput {
    /// Target subscription items after upgrade.
    pub items: Vec<SubscriptionItem>,
    /// Optional ISO-8601 proration timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proration_date: Option<String>,
}

/// Compact invoice summary embedded in a [`Subscription`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionInvoiceSummary {
    /// Invoice ID.
    pub id: String,
    /// Invoice number.
    pub number: String,
    /// Invoice status.
    pub status: InvoiceStatus,
    /// Total in minor units.
    pub total: i64,
}

/// Pending unapplied subscription upgrade awaiting invoice payment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionPendingUpdate {
    /// Pending target items.
    pub items: Vec<SubscriptionItem>,
    /// Expiration timestamp for the pending upgrade.
    pub expires_at: String,
    /// Upgrade invoice summary.
    pub invoice: SubscriptionInvoiceSummary,
}

/// Coupon applied to a [`Subscription`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionCouponRef {
    /// Coupon ID.
    pub id: String,
    /// Coupon name.
    pub name: String,
    /// Promo code, if set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Coupon duration.
    pub duration: CouponDuration,
    /// Duration months when repeating.
    #[serde(default)]
    pub duration_months: u32,
}

/// CamBill Subscription resource.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Subscription {
    /// Unique subscription identifier (`sub_...`).
    pub id: String,
    /// Object type (`"subscription"`).
    pub object: String,
    /// Environment mode.
    pub mode: Mode,
    /// Customer ID string or expanded customer object.
    pub customer: String,
    /// Who it is for. With `expand=customer`, and in webhooks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_details: Option<SubscriptionCustomerDetails>,
    /// Applied coupon reference.
    #[serde(default)]
    pub coupon: Option<SubscriptionCouponRef>,
    /// Current status.
    pub status: SubscriptionStatus,
    /// Active subscription items.
    #[serde(default)]
    pub items: Vec<SubscriptionItemDetails>,
    /// Items currently billed in the active period.
    #[serde(default)]
    pub billed_items: Vec<SubscriptionItem>,
    /// Pending upgrade awaiting payment, if any.
    #[serde(default)]
    pub pending_update: Option<SubscriptionPendingUpdate>,
    /// Subscription currency.
    pub currency: Currency,
    /// Billing interval.
    pub interval: BillingInterval,
    /// Billing interval count.
    pub interval_count: u32,
    /// Current period start timestamp.
    #[serde(default)]
    pub current_period_start: Option<String>,
    /// Current period end timestamp.
    #[serde(default)]
    pub current_period_end: Option<String>,
    /// Next scheduled invoice timestamp.
    #[serde(default)]
    pub next_invoice_at: Option<String>,
    /// Days until due for generated invoices.
    #[serde(default)]
    pub days_until_due: u32,
    /// Auto-issue flag.
    #[serde(default)]
    pub auto_issue: bool,
    /// Whether cancellation is scheduled at period end.
    #[serde(default)]
    pub cancel_at_period_end: bool,
    /// Most recent invoice summary.
    #[serde(default)]
    pub latest_invoice: Option<SubscriptionInvoiceSummary>,
    /// Whether the subscription is past due.
    #[serde(default)]
    pub past_due: bool,
    /// Last billing error message, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    /// Custom metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    /// On a change event: the old value of each field that changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_attributes: Option<BTreeMap<String, Value>>,
    /// Creation timestamp.
    pub created_at: String,
    /// Cancellation timestamp, if canceled.
    #[serde(default)]
    pub canceled_at: Option<String>,
}

/// Prorated upgrade preview returned by `POST /v1/subscriptions/{id}/upgrade/preview`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionUpgradePreview {
    /// Currency code.
    pub currency: Currency,
    /// Proration timestamp used for the calculation.
    #[serde(default)]
    pub proration_date: String,
    /// Preview invoice lines.
    #[serde(default)]
    pub lines: Vec<InvoiceLine>,
    /// Per-rate tax breakdown.
    #[serde(default)]
    pub tax_breakdown: Vec<TaxBreakdownItem>,
    /// Target items after upgrade.
    #[serde(default)]
    pub items: Vec<SubscriptionItem>,
    /// Subtotal in minor units.
    #[serde(default)]
    pub subtotal: i64,
    /// Discount total in minor units.
    #[serde(default)]
    pub discount_total: i64,
    /// Tax total in minor units.
    #[serde(default)]
    pub tax_total: i64,
    /// Net amount due now in minor units.
    #[serde(default)]
    pub total: i64,
    /// Period start timestamp.
    #[serde(default)]
    pub period_start: String,
    /// Period end timestamp.
    #[serde(default)]
    pub period_end: String,
}

/// Service handle for `/v1/subscriptions`.
pub struct SubscriptionsService<'a> {
    transport: &'a Transport,
    idempotency_key: Option<&'a str>,
}

impl<'a> SubscriptionsService<'a> {
    pub(crate) fn new(transport: &'a Transport, idempotency_key: Option<&'a str>) -> Self {
        Self {
            transport,
            idempotency_key,
        }
    }

    /// Creates a subscription via `POST /v1/subscriptions`.
    pub async fn create(&self, input: &SubscriptionInput) -> Result<Subscription> {
        self.transport
            .request_json(
                Method::POST,
                "/v1/subscriptions",
                &[],
                Some(input),
                self.idempotency_key,
            )
            .await
    }

    /// Retrieves a subscription by ID via `GET /v1/subscriptions/{id}`.
    pub async fn retrieve(
        &self,
        id: &str,
        params: Option<&SubscriptionRetrieveParams>,
    ) -> Result<Subscription> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/subscriptions/{safe_id}");
        let mut query = Vec::new();
        if let Some(p) = params {
            if let Some(ref expand) = p.expand {
                if !expand.is_empty() {
                    query.push(("expand".to_owned(), expand.clone()));
                }
            }
        }
        self.transport
            .request_json::<(), _>(Method::GET, &path, &query, None, self.idempotency_key)
            .await
    }

    /// Lists subscriptions via `GET /v1/subscriptions`.
    pub async fn list(
        &self,
        params: Option<&SubscriptionListParams>,
    ) -> Result<Page<Subscription>> {
        let mut query = Vec::new();
        if let Some(p) = params {
            p.list.append_query(&mut query);
            for (k, v) in [
                ("customer", p.customer.as_deref()),
                ("customer_external_id", p.customer_external_id.as_deref()),
                ("product", p.product.as_deref()),
                ("product_external_id", p.product_external_id.as_deref()),
                ("price", p.price.as_deref()),
                ("coupon", p.coupon.as_deref()),
                ("expand", p.expand.as_deref()),
            ] {
                if let Some(val) = v {
                    if !val.is_empty() {
                        query.push((k.to_owned(), val.to_owned()));
                    }
                }
            }
            if let Some(ref status) = p.status {
                query.push(("status".to_owned(), status.as_str().to_owned()));
            }
        }
        self.transport
            .request_json::<(), _>(
                Method::GET,
                "/v1/subscriptions",
                &query,
                None,
                self.idempotency_key,
            )
            .await
    }

    /// Updates a subscription via `PUT /v1/subscriptions/{id}`.
    pub async fn update(&self, id: &str, input: &SubscriptionInput) -> Result<Subscription> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/subscriptions/{safe_id}");
        self.transport
            .request_json(Method::PUT, &path, &[], Some(input), self.idempotency_key)
            .await
    }

    /// Pauses an active subscription via `POST /v1/subscriptions/{id}/pause`.
    pub async fn pause(&self, id: &str) -> Result<Subscription> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/subscriptions/{safe_id}/pause");
        self.transport
            .request_json::<(), _>(Method::POST, &path, &[], None, self.idempotency_key)
            .await
    }

    /// Resumes a paused subscription via `POST /v1/subscriptions/{id}/resume`.
    pub async fn resume(&self, id: &str) -> Result<Subscription> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/subscriptions/{safe_id}/resume");
        self.transport
            .request_json::<(), _>(Method::POST, &path, &[], None, self.idempotency_key)
            .await
    }

    /// Test mode only: bills the next period now via `POST /v1/subscriptions/{id}/advance`.
    pub async fn advance(&self, id: &str) -> Result<Subscription> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/subscriptions/{safe_id}/advance");
        self.transport
            .request_json::<(), _>(Method::POST, &path, &[], None, self.idempotency_key)
            .await
    }

    /// Cancels a subscription via `POST /v1/subscriptions/{id}/cancel`.
    pub async fn cancel(
        &self,
        id: &str,
        params: Option<&SubscriptionCancelParams>,
    ) -> Result<Subscription> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/subscriptions/{safe_id}/cancel");
        self.transport
            .request_json(Method::POST, &path, &[], params, self.idempotency_key)
            .await
    }

    /// Previews prorated upgrade charges via `POST /v1/subscriptions/{id}/upgrade/preview`.
    pub async fn preview_upgrade(
        &self,
        id: &str,
        input: &SubscriptionUpgradeInput,
    ) -> Result<SubscriptionUpgradePreview> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/subscriptions/{safe_id}/upgrade/preview");
        self.transport
            .request_json(Method::POST, &path, &[], Some(input), self.idempotency_key)
            .await
    }

    /// Executes a subscription upgrade via `POST /v1/subscriptions/{id}/upgrade`.
    pub async fn upgrade(
        &self,
        id: &str,
        input: &SubscriptionUpgradeInput,
    ) -> Result<Subscription> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/subscriptions/{safe_id}/upgrade");
        self.transport
            .request_json(Method::POST, &path, &[], Some(input), self.idempotency_key)
            .await
    }
}

//! Invoices API (`/v1/invoices`).

use std::collections::BTreeMap;

use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::Result;
use crate::resources::prices::RecurringInfo;
use crate::transport::{Transport, validate_resource_id};
use crate::types::{Currency, ListParams, Metadata, Mode, Page};

/// Lifecycle status of an [`Invoice`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InvoiceStatus {
    /// Editable draft invoice.
    Draft,
    /// Finalized invoice awaiting payment.
    Open,
    /// Paid invoice.
    Paid,
    /// Voided invoice.
    Void,
    /// A value this SDK version does not know yet.
    #[serde(untagged)]
    Other(String),
}

/// Line item definition when creating or updating an [`Invoice`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoiceLineInput {
    /// Line item description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Line item quantity.
    pub quantity: u32,
    /// Unit amount in minor units (optional when referencing `price`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_amount: Option<i64>,
    /// Existing price ID to bill.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<String>,
    /// Optional tax rate IDs applied to this line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_rates: Option<Vec<String>>,
}

/// Request payload for `POST /v1/invoices` and `PUT /v1/invoices/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoiceInput {
    /// Optional merchant external ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Customer ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer: Option<String>,
    /// Customer external ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_external_id: Option<String>,
    /// Inline customer name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_name: Option<String>,
    /// Inline customer email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_email: Option<String>,
    /// Inline customer phone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_phone: Option<String>,
    /// Inline customer tax ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_tax_id: Option<String>,
    /// Invoice currency.
    pub currency: Currency,
    /// Line items.
    pub lines: Vec<InvoiceLineInput>,
    /// Optional coupon ID or code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coupon: Option<String>,
    /// One-off discount before tax. Drafts only, and not together with `coupon`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discount: Option<InvoiceDiscount>,
    /// Optional customer-facing memo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memo: Option<String>,
    /// Days until due after finalization.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_in_days: Option<u32>,
    /// A built-in schedule (`due_on_receipt`, `net_15`, `net_30`, `net_60`, `deposit_50`,
    /// `split_25_25_50`) or a saved template (`ptt_...`). Send this or `terms`, not both.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_terms: Option<String>,
    /// Your own installments; `bps` must add up to exactly 10000.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms: Option<Vec<InvoiceTerm>>,
    /// Custom metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

impl InvoiceInput {
    /// An invoice with only its required fields; set the rest with struct update syntax.
    pub fn new(currency: Currency, lines: Vec<InvoiceLineInput>) -> Self {
        Self {
            external_id: None,
            customer: None,
            customer_external_id: None,
            customer_name: None,
            customer_email: None,
            customer_phone: None,
            customer_tax_id: None,
            currency,
            lines,
            coupon: None,
            discount: None,
            memo: None,
            due_in_days: None,
            payment_terms: None,
            terms: None,
            metadata: None,
        }
    }
}

/// A one-off discount before tax: `percent_bps` or `amount_off`, not both.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoiceDiscount {
    /// Printed on the invoice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// 1000 = 10%.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percent_bps: Option<i64>,
    /// Minor units.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount_off: Option<i64>,
}

/// One installment of a payment schedule.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoiceTerm {
    /// Label, like "Deposit".
    pub label: String,
    /// Share of the total in hundredths of a percent (2500 = 25%).
    pub bps: i64,
    /// Days after issue; never earlier than the installment before.
    #[serde(default)]
    pub due_in_days: u32,
}

/// An [`InvoiceTerm`] as the API returns it, with its amount.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoiceInstallment {
    /// Label, like "Deposit".
    pub label: String,
    /// Share of the total in hundredths of a percent.
    pub bps: i64,
    /// Days after issue.
    #[serde(default)]
    pub due_in_days: u32,
    /// Minor units.
    pub amount: i64,
    /// When it is due; `None` until the invoice is issued.
    #[serde(default)]
    pub due_at: Option<String>,
    /// Whether it is paid.
    pub paid: bool,
}

/// Query options for `GET /v1/invoices/{id}`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InvoiceRetrieveParams {
    /// Optional expand directive (e.g. `"customer"`).
    pub expand: Option<String>,
}

/// Tax applied to an individual invoice line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineTax {
    /// Tax rate ID.
    pub id: String,
    /// Tax rate display name.
    pub name: String,
    /// Tax percentage in basis points.
    pub percent_bps: i64,
    /// Inclusive flag.
    pub inclusive: bool,
    /// Tax amount in minor units.
    pub amount: i64,
}

/// Aggregated tax breakdown entry on an [`Invoice`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxBreakdownItem {
    /// Tax rate ID.
    pub id: String,
    /// Tax rate display name.
    pub name: String,
    /// Tax percentage in basis points.
    pub percent_bps: i64,
    /// Inclusive flag.
    pub inclusive: bool,
    /// Taxable base in minor units.
    pub taxable: i64,
    /// Total tax amount in minor units.
    pub amount: i64,
}

/// Computed line item on an [`Invoice`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoiceLine {
    /// Line item description.
    pub description: String,
    /// Quantity.
    pub quantity: u32,
    /// Unit price in minor units.
    pub unit_amount: i64,
    /// Line total in minor units.
    pub amount: i64,
    /// Price ID, if linked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_id: Option<String>,
    /// Whether this line represents a proration adjustment.
    #[serde(default)]
    pub proration: bool,
    /// Recurring schedule, if applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recurring: Option<RecurringInfo>,
    /// Line discount in minor units.
    #[serde(default)]
    pub discount: i64,
    /// Taxes applied to this line.
    #[serde(default)]
    pub taxes: Vec<LineTax>,
}

/// Compact coupon reference attached to an [`Invoice`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoiceCouponRef {
    /// Coupon ID.
    pub id: String,
    /// Coupon name.
    pub name: String,
    /// Promo code, if set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

/// CamBill Invoice resource.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Invoice {
    /// Unique invoice identifier (`inv_...`).
    pub id: String,
    /// Object type (`"invoice"`).
    pub object: String,
    /// Associated subscription ID, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// Upgraded invoice reference, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upgrade_of: Option<String>,
    /// Billing period start timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period_start: Option<String>,
    /// Billing period end timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period_end: Option<String>,
    /// Environment mode.
    pub mode: Mode,
    /// Sequential invoice number.
    #[serde(default)]
    pub number: String,
    /// Current invoice status.
    pub status: InvoiceStatus,
    /// Currency code.
    pub currency: Currency,
    /// Pre-discount subtotal in minor units.
    #[serde(default)]
    pub subtotal: i64,
    /// Total discount in minor units.
    #[serde(default)]
    pub discount_total: i64,
    /// Total tax in minor units.
    #[serde(default)]
    pub tax_total: i64,
    /// Net total payable in minor units.
    #[serde(default)]
    pub total: i64,
    /// Paid so far, in minor units. Below `total` while installments remain.
    #[serde(default)]
    pub amount_paid: i64,
    /// `total` minus `amount_paid`.
    #[serde(default)]
    pub amount_due: i64,
    /// The payment schedule; empty for one payment in full.
    #[serde(default)]
    pub terms: Vec<InvoiceInstallment>,
    /// Per-rate tax breakdown.
    #[serde(default)]
    pub tax_breakdown: Vec<TaxBreakdownItem>,
    /// Applied coupon reference.
    #[serde(default)]
    pub coupon: Option<InvoiceCouponRef>,
    /// The one-off discount, if any.
    #[serde(default)]
    pub discount: Option<InvoiceDiscount>,
    /// Merchant tax ID on the invoice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    /// Computed invoice lines.
    #[serde(default)]
    pub lines: Vec<InvoiceLine>,
    /// Customer-facing memo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memo: Option<String>,
    /// Custom metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    /// Customer ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<String>,
    /// Raw customer field (ID string or expanded [`crate::resources::Customer`] object).
    #[serde(default)]
    pub customer: Option<Value>,
    /// Customer name snapshot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_name: Option<String>,
    /// Customer email snapshot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_email: Option<String>,
    /// Customer phone snapshot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_phone: Option<String>,
    /// Customer tax ID snapshot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_tax_id: Option<String>,
    /// External reference ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Public hosted invoice URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hosted_invoice_url: Option<String>,
    /// A draft's read-only preview page (24 hours; gone once issued).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview_url: Option<String>,
    /// Short address for `hosted_invoice_url`, when short links are on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_url: Option<String>,
    /// Short address for `preview_url`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_preview_url: Option<String>,
    /// Linked PaymentIntent ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_intent_id: Option<String>,
    /// Whether the invoice is suspended.
    #[serde(default)]
    pub suspended: bool,
    /// Report counter.
    #[serde(default)]
    pub reports: u32,
    /// Creation timestamp.
    pub created_at: String,
    /// Due timestamp.
    #[serde(default)]
    pub due_at: Option<String>,
    /// Finalization timestamp.
    #[serde(default)]
    pub finalized_at: Option<String>,
    /// Payment timestamp.
    #[serde(default)]
    pub paid_at: Option<String>,
}

/// Audit/timeline event returned by `GET /v1/invoices/{id}/events`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActivityEvent {
    /// Event identifier.
    pub id: String,
    /// Source subsystem (`"invoice"` or `"payment"`).
    pub source: String,
    /// Activity type name.
    pub r#type: String,
    /// Actor type, if present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor_type: Option<String>,
    /// Structured event details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<BTreeMap<String, Value>>,
    /// Creation timestamp.
    pub created_at: String,
}

/// Service handle for `/v1/invoices`.
pub struct InvoicesService<'a> {
    transport: &'a Transport,
    idempotency_key: Option<&'a str>,
}

impl<'a> InvoicesService<'a> {
    pub(crate) fn new(transport: &'a Transport, idempotency_key: Option<&'a str>) -> Self {
        Self {
            transport,
            idempotency_key,
        }
    }

    /// Creates a draft invoice via `POST /v1/invoices`.
    pub async fn create(&self, input: &InvoiceInput) -> Result<Invoice> {
        self.transport
            .request_json(
                Method::POST,
                "/v1/invoices",
                &[],
                Some(input),
                self.idempotency_key,
            )
            .await
    }

    /// Retrieves an invoice by ID via `GET /v1/invoices/{id}`.
    pub async fn retrieve(
        &self,
        id: &str,
        params: Option<&InvoiceRetrieveParams>,
    ) -> Result<Invoice> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/invoices/{safe_id}");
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

    /// Updates a draft invoice via `PUT /v1/invoices/{id}`.
    pub async fn update(&self, id: &str, input: &InvoiceInput) -> Result<Invoice> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/invoices/{safe_id}");
        self.transport
            .request_json(Method::PUT, &path, &[], Some(input), self.idempotency_key)
            .await
    }

    /// Deletes a draft invoice via `DELETE /v1/invoices/{id}`.
    pub async fn delete(&self, id: &str) -> Result<()> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/invoices/{safe_id}");
        self.transport
            .request_empty::<()>(Method::DELETE, &path, &[], None, self.idempotency_key)
            .await
    }

    /// Finalizes a draft invoice via `POST /v1/invoices/{id}/finalize`.
    pub async fn finalize(&self, id: &str) -> Result<Invoice> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/invoices/{safe_id}/finalize");
        self.transport
            .request_json::<(), _>(Method::POST, &path, &[], None, self.idempotency_key)
            .await
    }

    /// Puts a coupon (id or code) on an issued invoice that has no payment or discount yet
    /// via `POST /v1/invoices/{id}/apply-coupon`.
    pub async fn apply_coupon(&self, id: &str, coupon: &str) -> Result<Invoice> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/invoices/{safe_id}/apply-coupon");
        self.transport
            .request_json(
                Method::POST,
                &path,
                &[],
                Some(&serde_json::json!({ "coupon": coupon })),
                self.idempotency_key,
            )
            .await
    }

    /// Voids an open invoice via `POST /v1/invoices/{id}/void`.
    pub async fn void(&self, id: &str) -> Result<Invoice> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/invoices/{safe_id}/void");
        self.transport
            .request_json::<(), _>(Method::POST, &path, &[], None, self.idempotency_key)
            .await
    }

    /// Duplicates an invoice into a new draft via `POST /v1/invoices/{id}/duplicate`.
    pub async fn duplicate(&self, id: &str) -> Result<Invoice> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/invoices/{safe_id}/duplicate");
        self.transport
            .request_json::<(), _>(Method::POST, &path, &[], None, self.idempotency_key)
            .await
    }

    /// Lists activity events for an invoice via `GET /v1/invoices/{id}/events`.
    pub async fn events(
        &self,
        id: &str,
        params: Option<&ListParams>,
    ) -> Result<Page<ActivityEvent>> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/invoices/{safe_id}/events");
        let mut query = Vec::new();
        if let Some(p) = params {
            p.append_query(&mut query);
        }
        self.transport
            .request_json::<(), _>(Method::GET, &path, &query, None, self.idempotency_key)
            .await
    }
}

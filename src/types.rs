//! Shared domain enums, pagination envelopes, metadata, and webhook event types.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::resources::invoices::{Invoice, InvoiceStatus};
use crate::resources::subscriptions::Subscription;

/// ISO-4217 currency codes supported by CamBill.
///
/// All monetary amounts are integers in the currency's minor unit (USD cents, KHR riel).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Currency {
    /// United States Dollar (minor unit: cents).
    Usd,
    /// Cambodian Riel (minor unit: riel).
    Khr,
    /// A value this SDK version does not know yet.
    #[serde(untagged)]
    Other(String),
}

/// Environment mode of a CamBill resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Test / sandbox mode (`khpay_test_`).
    Test,
    /// Production live mode (`khpay_live_`).
    Live,
}

/// Key-value string metadata attached to CamBill resources.
pub type Metadata = BTreeMap<String, String>;

/// Standard pagination and search query parameters.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListParams {
    /// 1-based page index.
    pub page: Option<u32>,
    /// Page size limit.
    pub limit: Option<u32>,
    /// Free-text search query.
    pub q: Option<String>,
}

impl ListParams {
    pub(crate) fn append_query(&self, params: &mut Vec<(String, String)>) {
        if let Some(page) = self.page {
            if page > 0 {
                params.push(("page".to_owned(), page.to_string()));
            }
        }
        if let Some(limit) = self.limit {
            if limit > 0 {
                params.push(("limit".to_owned(), limit.to_string()));
            }
        }
        if let Some(ref q) = self.q {
            if !q.is_empty() {
                params.push(("q".to_owned(), q.clone()));
            }
        }
    }
}

/// Generic paginated response envelope returned by CamBill list endpoints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Page<T> {
    /// Items on the current page.
    pub data: Vec<T>,
    /// Total matching items across all pages.
    pub total: u64,
    /// Current 1-based page number.
    pub page: u32,
    /// Maximum items per page.
    pub limit: u32,
}

/// CamBill webhook event types.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EventType {
    /// `payment_intent.succeeded`
    #[serde(rename = "payment_intent.succeeded")]
    PaymentIntentSucceeded,
    /// `payment_intent.expired`
    #[serde(rename = "payment_intent.expired")]
    PaymentIntentExpired,
    /// `invoice.finalized`
    #[serde(rename = "invoice.finalized")]
    InvoiceFinalized,
    /// `invoice.paid`
    #[serde(rename = "invoice.paid")]
    InvoicePaid,
    /// `invoice.updated`
    #[serde(rename = "invoice.updated")]
    InvoiceUpdated,
    /// `invoice.installment_paid`
    #[serde(rename = "invoice.installment_paid")]
    InvoiceInstallmentPaid,
    /// `invoice.voided`
    #[serde(rename = "invoice.voided")]
    InvoiceVoided,
    /// `invoice.overpaid`
    #[serde(rename = "invoice.overpaid")]
    InvoiceOverpaid,
    /// `invoice.payment_mismatch`
    #[serde(rename = "invoice.payment_mismatch")]
    InvoicePaymentMismatch,
    /// `customer.created`
    #[serde(rename = "customer.created")]
    CustomerCreated,
    /// `customer.updated`
    #[serde(rename = "customer.updated")]
    CustomerUpdated,
    /// `customer.deleted`
    #[serde(rename = "customer.deleted")]
    CustomerDeleted,
    /// `subscription.created`
    #[serde(rename = "subscription.created")]
    SubscriptionCreated,
    /// `subscription.updated`
    #[serde(rename = "subscription.updated")]
    SubscriptionUpdated,
    /// `subscription.paused`
    #[serde(rename = "subscription.paused")]
    SubscriptionPaused,
    /// `subscription.resumed`
    #[serde(rename = "subscription.resumed")]
    SubscriptionResumed,
    /// `subscription.canceled`
    #[serde(rename = "subscription.canceled")]
    SubscriptionCanceled,
    /// `subscription.renewed`
    #[serde(rename = "subscription.renewed")]
    SubscriptionRenewed,
    /// `subscription.invoice_created`
    #[serde(rename = "subscription.invoice_created")]
    SubscriptionInvoiceCreated,
    /// `subscription.past_due`
    #[serde(rename = "subscription.past_due")]
    SubscriptionPastDue,
    /// `subscription.upgraded`
    #[serde(rename = "subscription.upgraded")]
    SubscriptionUpgraded,
    /// `subscription.upgrade_unapplied`
    #[serde(rename = "subscription.upgrade_unapplied")]
    SubscriptionUpgradeUnapplied,
    /// `ping`
    #[serde(rename = "ping")]
    Ping,
    /// Forward-compatible fallback for future webhook event types.
    #[serde(untagged)]
    Other(String),
}

/// Top-level CamBill webhook event envelope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// Unique event identifier.
    pub id: String,
    /// Event type name.
    pub r#type: EventType,
    /// ISO-8601 creation timestamp.
    pub created_at: String,
    /// Raw JSON event payload (decode with [`crate::decode_event_data`]).
    pub data: Value,
}

/// Details about an invoice overpayment in `invoice.overpaid` events.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverpaymentDetails {
    /// PaymentIntent ID that caused the overpayment.
    pub payment_intent_id: String,
    /// Overpaid amount in minor units.
    pub amount: i64,
    /// Currency of the overpayment.
    pub currency: Currency,
}

/// Data payload for `invoice.overpaid` webhook events.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InvoiceOverpaidData {
    /// The underlying invoice fields.
    #[serde(flatten)]
    pub invoice: Invoice,
    /// Overpayment details.
    pub overpayment: OverpaymentDetails,
}

/// The payment an `invoice.payment_mismatch` event reports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MismatchDetails {
    /// PaymentIntent the invoice could not take.
    pub payment_intent_id: String,
    /// Its amount in minor units.
    pub amount: i64,
    /// Its currency.
    pub currency: Currency,
}

/// Data payload for `invoice.payment_mismatch` webhook events: a payment the
/// invoice could not take. Refund it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InvoicePaymentMismatchData {
    /// The underlying invoice fields.
    #[serde(flatten)]
    pub invoice: Invoice,
    /// The payment to refund.
    pub mismatch: MismatchDetails,
}

/// The installment an `invoice.installment_paid` event reports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallmentDetails {
    /// PaymentIntent that paid it.
    pub payment_intent_id: String,
    /// Which installment, from 1.
    pub installment: u32,
    /// How many there are.
    pub of: u32,
    /// Amount of this installment, in minor units.
    pub amount: i64,
    /// Paid on the invoice so far, in minor units.
    pub amount_paid: i64,
}

/// Data payload for `invoice.installment_paid` webhook events.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InvoiceInstallmentPaidData {
    /// The invoice.
    #[serde(flatten)]
    pub invoice: Invoice,
    /// The installment that was paid.
    pub installment: InstallmentDetails,
}

/// The invoice named in a `subscription.invoice_created` event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionInvoiceDetails {
    /// Invoice ID.
    pub id: String,
    /// Invoice status.
    pub status: InvoiceStatus,
    /// Total in minor units.
    pub total: i64,
    /// Currency.
    pub currency: Currency,
    /// Sum of the lines before discount and tax.
    pub subtotal: i64,
    /// Total discount.
    pub discount_total: i64,
    /// Total tax.
    pub tax_total: i64,
}

/// Data payload for `subscription.invoice_created` webhook events.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubscriptionInvoiceCreatedData {
    /// The subscription, with `customer_details` and each item's product.
    #[serde(flatten)]
    pub subscription: Subscription,
    /// The new invoice's ID.
    pub invoice: String,
    /// Start of the billed period.
    pub period_start: String,
    /// End of the billed period.
    pub period_end: String,
    /// The new invoice's amounts.
    pub invoice_details: SubscriptionInvoiceDetails,
}

/// The overdue invoice in a `subscription.past_due` event. The payer's link is never in a
/// webhook: read `hosted_invoice_url` with `invoices().retrieve(..)`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PastDueInvoice {
    /// Invoice ID.
    pub id: String,
    /// Invoice number.
    pub number: String,
    /// Total in minor units.
    pub total: i64,
    /// Currency.
    pub currency: Currency,
    /// When it was due.
    #[serde(default)]
    pub due_at: Option<String>,
}

/// Data payload for `subscription.past_due` webhook events.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubscriptionPastDueData {
    /// The subscription.
    #[serde(flatten)]
    pub subscription: Subscription,
    /// The overdue invoice.
    pub past_due_invoice: PastDueInvoice,
}

/// The paid upgrade invoice in a `subscription.upgraded` or `subscription.upgrade_unapplied` event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpgradeInvoice {
    /// Invoice ID.
    pub id: String,
    /// Invoice number.
    pub number: String,
    /// Total in minor units.
    pub total: i64,
    /// Currency.
    pub currency: Currency,
}

/// Data payload for `subscription.upgraded`, and for `subscription.upgrade_unapplied`
/// (paid too late to apply: refund it).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubscriptionUpgradeData {
    /// The subscription.
    #[serde(flatten)]
    pub subscription: Subscription,
    /// The upgrade invoice.
    pub upgrade_invoice: UpgradeInvoice,
}

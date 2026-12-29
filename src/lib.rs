#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! Async Rust server SDK for **CamBill** payments, billing, subscriptions, KHQR, and webhooks.
//!
//! Guide: <https://docs.cambill.cubis.tech/docs/sdk-rust>. Amounts are integers in the
//! currency's minor unit (USD cents, KHR riel).

pub mod client;
pub mod config;
pub mod error;
pub mod khqr;
pub mod opendata;
pub mod resources;
pub mod types;
pub mod webhook;

mod transport;

pub use client::Client;
pub use config::{
    ClientBuilder, ClientConfig, DEFAULT_BASE_URL, DEFAULT_KHQR_TIMEOUT,
    DEFAULT_MAX_RESPONSE_BYTES, DEFAULT_MAX_RETRIES, DEFAULT_MAX_WEBHOOK_BODY_BYTES,
    DEFAULT_TIMEOUT, DEFAULT_USER_AGENT, DEFAULT_WEBHOOK_TOLERANCE, ENV_API_KEY, ENV_BASE_URL,
    ENV_WEBHOOK_SECRET, RETRY_CAP, SDK_NAME, SDK_VERSION, WEBHOOK_SIGNATURE_HEADER,
};
pub use error::{ApiError, Error, ProblemBody, Result};
pub use khqr::{KhqrFormat, KhqrOptions, khqr_image_url, render_khqr};
pub use opendata::{OpenData, OpenDataOptions, get_open_data, list_open_data_days};
pub use types::{
    Currency, Event, EventType, InstallmentDetails, InvoiceInstallmentPaidData,
    InvoiceOverpaidData, InvoicePaymentMismatchData, ListParams, Metadata, MismatchDetails, Mode,
    OverpaymentDetails, Page, PastDueInvoice, SubscriptionInvoiceCreatedData,
    SubscriptionInvoiceDetails, SubscriptionPastDueData, SubscriptionUpgradeData, UpgradeInvoice,
};
pub use webhook::{
    VerifyWebhookInput, construct_event, decode_event_data, sign_webhook, verify_webhook,
};

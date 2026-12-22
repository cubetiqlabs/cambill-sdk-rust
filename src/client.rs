//! Main [`Client`] entry point and resource service accessors.

use std::fmt;
use std::sync::Arc;

use crate::config::{ClientBuilder, ClientConfig};
use crate::error::Result;
use crate::resources::{
    CouponsService, CustomersService, InvoicesService, PaymentIntentsService, PricesService,
    ProductsService, SubscriptionsService, TaxRatesService,
};
use crate::transport::Transport;

/// Async, thread-safe CamBill API client.
///
/// `Client` wraps a shared `Arc` around its connection-pooled HTTP/2 transport, making
/// [`Clone`] cheap and safe to share across Tokio tasks and web handlers (Axum, Actix, etc.).
#[derive(Clone)]
pub struct Client {
    transport: Arc<Transport>,
    idempotency_key: Option<String>,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("has_idempotency_key", &self.idempotency_key.is_some())
            .finish()
    }
}

impl Client {
    /// Creates a new [`Client`] with default configuration for the given API key
    /// (`khpay_test_...` or `khpay_live_...`).
    pub fn new(api_key: impl Into<String>) -> Result<Self> {
        Self::with_config(ClientConfig::new(api_key))
    }

    /// Creates a [`ClientBuilder`] for customizing base URL, timeout, retries, or headers.
    pub fn builder(api_key: impl Into<String>) -> ClientBuilder {
        ClientBuilder::new(api_key)
    }

    /// Creates a new [`Client`] from an explicit [`ClientConfig`].
    pub fn with_config(config: ClientConfig) -> Result<Self> {
        let transport = Transport::new(config)?;
        Ok(Self {
            transport: Arc::new(transport),
            idempotency_key: None,
        })
    }

    /// Creates a new [`Client`] reading `CAMBILL_API_KEY` and optional `CAMBILL_BASE_URL`
    /// from process environment variables.
    pub fn from_env() -> Result<Self> {
        Self::with_config(ClientConfig::from_env()?)
    }

    /// Returns a lightweight scoped [`Client`] handle that attaches an explicit
    /// `Idempotency-Key` header to its requests while sharing the same HTTP pool.
    ///
    /// Use one handle per operation: CamBill answers 422 when a key is reused with another body.
    ///
    /// ```no_run
    /// # async fn demo(client: cambill::Client) -> cambill::Result<()> {
    /// use cambill::Currency;
    /// use cambill::resources::PaymentIntentInput;
    ///
    /// let pi = client
    ///     .with_idempotency_key("order-1001-attempt-1")
    ///     .payment_intents()
    ///     .create(&PaymentIntentInput::new(1250, Currency::Usd))
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn with_idempotency_key(&self, key: impl Into<String>) -> Self {
        Self {
            transport: Arc::clone(&self.transport),
            idempotency_key: Some(key.into()),
        }
    }

    /// Access the Payment Intents API (`/v1/payment-intents`).
    pub fn payment_intents(&self) -> PaymentIntentsService<'_> {
        PaymentIntentsService::new(&self.transport, self.idempotency_key.as_deref())
    }

    /// Access the Customers API (`/v1/customers`).
    pub fn customers(&self) -> CustomersService<'_> {
        CustomersService::new(&self.transport, self.idempotency_key.as_deref())
    }

    /// Access the Products API (`/v1/products`).
    pub fn products(&self) -> ProductsService<'_> {
        ProductsService::new(&self.transport, self.idempotency_key.as_deref())
    }

    /// Access the Prices API (`/v1/prices`).
    pub fn prices(&self) -> PricesService<'_> {
        PricesService::new(&self.transport, self.idempotency_key.as_deref())
    }

    /// Access the Coupons API (`/v1/coupons`).
    pub fn coupons(&self) -> CouponsService<'_> {
        CouponsService::new(&self.transport, self.idempotency_key.as_deref())
    }

    /// Access the Tax Rates API (`/v1/tax_rates`).
    pub fn tax_rates(&self) -> TaxRatesService<'_> {
        TaxRatesService::new(&self.transport, self.idempotency_key.as_deref())
    }

    /// Access the Invoices API (`/v1/invoices`).
    pub fn invoices(&self) -> InvoicesService<'_> {
        InvoicesService::new(&self.transport, self.idempotency_key.as_deref())
    }

    /// Access the Subscriptions API (`/v1/subscriptions`).
    pub fn subscriptions(&self) -> SubscriptionsService<'_> {
        SubscriptionsService::new(&self.transport, self.idempotency_key.as_deref())
    }
}

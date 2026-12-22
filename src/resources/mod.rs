//! Typed CamBill API resource services and request/response models.

pub mod coupons;
pub mod customers;
pub mod invoices;
pub mod payment_intents;
pub mod prices;
pub mod products;
pub mod subscriptions;
pub mod tax_rates;

pub use coupons::{
    Coupon, CouponDuration, CouponInput, CouponListParams, CouponRedemption, CouponUpdate,
    CouponsService,
};
pub use customers::{
    Customer, CustomerInput, CustomerListParams, CustomersService, DeletedCustomer, PortalToken,
};
pub use invoices::{
    ActivityEvent, Invoice, InvoiceCouponRef, InvoiceDiscount, InvoiceInput, InvoiceInstallment,
    InvoiceLine, InvoiceLineInput, InvoiceRetrieveParams, InvoiceStatus, InvoiceTerm,
    InvoicesService, LineTax, TaxBreakdownItem,
};
pub use payment_intents::{
    PaymentIntent, PaymentIntentInput, PaymentIntentStatus, PaymentIntentStatusValue,
    PaymentIntentsService,
};
pub use prices::{
    BillingInterval, Price, PriceInput, PriceListParams, PriceType, PriceUpdate, PricesService,
    RecurringInfo,
};
pub use products::{Product, ProductInput, ProductListParams, ProductsService};
pub use subscriptions::{
    Subscription, SubscriptionCancelParams, SubscriptionCouponRef, SubscriptionCustomerDetails,
    SubscriptionInput, SubscriptionInvoiceSummary, SubscriptionItem, SubscriptionItemDetails,
    SubscriptionListParams, SubscriptionPendingUpdate, SubscriptionProduct,
    SubscriptionRetrieveParams, SubscriptionStatus, SubscriptionUpgradeInput,
    SubscriptionUpgradePreview, SubscriptionsService,
};
pub use tax_rates::{TaxRate, TaxRateInput, TaxRateListParams, TaxRateUpdate, TaxRatesService};

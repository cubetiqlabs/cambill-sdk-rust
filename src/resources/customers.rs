//! Customers API (`/v1/customers`).

use std::fmt;

use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::transport::{Transport, validate_resource_id};
use crate::types::{ListParams, Metadata, Mode, Page};

/// Request payload for creating or updating a [`Customer`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomerInput {
    /// Merchant external customer ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Customer full name or organization name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Customer email address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Customer phone number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Customer tax identifier (VAT/TIN).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    /// Custom string key-value metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

/// CamBill Customer resource.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Customer {
    /// Unique customer identifier (`cus_...`).
    pub id: String,
    /// Object type (`"customer"`).
    pub object: String,
    /// Environment mode.
    pub mode: Mode,
    /// Merchant external customer ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Customer name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Customer email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Customer phone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Customer tax identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    /// Custom metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    /// Creation timestamp.
    pub created_at: String,
    /// Last update timestamp.
    pub updated_at: String,
}

/// A customer's portal access. `token` and `link` are returned once, when it is created.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortalToken {
    /// Always `"portal_token"`.
    pub object: String,
    /// Customer ID.
    pub customer: String,
    /// Whether the link works.
    pub active: bool,
    /// First characters of the token, to tell links apart.
    pub prefix: String,
    /// The token. Shown once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// The customer's permanent portal link. Shown once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// Short address for `link`, when short links are on; it expires after 7 days.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_link: Option<String>,
    /// When it was created.
    #[serde(default)]
    pub created_at: Option<String>,
    /// When it was last used.
    #[serde(default)]
    pub last_used_at: Option<String>,
    /// When it was revoked.
    #[serde(default)]
    pub revoked_at: Option<String>,
}

// The token and both links are credentials: keep them out of logs.
impl fmt::Debug for PortalToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PortalToken")
            .field("customer", &self.customer)
            .field("active", &self.active)
            .field("prefix", &self.prefix)
            .finish_non_exhaustive()
    }
}

/// Deleted customer payload for `customer.deleted` webhook events.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeletedCustomer {
    /// Deleted customer ID.
    pub id: String,
    /// Optional object type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,
    /// Always `true`.
    pub deleted: bool,
}

/// Filter parameters for `GET /v1/customers`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CustomerListParams {
    /// Standard pagination and search parameters.
    pub list: ListParams,
    /// Exact filter by merchant external ID.
    pub external_id: Option<String>,
    /// Exact filter by customer email.
    pub email: Option<String>,
}

/// Service handle for `/v1/customers`.
pub struct CustomersService<'a> {
    transport: &'a Transport,
    idempotency_key: Option<&'a str>,
}

impl<'a> CustomersService<'a> {
    pub(crate) fn new(transport: &'a Transport, idempotency_key: Option<&'a str>) -> Self {
        Self {
            transport,
            idempotency_key,
        }
    }

    /// Creates a customer via `POST /v1/customers`.
    pub async fn create(&self, input: &CustomerInput) -> Result<Customer> {
        self.transport
            .request_json(
                Method::POST,
                "/v1/customers",
                &[],
                Some(input),
                self.idempotency_key,
            )
            .await
    }

    /// Retrieves a customer by ID via `GET /v1/customers/{id}`.
    pub async fn retrieve(&self, id: &str) -> Result<Customer> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/customers/{safe_id}");
        self.transport
            .request_json::<(), _>(Method::GET, &path, &[], None, self.idempotency_key)
            .await
    }

    /// Lists customers via `GET /v1/customers`.
    pub async fn list(&self, params: Option<&CustomerListParams>) -> Result<Page<Customer>> {
        let mut query = Vec::new();
        if let Some(p) = params {
            p.list.append_query(&mut query);
            if let Some(ref ext) = p.external_id {
                if !ext.is_empty() {
                    query.push(("external_id".to_owned(), ext.clone()));
                }
            }
            if let Some(ref email) = p.email {
                if !email.is_empty() {
                    query.push(("email".to_owned(), email.clone()));
                }
            }
        }
        self.transport
            .request_json::<(), _>(
                Method::GET,
                "/v1/customers",
                &query,
                None,
                self.idempotency_key,
            )
            .await
    }

    /// Updates a customer via `PUT /v1/customers/{id}`.
    pub async fn update(&self, id: &str, input: &CustomerInput) -> Result<Customer> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/customers/{safe_id}");
        self.transport
            .request_json(Method::PUT, &path, &[], Some(input), self.idempotency_key)
            .await
    }

    /// Deletes a customer via `DELETE /v1/customers/{id}`.
    pub async fn delete(&self, id: &str) -> Result<()> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/customers/{safe_id}");
        self.transport
            .request_empty::<()>(Method::DELETE, &path, &[], None, self.idempotency_key)
            .await
    }

    /// Creates or replaces the customer's portal link via `POST /v1/customers/{id}/portal-token`.
    /// The link is returned once. Needs the `portal` feature.
    pub async fn create_portal_token(&self, id: &str) -> Result<PortalToken> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/customers/{safe_id}/portal-token");
        self.transport
            .request_json::<(), _>(Method::POST, &path, &[], None, self.idempotency_key)
            .await
    }

    /// Ends the customer's portal access via `DELETE /v1/customers/{id}/portal-token`.
    pub async fn revoke_portal_token(&self, id: &str) -> Result<()> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/customers/{safe_id}/portal-token");
        self.transport
            .request_empty::<()>(Method::DELETE, &path, &[], None, self.idempotency_key)
            .await
    }
}

//! Products API (`/v1/products`).

use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::resources::prices::Price;
use crate::transport::{Transport, validate_resource_id};
use crate::types::{ListParams, Metadata, Mode, Page};

/// Request payload for creating or updating a [`Product`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductInput {
    /// Product display name.
    pub name: String,
    /// Optional product description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional external catalog ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Whether the product is active.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Custom string key-value metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

/// Filter parameters for `GET /v1/products`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProductListParams {
    /// Standard pagination and search parameters.
    pub list: ListParams,
    /// Optional filter by active status.
    pub active: Option<bool>,
}

/// CamBill Product resource.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Product {
    /// Unique product identifier (`prod_...`).
    pub id: String,
    /// Object type (`"product"`).
    pub object: String,
    /// Environment mode.
    pub mode: Mode,
    /// Embedded prices, if returned.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prices: Vec<Price>,
    /// Product name.
    pub name: String,
    /// Product description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// External catalog ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Active status flag.
    pub active: bool,
    /// Custom metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    /// Creation timestamp.
    pub created_at: String,
    /// Last update timestamp.
    pub updated_at: String,
}

/// Service handle for `/v1/products`.
pub struct ProductsService<'a> {
    transport: &'a Transport,
    idempotency_key: Option<&'a str>,
}

impl<'a> ProductsService<'a> {
    pub(crate) fn new(transport: &'a Transport, idempotency_key: Option<&'a str>) -> Self {
        Self {
            transport,
            idempotency_key,
        }
    }

    /// Creates a product via `POST /v1/products`.
    pub async fn create(&self, input: &ProductInput) -> Result<Product> {
        self.transport
            .request_json(
                Method::POST,
                "/v1/products",
                &[],
                Some(input),
                self.idempotency_key,
            )
            .await
    }

    /// Retrieves a product by ID via `GET /v1/products/{id}`.
    pub async fn retrieve(&self, id: &str) -> Result<Product> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/products/{safe_id}");
        self.transport
            .request_json::<(), _>(Method::GET, &path, &[], None, self.idempotency_key)
            .await
    }

    /// Lists products via `GET /v1/products`.
    pub async fn list(&self, params: Option<&ProductListParams>) -> Result<Page<Product>> {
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
                "/v1/products",
                &query,
                None,
                self.idempotency_key,
            )
            .await
    }

    /// Updates a product via `PUT /v1/products/{id}`.
    pub async fn update(&self, id: &str, input: &ProductInput) -> Result<Product> {
        let safe_id = validate_resource_id(id)?;
        let path = format!("/v1/products/{safe_id}");
        self.transport
            .request_json(Method::PUT, &path, &[], Some(input), self.idempotency_key)
            .await
    }
}

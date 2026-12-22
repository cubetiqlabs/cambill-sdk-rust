use std::sync::{Arc, Mutex};
use std::time::Duration;

use cambill::resources::{
    CustomerListParams, InvoiceStatus, PaymentIntentInput, PaymentIntentStatusValue,
    SubscriptionItem, SubscriptionUpgradeInput,
};
use cambill::{Client, Currency, Error, ListParams};
use serde_json::json;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

#[tokio::test]
async fn validates_api_key_and_rejects_unsafe_ids() {
    assert!(matches!(
        Client::new("bad_key_123"),
        Err(Error::InvalidConfig(_))
    ));
    assert!(matches!(
        Client::builder("khpay_live_secret")
            .base_url("https://user:pass@cambill.cubis.tech")
            .build(),
        Err(Error::InvalidConfig(_))
    ));

    let client = Client::new("khpay_test_abc123").expect("valid client");
    for bad in ["", ".", "..", "cus/123", "cus\\123", "cus%2f1", "cus 1"] {
        let err = client
            .customers()
            .retrieve(bad)
            .await
            .expect_err("unsafe id must be rejected");
        assert!(
            matches!(err, Error::InvalidId(_)),
            "expected InvalidId for {bad:?}, got {err:?}"
        );
    }
}

struct RetryResponder {
    seen_keys: Arc<Mutex<Vec<String>>>,
}

impl Respond for RetryResponder {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let key = request
            .headers
            .get("idempotency-key")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_owned();

        let attempt = {
            let mut guard = self.seen_keys.lock().unwrap();
            guard.push(key);
            guard.len()
        };

        if attempt < 2 {
            return ResponseTemplate::new(429)
                .insert_header("Retry-After", "0.01")
                .insert_header("x-trace-id", "tr_retry_1")
                .set_body_json(json!({
                    "title": "Too Many Requests",
                    "detail": "Slow down"
                }));
        }

        ResponseTemplate::new(200).set_body_json(json!({
            "id": "pi_123",
            "object": "payment_intent",
            "mode": "test",
            "amount": 500,
            "currency": "USD",
            "status": "requires_payment_method",
            "created_at": "2026-12-22T10:00:00Z",
            "settled_at": null
        }))
    }
}

#[tokio::test]
async fn reuses_auto_idempotency_key_across_retries() {
    let server = MockServer::start().await;
    let seen_keys = Arc::new(Mutex::new(Vec::new()));

    Mock::given(method("POST"))
        .and(path("/v1/payment-intents"))
        .and(header("x-api-key", "khpay_test_retry"))
        .respond_with(RetryResponder {
            seen_keys: Arc::clone(&seen_keys),
        })
        .mount(&server)
        .await;

    let client = Client::builder("khpay_test_retry")
        .base_url(server.uri())
        .max_retries(2)
        .build()
        .expect("build client");

    let pi = client
        .payment_intents()
        .create(&PaymentIntentInput::new(500, Currency::Usd))
        .await
        .expect("create payment intent");

    assert_eq!(pi.id, "pi_123");
    assert_eq!(pi.status, PaymentIntentStatusValue::RequiresPaymentMethod);

    let keys = seen_keys.lock().unwrap().clone();
    assert_eq!(keys.len(), 2);
    assert!(!keys[0].is_empty());
    assert_eq!(keys[0], keys[1]);
}

#[tokio::test]
async fn rejects_http_redirects() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/payment-intents/pi_1"))
        .respond_with(
            ResponseTemplate::new(302).insert_header("Location", "https://evil.example.com/steal"),
        )
        .mount(&server)
        .await;

    let client = Client::builder("khpay_test_redir")
        .base_url(server.uri())
        .max_retries(0)
        .build()
        .expect("build client");

    let err = client
        .payment_intents()
        .retrieve("pi_1")
        .await
        .expect_err("redirect must be rejected");
    assert!(matches!(err, Error::RedirectRejected(302)));
}

#[tokio::test]
async fn resources_crud_and_subscription_preview() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/customers"))
        .and(query_param("email", "a@example.com"))
        .and(query_param("limit", "10"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": "cus_1",
                "object": "customer",
                "mode": "test",
                "name": "Alice",
                "created_at": "2026-12-22T10:00:00Z",
                "updated_at": "2026-12-22T10:00:00Z"
            }],
            "total": 1,
            "page": 1,
            "limit": 10
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path("/v1/invoices/inv_1/finalize"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "inv_1",
            "object": "invoice",
            "mode": "test",
            "number": "INV-0001",
            "status": "open",
            "currency": "USD",
            "total": 1500,
            "created_at": "2026-12-22T10:00:00Z"
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path("/v1/subscriptions/sub_1/upgrade/preview"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "currency": "USD",
            "total": 2500
        })))
        .mount(&server)
        .await;

    Mock::given(method("DELETE"))
        .and(path("/v1/tax_rates/txr_1"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;

    let client = Client::builder("khpay_test_all")
        .base_url(server.uri())
        .timeout(Duration::from_secs(5))
        .build()
        .expect("build client");

    let page = client
        .customers()
        .list(Some(&CustomerListParams {
            list: ListParams {
                limit: Some(10),
                ..Default::default()
            },
            email: Some("a@example.com".to_owned()),
            ..Default::default()
        }))
        .await
        .expect("list customers");
    assert_eq!(page.data.len(), 1);
    assert_eq!(page.data[0].id, "cus_1");

    let inv = client
        .invoices()
        .finalize("inv_1")
        .await
        .expect("finalize invoice");
    assert_eq!(inv.status, InvoiceStatus::Open);

    let preview = client
        .subscriptions()
        .preview_upgrade(
            "sub_1",
            &SubscriptionUpgradeInput {
                items: vec![SubscriptionItem {
                    price: "price_pro".to_owned(),
                    quantity: 1,
                }],
                proration_date: None,
            },
        )
        .await
        .expect("preview upgrade");
    assert_eq!(preview.total, 2500);

    client
        .tax_rates()
        .delete("txr_1")
        .await
        .expect("delete tax rate");
}

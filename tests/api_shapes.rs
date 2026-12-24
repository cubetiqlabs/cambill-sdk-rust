//! Answers shaped the way the backend sends them.

use cambill::resources::*;
use cambill::{
    Client, Currency, Error, Event, EventType, InvoiceInstallmentPaidData, Mode, OpenDataOptions,
    SubscriptionInvoiceCreatedData, SubscriptionPastDueData, SubscriptionUpgradeData,
    decode_event_data, get_open_data, list_open_data_days,
};
use serde_json::{Value, json};
use std::time::Duration;
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(server: &MockServer) -> Client {
    Client::builder("khpay_test_shapes")
        .base_url(server.uri())
        .max_retries(0)
        .build()
        .expect("client")
}

fn invoice() -> Value {
    json!({
        "id": "inv_1", "object": "invoice", "mode": "test", "number": "INV-000001", "status": "open",
        "currency": "USD", "subtotal": 10000, "discount_total": 1000, "tax_total": 0, "total": 9000,
        "amount_paid": 4500, "amount_due": 4500,
        "terms": [
            {"label": "Deposit", "bps": 5000, "due_in_days": 0, "amount": 4500, "due_at": "2026-12-22T00:00:00Z", "paid": true},
            {"label": "Balance", "bps": 5000, "due_in_days": 30, "amount": 4500, "due_at": null, "paid": false}
        ],
        "discount": {"name": "Loyalty", "percent_bps": 1000, "amount_off": 0}, "coupon": null,
        "short_url": "https://s.example/i", "created_at": "2026-12-22T00:00:00Z"
    })
}

fn subscription() -> Value {
    json!({
        "id": "sub_1", "object": "subscription", "mode": "test", "customer": "cus_1", "status": "active",
        "customer_details": {"id": "cus_1", "external_id": "user_42", "name": "Sok Dara", "email": "", "phone": ""},
        "items": [{"price": "price_1", "quantity": 1, "unit_amount": 900, "currency": "USD", "interval": "month",
                   "interval_count": 1, "nickname": "", "product": {"id": "prod_1", "external_id": "plan_pro", "name": "Pro"}}],
        "billed_items": [{"price": "price_1", "quantity": 1}], "currency": "USD", "interval": "month",
        "interval_count": 1, "created_at": "2026-12-22T00:00:00Z"
    })
}

fn with(mut base: Value, extra: Value) -> Value {
    base.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    base
}

fn event(kind: &str, data: Value) -> Event {
    serde_json::from_value(
        json!({"id": "evt_1", "type": kind, "created_at": "2026-12-22T00:00:00Z", "data": data}),
    )
    .expect("event")
}

#[test]
fn percentage_coupon_has_no_currency() {
    let mut raw = json!({"id": "cpn_1", "object": "coupon", "mode": "test", "name": "10% off", "percent_bps": 1000,
        "currency": "", "duration": "once", "active": true, "products": [], "created_at": "2026-12-22T00:00:00Z"});
    let coupon: Coupon = serde_json::from_value(raw.clone()).expect("percentage coupon");
    assert_eq!(coupon.currency, None);
    raw["currency"] = json!("KHR");
    let coupon: Coupon = serde_json::from_value(raw).expect("amount coupon");
    assert_eq!(coupon.currency, Some(Currency::Khr));
}

#[test]
fn redemption_carries_its_discount() {
    let redemption: CouponRedemption = serde_json::from_value(json!({
        "invoice": "inv_1", "number": "INV-000001", "status": "paid", "customer_name": "Sok Dara",
        "currency": "USD", "discount": 500, "total": 4500, "redeemed_at": null
    }))
    .expect("redemption");
    assert_eq!(redemption.discount, 500);
}

#[test]
fn unknown_values_do_not_break_decoding() {
    let parsed: Invoice = serde_json::from_value(with(
        invoice(),
        json!({"status": "disputed", "currency": "THB"}),
    ))
    .expect("invoice");
    assert_eq!(parsed.status, InvoiceStatus::Other("disputed".into()));
    assert_eq!(parsed.currency, Currency::Other("THB".into()));
    assert_eq!(
        serde_json::to_value(&parsed.currency).unwrap(),
        json!("THB")
    );
    assert_eq!(serde_json::to_value(Currency::Usd).unwrap(), json!("USD"));
}

#[test]
fn webhook_data_is_typed() {
    let e = event(
        "invoice.installment_paid",
        with(
            invoice(),
            json!({"installment": {"payment_intent_id": "pi_1", "installment": 1, "of": 2, "amount": 4500, "amount_paid": 4500}}),
        ),
    );
    assert_eq!(e.r#type, EventType::InvoiceInstallmentPaid);
    let data: InvoiceInstallmentPaidData = decode_event_data(&e).unwrap();
    assert_eq!((data.installment.of, data.invoice.terms.len()), (2, 2));
    assert_eq!(
        event("invoice.updated", invoice()).r#type,
        EventType::InvoiceUpdated
    );

    let e = event(
        "subscription.invoice_created",
        with(
            subscription(),
            json!({"subscription": "sub_1", "invoice": "inv_1", "period_start": "a", "period_end": "b",
            "invoice_details": {"id": "inv_1", "status": "open", "total": 900, "currency": "USD", "subtotal": 900, "discount_total": 0, "tax_total": 0}}),
        ),
    );
    let data: SubscriptionInvoiceCreatedData = decode_event_data(&e).unwrap();
    assert_eq!(
        (data.subscription.id.as_str(), data.invoice_details.total),
        ("sub_1", 900)
    );
    let product = data.subscription.items[0].product.as_ref().unwrap();
    assert_eq!(product.external_id, "plan_pro");
    assert_eq!(
        data.subscription.customer_details.unwrap().external_id,
        "user_42"
    );

    let inv = json!({"id": "inv_1", "number": "INV-000001", "total": 900, "currency": "USD", "due_at": null});
    let e = event(
        "subscription.past_due",
        with(subscription(), json!({"past_due_invoice": inv})),
    );
    let data: SubscriptionPastDueData = decode_event_data(&e).unwrap();
    assert_eq!(data.past_due_invoice.total, 900);

    let e = event(
        "subscription.upgraded",
        with(subscription(), json!({"upgrade_invoice": inv})),
    );
    let data: SubscriptionUpgradeData = decode_event_data(&e).unwrap();
    assert_eq!(data.upgrade_invoice.number, "INV-000001");
}

#[tokio::test]
async fn huge_retry_after_is_capped() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "1e300"))
        .mount(&server)
        .await;
    let err = client(&server)
        .payment_intents()
        .retrieve("pi_1")
        .await
        .unwrap_err();
    assert_eq!(err.status(), Some(429));
    assert_eq!(err.retry_after(), Some(Duration::from_secs(30)));
}

#[tokio::test]
async fn api_errors_carry_the_problem() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(403).set_body_json(
            json!({"title": "Feature Not Enabled", "status": 403, "detail": "Ask CamBill.", "trace_id": "abc"}),
        ))
        .mount(&server)
        .await;
    let err = client(&server)
        .customers()
        .retrieve("cus_1")
        .await
        .unwrap_err();
    let Error::Api(api) = &err else {
        panic!("expected an API error, got {err:?}")
    };
    assert_eq!(api.title.as_deref(), Some("Feature Not Enabled"));
    assert_eq!(api.trace_id.as_deref(), Some("abc"));
    assert!(!err.retryable());
    assert_eq!(
        err.to_string(),
        "cambill API error: Ask CamBill. (status=403, trace_id=abc)"
    );
}

#[tokio::test]
async fn newer_routes() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/invoices/inv_1/apply-coupon"))
        .and(body_json(json!({"coupon": "SAVE10"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(invoice()))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/subscriptions/sub_1/advance"))
        .respond_with(ResponseTemplate::new(200).set_body_json(subscription()))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/customers/cus_1/portal-token"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "object": "portal_token", "customer": "cus_1", "active": true, "prefix": "cpt_a", "token": "cpt_secret",
            "link": "https://x/portal/cpt_secret", "created_at": null, "last_used_at": null, "revoked_at": null
        })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/v1/customers/cus_1/portal-token"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/payment-intents"))
        .and(body_json(json!({"amount": 100, "currency": "USD", "qr_method": "aba_link"})))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "id": "pi_1", "object": "payment_intent", "mode": "test", "amount": 100, "currency": "USD",
            "status": "requires_payment_method", "qr_error": "not enabled", "created_at": "x", "settled_at": null
        })))
        .mount(&server)
        .await;

    let c = client(&server);
    let inv = c.invoices().apply_coupon("inv_1", "SAVE10").await.unwrap();
    assert_eq!(
        (inv.amount_due, inv.discount.unwrap().percent_bps),
        (4500, Some(1000))
    );
    assert_eq!(
        c.subscriptions().advance("sub_1").await.unwrap().customer,
        "cus_1"
    );
    let portal = c.customers().create_portal_token("cus_1").await.unwrap();
    assert!(portal.link.is_some());
    assert!(!format!("{portal:?}").contains("cpt_secret"));
    c.customers().revoke_portal_token("cus_1").await.unwrap();
    let pi = c
        .payment_intents()
        .create(&PaymentIntentInput {
            qr_method: Some("aba_link".into()),
            ..PaymentIntentInput::new(100, Currency::Usd)
        })
        .await
        .unwrap();
    assert_eq!(pi.qr_error.as_deref(), Some("not enabled"));
}

#[tokio::test]
async fn reissue_a_payment() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/payment-intents"))
        .and(body_json(json!({"amount": 100, "currency": "USD", "external_id": "order_1", "reissue": true})))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "id": "pi_1", "object": "payment_intent", "mode": "test", "amount": 100, "currency": "USD",
            "status": "requires_payment_method", "reused": true, "warning": "already used", "created_at": "x", "settled_at": null
        })))
        .mount(&server)
        .await;
    let pi = client(&server)
        .payment_intents()
        .create(&PaymentIntentInput {
            external_id: Some("order_1".into()),
            reissue: Some(true),
            ..PaymentIntentInput::new(100, Currency::Usd)
        })
        .await
        .unwrap();
    assert_eq!(pi.reused, Some(true));
    assert_eq!(pi.warning.as_deref(), Some("already used"));
}

#[tokio::test]
async fn open_data() {
    let server = MockServer::start().await;
    Mock::given(path("/v1/opendata"))
        .and(query_param("day", "2026-01-01"))
        .and(query_param("mode", "test"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "mode": "test", "day": "2026-01-01", "agents": {"connections": 7, "tools": [{"tool": "whoami", "calls": 9}]}
        })))
        .mount(&server)
        .await;
    Mock::given(path("/v1/opendata/days"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"data": ["2026-01-02", "2026-01-01"]})),
        )
        .mount(&server)
        .await;
    let opts = OpenDataOptions {
        base_url: Some(server.uri()),
        day: Some("2026-01-01".into()),
        mode: Some(Mode::Test),
        ..Default::default()
    };
    let data = get_open_data(Some(&opts)).await.unwrap();
    assert_eq!(data.agents.unwrap().tools[0].calls, 9);
    assert_eq!(list_open_data_days(Some(&opts)).await.unwrap().len(), 2);
    let bad = OpenDataOptions {
        day: Some("yesterday".into()),
        ..Default::default()
    };
    assert!(matches!(
        get_open_data(Some(&bad)).await,
        Err(Error::InvalidInput(_))
    ));
}

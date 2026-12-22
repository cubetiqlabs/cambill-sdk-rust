use std::time::{Duration, UNIX_EPOCH};

use cambill::resources::PaymentIntent;
use cambill::{
    Error, EventType, VerifyWebhookInput, construct_event, decode_event_data, sign_webhook,
    verify_webhook,
};

#[test]
fn webhook_sign_verify_rotation_and_replay_protection() {
    let secret = "whsec_cambill_secret";
    let now = UNIX_EPOCH + Duration::from_secs(1_790_001_000);
    let payload = br#"{"id":"evt_1","type":"payment_intent.succeeded","created_at":"2026-12-22T02:00:00Z","data":{"id":"pi_1","object":"payment_intent","mode":"live","amount":1000,"currency":"USD","status":"succeeded","created_at":"2026-12-22T01:55:00Z","settled_at":"2026-12-22T02:00:00Z"}}"#;

    let sig = sign_webhook(payload, secret, Some(now));
    let v1_part = sig.split_once(',').expect("comma in signature").1;
    let rotated_header = format!(
        "t=1790001000,v1=0000000000000000000000000000000000000000000000000000000000000000,{v1_part}"
    );

    let event = construct_event(&VerifyWebhookInput {
        payload,
        signature: &rotated_header,
        secret,
        tolerance: None,
        now: Some(now + Duration::from_secs(10)),
    })
    .expect("rotated webhook should verify");

    assert_eq!(event.r#type, EventType::PaymentIntentSucceeded);

    let pi: PaymentIntent = decode_event_data(&event).expect("decode PaymentIntent");
    assert_eq!(pi.id, "pi_1");
    assert_eq!(pi.amount, 1000);

    // Expired beyond 300s default tolerance must fail.
    let err = verify_webhook(&VerifyWebhookInput {
        payload,
        signature: &sig,
        secret,
        tolerance: None,
        now: Some(now + Duration::from_secs(301)),
    })
    .expect_err("expired webhook must fail");
    assert!(matches!(err, Error::InvalidSignature(_)));

    // Tampered payload must fail.
    let mut tampered = payload.to_vec();
    tampered.push(b' ');
    let err = verify_webhook(&VerifyWebhookInput {
        payload: &tampered,
        signature: &sig,
        secret,
        tolerance: None,
        now: Some(now),
    })
    .expect_err("tampered webhook must fail");
    assert!(matches!(err, Error::InvalidSignature(_)));
}

use cambill::resources::{Invoice, PaymentIntent};
use cambill::{
    ENV_WEBHOOK_SECRET, EventType, VerifyWebhookInput, construct_event, decode_event_data,
    sign_webhook,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let secret =
        std::env::var(ENV_WEBHOOK_SECRET).unwrap_or_else(|_| "whsec_demo_secret".to_owned());
    let payload = br#"{"id":"evt_demo","type":"payment_intent.succeeded","created_at":"2026-12-22T02:00:00Z","data":{"id":"pi_demo","object":"payment_intent","mode":"test","amount":1250,"currency":"USD","status":"succeeded","created_at":"2026-12-22T01:55:00Z","settled_at":"2026-12-22T02:00:00Z"}}"#;

    // In production, read `signature` from the `X-Cambill-Signature` HTTP header.
    let signature = sign_webhook(payload, &secret, None);

    let event = construct_event(&VerifyWebhookInput {
        payload,
        signature: &signature,
        secret: &secret,
        tolerance: None,
        now: None,
    })?;

    match event.r#type {
        EventType::PaymentIntentSucceeded => {
            let pi: PaymentIntent = decode_event_data(&event)?;
            println!(
                "Payment succeeded: {} ({} {:?})",
                pi.id, pi.amount, pi.currency
            );
        }
        EventType::InvoicePaid => {
            let inv: Invoice = decode_event_data(&event)?;
            println!("Invoice paid: {} ({})", inv.id, inv.number);
        }
        other => println!("Received event {:?} ({})", other, event.id),
    }

    Ok(())
}

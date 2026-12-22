use cambill::resources::PaymentIntentInput;
use cambill::{Client, Currency, KhqrFormat, KhqrOptions, khqr_image_url};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Reads CAMBILL_API_KEY (khpay_test_... or khpay_live_...) and optional CAMBILL_BASE_URL.
    let client = Client::from_env()?;

    let mut input = PaymentIntentInput::new(1250, Currency::Usd); // $12.50 in USD cents
    input.external_id = Some("order_1001".to_owned());
    input.description = Some("Pro subscription checkout".to_owned());
    input.expires_in = Some(30);

    let pi = client.payment_intents().create(&input).await?;
    println!(
        "PaymentIntent {} ({:?})\nPayment Link: {}",
        pi.id,
        pi.status,
        pi.payment_link.as_deref().unwrap_or("<none>")
    );

    if let Some(ref qr) = pi.qr_string {
        let png_url = khqr_image_url(
            qr,
            Some(&KhqrOptions {
                format: KhqrFormat::Png,
                ..Default::default()
            }),
        )?;
        println!("KHQR PNG URL: {png_url}");
    }

    Ok(())
}

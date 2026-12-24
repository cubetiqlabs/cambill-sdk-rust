//! Every Rust sample in the docs (quickstart, payments, open data, SDK page), so they
//! compile. Change them together. `cargo run --example docs` runs the quickstart against
//! `CAMBILL_API_KEY`, which must be a test key.

use cambill::resources::*;
use cambill::*;

#[tokio::main]
async fn main() -> cambill::Result<()> {
    // -- quickstart --
    let client = Client::from_env()?; // reads CAMBILL_API_KEY

    let customer = client
        .customers()
        .create(&CustomerInput {
            external_id: Some("user_42".into()),
            name: Some("Sok Dara".into()),
            email: Some("sok@example.com".into()),
            ..Default::default()
        })
        .await?;
    let product = client
        .products()
        .create(&ProductInput {
            name: "Consulting day".into(),
            external_id: Some("plan_consulting".into()),
            ..Default::default()
        })
        .await?;
    let price = client
        .prices()
        .create(&PriceInput::new(&product.id, Currency::Usd, 5000))
        .await?;

    let line = InvoiceLineInput {
        price: Some(price.id),
        quantity: 2,
        ..Default::default()
    };
    let draft = client
        .invoices()
        .create(&InvoiceInput {
            customer: Some(customer.id.clone()),
            due_in_days: Some(14),
            metadata: Some([("order_id".into(), "1001".into())].into()),
            ..InvoiceInput::new(Currency::Usd, vec![line])
        })
        .await?;
    let invoice = client.invoices().finalize(&draft.id).await?;
    println!(
        "{} {} {:?}",
        invoice.number, invoice.total, invoice.hosted_invoice_url
    );

    let paid = client.invoices().retrieve(&invoice.id, None).await?;
    println!("{}", paid.status == InvoiceStatus::Paid);

    let monthly = client
        .prices()
        .create(&PriceInput {
            r#type: Some(PriceType::Recurring),
            interval: Some(BillingInterval::Month),
            ..PriceInput::new(&product.id, Currency::Usd, 900)
        })
        .await?;
    let subscription = client
        .subscriptions()
        .create(&SubscriptionInput {
            customer: Some(customer.id),
            items: Some(vec![SubscriptionItem {
                price: monthly.id,
                quantity: 1,
            }]),
            ..Default::default()
        })
        .await?;

    // Test mode only: bill next month now.
    client.subscriptions().advance(&subscription.id).await?;

    let mine = client
        .subscriptions()
        .list(Some(&SubscriptionListParams {
            product_external_id: Some("plan_consulting".into()),
            status: Some(SubscriptionStatus::Active),
            expand: Some("customer,items".into()),
            ..Default::default()
        }))
        .await?;
    println!("{}", mine.total);
    // -- end --

    payments(&client).await?;
    open_data().await
}

async fn payments(client: &Client) -> cambill::Result<()> {
    let intent = client
        .payment_intents()
        .create(&PaymentIntentInput {
            external_id: Some("order_1001".into()), // your own reference
            description: Some("Order 1001".into()),
            ..PaymentIntentInput::new(1050, Currency::Usd) // $10.50
        })
        .await?;
    println!("{:?}", intent.payment_link);

    let intent = client
        .payment_intents()
        .create(&PaymentIntentInput {
            qr_method: Some("abapay_khqr".into()),
            ..PaymentIntentInput::new(1050, Currency::Usd)
        })
        .await?;
    println!("{:?}", intent.qr_string.or(intent.qr_error));

    let intent = client
        .payment_intents()
        .create(&PaymentIntentInput {
            external_id: Some("order_1001".into()),
            reissue: Some(true), // only when the payment that has it expired
            ..PaymentIntentInput::new(1050, Currency::Usd)
        })
        .await?;
    println!("{} {:?}", intent.id, intent.warning);

    match client.payment_intents().retrieve("pi_test_missing").await {
        Ok(intent) => println!("{:?}", intent.status),
        Err(Error::Api(e)) => eprintln!("{} {:?} {:?}", e.status, e.title, e.trace_id),
        Err(e) => return Err(e), // no answer arrived
    }
    Ok(())
}

async fn open_data() -> cambill::Result<()> {
    let latest = get_open_data(None).await?;
    let days = list_open_data_days(None).await?;
    let past = get_open_data(Some(&OpenDataOptions {
        day: Some(days[0].clone()),
        ..Default::default()
    }))
    .await?;
    println!("{} {}", latest.day, past.day);
    Ok(())
}

// `body` is the raw request body, `signature` the X-Cambill-Signature header.
pub fn handle(body: &[u8], signature: &str, secret: &str) -> cambill::Result<()> {
    let event = construct_event(&VerifyWebhookInput::new(body, signature, secret))?;
    if event.r#type == EventType::InvoicePaid {
        let invoice: Invoice = decode_event_data(&event)?;
        println!("paid: {}", invoice.id);
    }
    Ok(())
}

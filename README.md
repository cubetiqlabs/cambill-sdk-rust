# cambill

Async Rust server SDK for **CamBill**: payments, invoices, subscriptions, KHQR and webhooks.

```bash
cargo add cambill
```

```rust
use cambill::resources::PaymentIntentInput;
use cambill::{Client, Currency};

#[tokio::main]
async fn main() -> cambill::Result<()> {
    let client = Client::from_env()?; // CAMBILL_API_KEY

    let intent = client
        .payment_intents()
        .create(&PaymentIntentInput::new(1250, Currency::Usd)) // $12.50
        .await?;

    println!("{} {:?}", intent.id, intent.payment_link);
    Ok(())
}
```

Rust 1.85+, on Tokio. The guide is at [docs.cambill.cubis.tech/docs/sdk-rust](https://docs.cambill.cubis.tech/docs/sdk-rust).

- Every POST carries an `Idempotency-Key`; 429, 5xx and network errors are retried.
- Redirects are never followed, TLS is 1.2+ (`rustls`), response size is capped, and the key is redacted from `Debug`.
- `examples/` has a checkout, a webhook and every sample from the docs.

## Develop

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

MIT

# kasway-sdk (Rust)

Official Rust SDK for the Kasway API (`resources/openapi.json`). Isolated Cargo workspace so it does not affect the root Kasway server build.

## Quickstart

```rust
use kasway_sdk::KaswayClient;

#[tokio::main]
async fn main() -> Result<(), kasway_sdk::KaswayError> {
    let client = KaswayClient::builder()
        .base_url("https://api-sandbox.kasway.xyz/api")
        .bearer_token("kwt_...")
        .build();
    let networks = client.public().get_networks().await?;
    println!("{networks}");
    Ok(())
}
```

## Regenerate & Test

```bash
node ../../sdk/scripts/generate.mjs
cargo test
```

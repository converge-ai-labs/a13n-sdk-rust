# a13n Rust SDK

`a13n` is the async Rust client for a13n Service. This release targets Service 0.19.0. A client owns a pooled HTTP transport; its resource handles and request builders can move into Tokio tasks.

```toml
[dependencies]
a13n = "=0.19.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Set `A13N_SERVICE_URL`, `A13N_API_KEY`, and `A13N_AGENT`, then run an agent:

```rust,no_run
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = a13n::Client::from_env()?;
    let agent = client.agents().handle(std::env::var("A13N_AGENT")?);
    let run = agent.run("Say hello").await?;
    if let Some(text) = run.text() {
        println!("{text}");
    }
    Ok(())
}
```

`.await` returns the data model. Configure a request by chaining setters before `.await`; use `.send_raw().await` for HTTP status, headers, and request ID.

```rust,no_run
use a13n::{Client, Delivery};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), a13n::Error> {
    let client = Client::from_env()?;
    let entry = client.agents().handle("agt_example")
        .submit("Add a follow-up")
        .thread("thread_example")
        .delivery(Delivery::NextRun)
        .idempotency_key("follow-up-42")
        .timeout(Duration::from_secs(20))
        .await?;
    let run = entry.wait().await?;
    println!("{}: {}", run.id, run.status);
    Ok(())
}
```

See [the guides](docs/README.md) for conversations, authentication, pagination, editable resources, stream recovery, and errors. The optional `realtime` feature adds the native WebSocket transport. [The companion CLI](a13n-service-cli/README.md) uses its own wire interface and release channel.

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md). The pinned Service inputs are in `contract/`; `codegen/` projects the generated Rust wire types onto the owned SDK resource graph. Run `make generate` after changing the contract or generator, then `make check-all`.

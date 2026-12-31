# a13n Rust SDK

Use `a13n`, the async Rust SDK for [Agent Foundation (a13n)](https://a13n.dev/) Service, to run agents and manage resources. See the [Service SDK guide](https://a13n.dev/docs/a13n-service/sdks/) for setup and integration examples.

This checkout targets Service 1.9.0; [`contract/source.json`](contract/source.json) records the exact source revision. The dependency example below uses the published SDK 1.0.0. Use this checkout as a path dependency to try the new API before it ships in a published SDK. A client owns a pooled HTTP transport; its resource handles and request builders can move into Tokio tasks.

```toml
[dependencies]
a13n = "1.0.0"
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

### CRUD with an ETag and cursor pagination

The default SDK supports fetching the Service's ETag and using it for a conditional update or delete. This example creates a disposable dashboard and removes it after listing:

```rust,no_run
use a13n::{Client, models::{DashboardConfig, DashboardCreate, DashboardUpdate}};
use futures_util::{StreamExt, pin_mut};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::from_env()?;
    let dashboards = client.metrics().dashboards();
    let created = dashboards.create(DashboardCreate::new(
        DashboardConfig::default(), "Example dashboard".into(),
    )).await?;
    let dashboard = dashboards.handle(created.id);
    let read = dashboard.get().send_raw().await?;
    let changed = dashboard.update(DashboardUpdate {
        name: Some("Renamed dashboard".into()),
        ..Default::default()
    }).if_match(read.etag().ok_or("missing dashboard ETag")?).send_raw().await?;
    let pages = dashboards.list().limit(20).all();
    pin_mut!(pages);
    while let Some(dashboard) = pages.next().await {
        println!("{}", dashboard?.name);
    }
    dashboard.delete().if_match(changed.etag().ok_or("missing dashboard ETag")?).await?;
    Ok(())
}
```

See [the guides](docs/README.md) for conversations, authentication, pagination, editable resources, stream recovery, and errors. The optional `realtime` feature adds the native WebSocket transport. [The companion CLI](a13n-service-cli/README.md) uses its own wire interface and release channel.

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md). The pinned Service inputs are in `contract/`; `codegen/` projects the generated Rust wire types onto the owned SDK resource graph. Run `make generate` after changing the contract or generator, then `make check-all`.

# Authenticate and bind resources

`Client::from_env()` requires both `A13N_SERVICE_URL` and `A13N_API_KEY`. If `A13N_CA_BUNDLE` is set, the client also trusts that PEM bundle. `Client::new(url, key)` uses the explicit values only; `Client::public(url)` is anonymous. Use `Client::builder(url).ca_bundle(&pem)?` to trust a certificate from a file or configure a `reqwest::ClientBuilder` with `http_builder` for fixtures and custom networking. SDK-built clients disable redirects.

For user authentication, call `Client::login_session(url, email, password).await?`. `client.with_workspace(id)?` derives a login-session client with shared transport, cookies, and CSRF state. API keys already carry their workspace.

## Owned requests and pagination

```rust,no_run
use a13n::Client;
use futures_util::{StreamExt, pin_mut};

#[tokio::main]
async fn main() -> Result<(), a13n::Error> {
    let client = Client::from_env()?;
    let first = client.agents().list().limit(20).await?;
    println!("{} agents on the first page", first.items.len());
    let agents = client.agents().list_all();
    pin_mut!(agents);
    while let Some(agent) = agents.next().await {
        println!("{}", agent?.id);
    }
    Ok(())
}
```

Cursor streams follow `next_cursor` even across empty pages, and reject repeated cursors. Add filters with `.list().limit(50).all()`. The model catalog uses an explicit `limit` for its paged representation; the SDK applies one if needed for `list_all`. Run items use `runs().handle(id).items().get().before(ordinal)` and preserve the Service's ordinal window.

A generated builder borrows neither the client nor the ID. `.send_raw()` returns `RawResponse<T>`, whose `value` is the same data as the default `.await`.

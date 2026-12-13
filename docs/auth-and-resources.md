# Authenticate and bind resources

`Client::from_env()` requires both `A13N_SERVICE_URL` and `A13N_API_KEY`. If `A13N_CA_BUNDLE` is set, the client also trusts that PEM bundle. `Client::new(url, key)` uses the explicit values only; `Client::public(url)` is anonymous. Use `Client::builder(url).ca_bundle(&pem)?` to trust a certificate from a file or configure a `reqwest::ClientBuilder` with `http_builder` for fixtures and custom networking. SDK-built clients disable redirects.

For user authentication, call `Client::login_session(url, email, password).await?`. `client.with_workspace(id)?` derives a login-session client with shared transport, cookies, and CSRF state. API keys already carry their workspace. Select a session workspace for workspace-scoped operations, including provider types and the model catalog. The two native device pairing operations take a dedicated `device_credential`; call them on a `Client::public(url)` so session or API-key credentials cannot accompany the device token.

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

`list().pages()` yields each complete page, including empty pages and its `next_cursor`. Use it to cap HTTP pages. The `.all()` stream yields individual items. Both streams follow `next_cursor` across empty pages and reject repeated cursors. Add filters with `.list().limit(50).all()`. The model catalog uses an explicit `limit` for its paged representation; the SDK applies one if needed for `list_all`. Run items use `runs().handle(id).items().get().before(ordinal)` and preserve the Service's ordinal window.

A generated builder borrows neither the client nor the ID. `.send_raw()` returns `RawResponse<T>`, whose `value` is the same data as the default `.await`. Use `response.etag()` to read the server-provided ETag for a subsequent `.if_match(etag)` write.

`send_receipt()` on the create, submit, fork, and resume request builders returns the Service receipt with HTTP metadata. The default create, submit, and fork requests still return a local inbox handle.

`with_bearer(key)` derives an API-key client sharing the same connection pool and shutdown lifetime. Set transport timeouts with `.connect_timeout(...)` and `.timeout(...)`, opt into a request proxy with `.proxy(...)`, or disable SDK retries with `.no_retries()`.

For prices, use an exact decimal string (such as `"0.000000123456789"`). The `Price::AnyOf1(String)` variant preserves every decimal digit; the numeric variant uses `f64`.

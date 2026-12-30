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

## Manage periodic budgets

Use `client.budgets().list().scope("workspace").all()` for paged discovery and `client.budgets().handle(id)` for detail, update, reset, and delete. Workspace administrators create and edit budgets. Extract the ETag with `.send_raw().await?.etag()` and pass it as `.if_match(etag)` on each mutation of an existing budget. After a stale `412`, read the latest record and decide whether to reapply your change.

Use `BudgetLimitAmount::AnyOf1("25.50".into())` for an exact decimal string or `BudgetLimitAmount::AnyOf0(50.into())` for a JSON number. Budget reads return decimal strings. Set `BudgetUpdate.warning_percent` to `a13n::Patch::Null` to clear the warning threshold. For `reset_day`, monthly budgets accept days `1`–`28` and reject explicit null; daily budgets require null. `Patch::Omit` preserves the reset day if the period stays the same. When you change the period, omission applies the new period's default: day `1` for monthly budgets or null for daily budgets. A budget admission conflict is HTTP `409` and carries `kind`, `reason`, and `resets_at` in the error details. Subscriptions can deliver `budget.warning` and `budget.exceeded`; `a13n::webhooks::unwrap` verifies either delivery and exposes a typed `Event::Budget`.

## Manage Secret Stores and egress credentials

Use `client.secret_stores().list_types()` to discover the store types, configuration requirements, and operator profiles available to your workspace. Register a store with `.create(body)`, then use `.handle(id).test()` to probe authentication. Updates and deletion require the store's current ETag via `.if_match(etag)`.

`CredentialCreate` and `CredentialRotation` accept one source: `value = Some(...)` for an inline secret, or `secret_ref = Some(Box::new(reference))` for an `ExternalSecretRef`. Leave the other field unset. The Service enforces the exclusive choice. Use `client.environments().egress_credentials().handle(id).refresh()` to re-read an external credential and notify existing Sessions. Credential reads expose `source` and `secret_store_id`.

When upgrading from the Service 1.1 contract, remove the inline value argument from `CredentialCreate::new(allowed_hosts, name, value)` and `CredentialRotation::new(value)`, then assign `body.value = Some(value)`. If you construct a `Credential` response fixture, its constructor now takes `secret_store_id` and `source` before `state`.

`RunConfiguration.private_network_access` is `Patch<PrivateNetworkAccess>`. For a submitted run, `Patch::Omit` and `Patch::Null` inherit the configured policy, while `Patch::Value(...)` explicitly requests `Deny` or `AllowLocal` within the operator's ceiling. Run readback exposes the accepted policy through the same type. `RunOptions` and the conversation builder's `.options(...)` method keep their existing signatures.

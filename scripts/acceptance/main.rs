//! Independent executable consuming only the extracted a13n .crate archive.
use a13n::{
    Answer, Client, Delivery, Error, Patch, PreviewInterruptedKind,
    models::{
        AgentUpdate, AppView, BudgetCreate, BudgetLimitAmount, BudgetMetric, BudgetMode,
        BudgetPeriod, BudgetScope, BudgetUpdate, ConnectionUpdate, DefaultToolPrefix,
        DisabledToolPrefix, EntryStatus, ItemState, ProviderKind, ResponseListRunItems,
        ResponseListThreads, RunEnvironment, RunOptions, RunStatus, RunView, ScheduleState,
    },
    streaming::ThreadFrame,
};
use futures_util::{StreamExt, pin_mut};
use serde_json::{Value, json};
use std::{env, error::Error as StdError, time::Duration};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

type Result<T> = std::result::Result<T, Box<dyn StdError>>;

async fn offline() -> Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://{}", listener.local_addr()?);
    let server = tokio::spawn(async move {
        for (route, status, body) in [
            (
                "/api/v1/threads",
                "200 OK",
                r#"{"items":[],"next_cursor":"next"}"#,
            ),
            (
                "/api/v1/threads?cursor=next",
                "200 OK",
                r#"{"items":[],"next_cursor":null}"#,
            ),
            (
                "/api/v1/workspaces/missing",
                "404 Not Found",
                r#"{"error":{"code":"not_found","message":"Missing workspace","details":{"kind":"workspace"},"request_id":null}}"#,
            ),
            (
                "/api/v1/threads",
                "200 OK",
                r#"{"items":[],"next_cursor":null}"#,
            ),
            (
                "/api/v1/cloudflare-deployments?limit=1&cursor=first",
                "200 OK",
                r#"{"available":false,"items":[],"next_cursor":"next"}"#,
            ),
            (
                "/api/v1/cloudflare-deployments?limit=1&cursor=next",
                "200 OK",
                r#"{"available":false,"items":[],"next_cursor":null}"#,
            ),
            (
                "/api/v1/models?limit=0",
                "400 Bad Request",
                r#"{"error":{"code":"invalid_argument","message":"Request validation failed","details":{"fields":[{"field":"query.limit","reason":"greater_than_equal"}]},"request_id":null}}"#,
            ),
        ] {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                let mut chunk = [0; 2048];
                let size = socket.read(&mut chunk).await.unwrap();
                assert!(size > 0);
                request.extend_from_slice(&chunk[..size]);
            }
            let request = String::from_utf8(request).unwrap();
            assert!(request.starts_with(&format!("GET {route} HTTP/1.1\r\n")));
            assert!(
                request
                    .lines()
                    .any(|line| line.eq_ignore_ascii_case("authorization: Bearer offline-key"))
            );
            let reply = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nX-Request-ID: offline-request\r\nETag: \"offline:1\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            socket.write_all(reply.as_bytes()).await.unwrap();
        }
    });
    let client = Client::new(base, "offline-key")?;
    let pages = client.threads().list_all();
    pin_mut!(pages);
    assert!(pages.next().await.is_none());
    assert!(matches!(client.workspaces().handle("missing").get().await,
        Err(Error::Api(error)) if error.status == 404 && error.request_id.as_deref() == Some("offline-request")));
    let threads = client.threads();
    let raw = tokio::spawn(async move { threads.list().send_raw().await }).await??;
    assert_eq!(raw.status.as_u16(), 200);
    assert_eq!(raw.request_id.as_deref(), Some("offline-request"));
    assert_eq!(raw.etag(), Some("\"offline:1\""));
    let app: AppView = serde_json::from_value(json!({
        "app_id":"acceptance.provider", "name":"Acceptance Provider", "distribution":"fixture",
        "version":"1.0.0", "enabled":true, "factory_keys":[], "frontend":null,
        "provider_types":[{"kind":"model", "type":"sdk-fixture"}]
    }))?;
    assert_eq!(app.provider_types[0].kind, ProviderKind::Model);
    assert_eq!(app.provider_types[0].r#type, "sdk-fixture");
    assert!(matches!(raw.value, ResponseListThreads::AnyOf0(page) if page.items.is_empty()));
    let deployments = client
        .providers()
        .cloudflare_deployments()
        .list()
        .limit(1)
        .cursor("first")
        .all();
    pin_mut!(deployments);
    assert!(deployments.next().await.is_none());
    check_validation_error(
        client.models().list().limit(0).await.unwrap_err(),
        "query.limit",
    );
    assert_eq!(serde_json::to_value(AgentUpdate::default())?, json!({}));
    assert_eq!(
        serde_json::to_value(AgentUpdate {
            description: Patch::Null,
            ..Default::default()
        })?,
        json!({"description": null})
    );
    server.await?;
    Ok(())
}

fn check_validation_error(error: Error, expected_field: &str) {
    let Error::Api(error) = error else {
        panic!("expected Service validation error")
    };
    assert_eq!(error.status, 400);
    assert_eq!(error.code, "invalid_argument");
    assert!(
        error
            .field_issues()
            .any(|(field, reason)| field == expected_field && !reason.is_empty())
    );
}

async fn service_contract(client: &Client, agent_id: String, run: &RunView) -> Result<()> {
    let agent = client.agents().handle(agent_id);
    let current = agent.get().send_raw().await?;
    let set = agent
        .update(AgentUpdate {
            description: Patch::from("SDK acceptance".to_owned()),
            ..Default::default()
        })
        .if_match(current.etag().expect("agent ETag"))
        .send_raw()
        .await?;
    let preserved = agent
        .update(AgentUpdate {
            name: Some(set.value.name.clone()),
            ..Default::default()
        })
        .if_match(set.etag().expect("updated agent ETag"))
        .send_raw()
        .await?;
    assert_eq!(preserved.value.description, "SDK acceptance");
    let cleared = agent
        .update(AgentUpdate {
            description: Patch::Null,
            ..Default::default()
        })
        .if_match(preserved.etag().expect("updated agent ETag"))
        .await?;
    assert!(cleared.description.is_empty());
    let invalid = agent
        .update(AgentUpdate {
            name: Some(String::new()),
            ..Default::default()
        })
        .if_match(cleared.etag())
        .await
        .unwrap_err();
    check_validation_error(invalid, "body.name");

    let schedule = client
        .schedules()
        .create(serde_json::from_value(json!({
            "name": "SDK archive acceptance", "state": "paused",
            "schedule": {"type":"cron", "expression":"0 0 * * *", "timezone":"UTC"},
            "invocation": {"agent_id":cleared.id, "agent_revision_id":null,
                           "payload":{"content":[{"type":"text", "text":"scheduled acceptance"}]}}
        }))?)
        .send_raw()
        .await?;
    let archived = client
        .schedules()
        .handle(&schedule.value.id)
        .archive()
        .if_match(schedule.headers["etag"].to_str()?)
        .await?;
    assert_eq!(archived.state, ScheduleState::Archived);

    let asset = client
        .assets()
        .upload(b"SDK retire acceptance".to_vec())
        .filename("acceptance.txt")
        .content_type("text/plain")
        .send_raw()
        .await?;
    let retired = client
        .assets()
        .handle(&asset.value.id)
        .retire()
        .if_match(asset.etag().expect("updated agent ETag"))
        .await?;
    assert!(retired.retired_at.is_some());

    let summary = client
        .runs()
        .summarize()
        .sealed_after(run.created_at)
        .await?;
    assert!(summary.total.is_some_and(|total| total > 0));
    let models = client.models().list().await?;
    let key = &models.items.first().expect("scripted model fixture").key;
    client.models().handle(key).pricing().await?;
    assert!(
        client
            .threads()
            .handle(&run.thread_id)
            .browsers()
            .get()
            .await?
            .items
            .is_empty()
    );
    let connections = client.connections();
    let connection = connections
        .create(serde_json::from_value(json!({
            "type": "mcp", "name": "SDK archive acceptance",
            "config": {"url": "http://model:8080/mcp", "tool_prefix": false}
        }))?)
        .send_raw()
        .await?;
    let catalog = client
        .agents()
        .toolsets()
        .list()
        .connection_ids(vec![connection.value.id.clone()])
        .await?;
    let source = catalog
        .discovery_sources
        .iter()
        .find(|source| source.id == connection.value.id)
        .expect("connection discovery source");
    assert!(matches!(
        source
            .default_tool_prefix
            .as_ref()
            .and_then(Option::as_ref)
            .map(Box::as_ref),
        Some(DefaultToolPrefix::AnyOf1(DisabledToolPrefix::False))
    ));
    assert!(
        source
            .fallback_group_name
            .as_deref()
            .is_some_and(|name| name.starts_with("conn-"))
    );
    let archived_connection = connections
        .handle(&connection.value.id)
        .update(ConnectionUpdate {
            archived: Some(true),
            ..Default::default()
        })
        .if_match(connection.headers["etag"].to_str()?)
        .await?;
    assert!(archived_connection.archived);
    let archived_connections = connections.list().archive_view("archived").await?;
    assert!(archived_connections.items.iter().all(|item| item.archived));
    assert!(
        archived_connections
            .items
            .iter()
            .any(|item| item.id == archived_connection.id)
    );
    Ok(())
}

async fn budgets(client: &Client) -> Result<()> {
    let budgets = client.budgets();
    let mut create = BudgetCreate::new(
        BudgetLimitAmount::AnyOf1("25.50".into()),
        BudgetMetric::Usd,
        BudgetMode::Notify,
        BudgetPeriod::Month,
        BudgetScope::Workspace,
    );
    create.warning_percent = Some(Some(80));
    let created = budgets.create(create).send_raw().await?;
    let budget = budgets.handle(&created.value.id);
    // Capture assertion failures as errors so the cleanup below can still run.
    let check =
        |ok, message: &'static str| -> Result<()> { if ok { Ok(()) } else { Err(message.into()) } };
    let acceptance: Result<()> = async {
        check(created.status == 201, "budget create status")?;
        let original_etag = created.etag().ok_or("budget create ETag")?;
        check(
            created.value.limit_amount.parse::<f64>()? == 25.5,
            "budget decimal string",
        )?;
        let page = budgets.list().scope("workspace").limit(10).await?;
        check(
            page.items.iter().any(|item| item.id == created.value.id),
            "budget list omitted workspace budget",
        )?;
        let original = budget.get().send_raw().await?;
        check(
            original.etag() == Some(original_etag) && original.value.warning_percent == Some(80),
            "budget read state",
        )?;
        let updated = budget
            .update(BudgetUpdate {
                limit_amount: Some(Box::new(BudgetLimitAmount::AnyOf0(50.into()))),
                warning_percent: Patch::Null,
                ..Default::default()
            })
            .if_match(original_etag)
            .send_raw()
            .await?;
        let update_etag = updated.etag().ok_or("budget update ETag")?;
        check(
            update_etag != original_etag
                && updated.value.limit_amount.parse::<f64>()? == 50.0
                && updated.value.warning_percent.is_none(),
            "budget update state",
        )?;
        let reset = budget.reset().if_match(update_etag).send_raw().await?;
        let reset_etag = reset.etag().ok_or("budget reset ETag")?;
        check(
            reset_etag != update_etag && reset.value.last_reset_at.is_some(),
            "budget reset state",
        )?;
        let stale = budget.delete().if_match(update_etag).await;
        check(
            matches!(stale, Err(Error::Api(error)) if error.status == 412),
            "stale budget ETag must return 412",
        )?;
        let deleted = budget.delete().if_match(reset_etag).send_raw().await?;
        check(deleted.status == 204, "budget delete status")?;
        check(
            matches!(budget.get().await, Err(Error::Api(error)) if error.status == 404),
            "deleted budget must return 404",
        )
    }
    .await;
    if let Err(error) = acceptance {
        let cleanup: Result<()> = async {
            match budget.get().send_raw().await {
                Ok(current) => {
                    budget
                        .delete()
                        .if_match(current.etag().ok_or("budget cleanup ETag")?)
                        .await?
                }
                Err(Error::Api(error)) if error.status == 404 => {}
                Err(error) => return Err(error.into()),
            }
            Ok(())
        }
        .await;
        if let Err(cleanup_error) = cleanup {
            return Err(format!("{error}; budget cleanup failed: {cleanup_error}").into());
        }
        return Err(error);
    }
    Ok(())
}

async fn live() -> Result<()> {
    let client = Client::from_env()?;
    let workspace = env::var("A13N_WORKSPACE")?;
    let agent = client.agents().handle(env::var("A13N_AGENT")?);
    let tool_agent = client.agents().handle(env::var("A13N_CLIENT_TOOL_AGENT")?);
    let async_agent = client.agents().handle(env::var("A13N_ASYNC_TOOL_AGENT")?);

    assert_eq!(
        client
            .providers()
            .types()
            .handle("model")
            .list()
            .send_raw()
            .await?
            .status,
        200
    );
    assert_eq!(
        client
            .models()
            .catalog()
            .list()
            .limit(1)
            .send_raw()
            .await?
            .status,
        200
    );
    budgets(&client).await?;
    let disabled_trace = client
        .traces()
        .list()
        .skill_available("sdk-fixture")
        .limit(1)
        .await
        .unwrap_err();
    assert!(matches!(disabled_trace, Error::Api(error)
        if error.status == 503 && error.code == "unavailable" && error.details["dependency"] == "trace"));

    // The scripted fixture has no Environments. Valid wire selectors must
    // reach Service resolution and report a failed Entry for absent targets.
    for environment in [
        RunEnvironment::fresh("envtpl_00000000000000000000"),
        RunEnvironment::existing("env_00000000000000000000"),
    ] {
        let result = agent
            .run("unavailable environment")
            .options(RunOptions {
                environment: Patch::from(Box::new(environment)),
                ..Default::default()
            })
            .await;
        let Err(Error::InboxEntry { entry, run: None }) = result else {
            panic!("an absent Environment target must return a failed Entry");
        };
        assert_eq!(entry.status, EntryStatus::Failed);
        assert!(entry.assigned_run_id.is_none());
        assert!(entry.failure.is_some_and(|failure| {
            !failure.code.trim().is_empty() && !failure.message.trim().is_empty()
        }));
    }
    let hello = agent
        .run("say hello")
        .options(RunOptions {
            environment: Patch::from(Box::new(RunEnvironment::none())),
            ..Default::default()
        })
        .await?;
    assert_eq!(hello.text(), Some("Hello from a13n scripted model."));
    service_contract(&client, env::var("A13N_AGENT")?, &hello).await?;
    let structured = agent.run("[json]").await?;
    assert_eq!(
        structured.output_as::<Value>()?,
        json!({"ok":true,"answer":42})
    );
    let failed = agent.run("[fail]").await?;
    assert_eq!(failed.status, RunStatus::Failed);
    eprintln!("Installed crate: text, structured output, and failed Run passed; checking preview");
    let mut stream = agent.stream("say hello").await?;
    let mut saw_text_patch = false;
    loop {
        match stream.next_event().await {
            Ok(Some(ThreadFrame::Delta { data, .. })) => {
                if data.event.get("type").and_then(Value::as_str) == Some("TEXT_MESSAGE_CONTENT") {
                    let patch = data.item.expect("visible text event carries an ItemPatch");
                    assert!(!patch.changes.is_empty());
                    saw_text_patch = true;
                }
            }
            Ok(Some(_)) => {}
            Ok(None) => break,
            Err(Error::PreviewInterrupted(error))
                if error.kind == PreviewInterruptedKind::MissingTerminalBoundary =>
            {
                break;
            }
            Err(error) => return Err(error.into()),
        }
    }
    let streamed = stream.result().await?;
    assert_eq!(streamed.text(), hello.text());
    assert!(saw_text_patch, "scripted model produced no text ItemPatch");

    eprintln!("Installed crate: preview deltas and final readback passed; checking cancellation");
    let held = agent.submit("[hold]").await?;
    let run = tokio::time::timeout(Duration::from_secs(30), async {
        loop {
            let entry = client
                .threads()
                .handle(held.thread_id())
                .inbox()
                .handle(held.id())
                .get()
                .await?;
            if let Some(run) = entry.assigned_run_id {
                return Ok::<_, Error>(run);
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await??;
    let held_run = client.runs().handle(run);
    held_run.cancel().await?;
    assert_eq!(held_run.result().await?.status, RunStatus::Cancelled);

    eprintln!("Installed crate: cancellation passed; checking client tools");
    let waiting = tool_agent.run("[tool]").await?;
    assert_eq!(waiting.status, RunStatus::Waiting);
    let ResponseListRunItems::AnyOf0(items) =
        client.runs().handle(&waiting.id).items().get().await?
    else {
        return Err("Expected detailed Run Items".into());
    };
    assert!(
        items
            .items
            .iter()
            .any(|item| item.state == ItemState::Waiting)
    );
    let blocked = tool_agent
        .submit("follow up after the tool")
        .thread(&waiting.thread_id)
        .delivery(Delivery::NextRun)
        .await?;
    let Error::InboxEntry { entry, run: None } = blocked.wait().await.unwrap_err() else {
        return Err("Expected the Entry to report the blocking Run".into());
    };
    assert_eq!(
        entry.blocked_by_run_id.flatten().as_deref(),
        Some(waiting.id.as_str())
    );
    let thread = client
        .threads()
        .handle(&waiting.thread_id)
        .get()
        .send_raw()
        .await?;
    let etag = thread
        .headers
        .get("etag")
        .ok_or("Thread response has no ETag")?;
    blocked.withdraw().if_match(etag.to_str()?).await?;
    let [call] = waiting.pending_calls() else {
        return Err("Expected one blocking client tool".into());
    };
    assert_eq!(call.tool_name, "local_review");
    let next = client
        .runs()
        .handle(&waiting.id)
        .resume(
            [(
                call.tool_call_id.clone(),
                Answer::returned(json!("accepted")),
            )]
            .into(),
        )
        .await?;
    assert_ne!(next.id(), waiting.id);
    assert!(
        next.result()
            .await?
            .text()
            .is_some_and(|text| text.contains("Reviewed:") && text.contains("accepted"))
    );

    let entry = async_agent.submit("[async_tool]").await?;
    let tools = client.threads().handle(entry.thread_id()).tool_executions();
    let execution = tokio::time::timeout(Duration::from_secs(30), async {
        loop {
            if let Some(execution) = tools
                .list()
                .await?
                .items
                .into_iter()
                .find(|item| item.tool_name == "async_review")
            {
                return Ok::<_, Error>(execution);
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await??;
    let tool = tools.handle(execution.execution_id);
    tool.succeed(json!({"accepted":true})).await?;
    tool.result().await?;
    tool.observation().await?;

    if let Some(path) = env::var_os("A13N_LOGIN_CREDENTIALS_FILE") {
        let credentials: Value = serde_json::from_slice(&std::fs::read(path)?)?;
        let field = |name: &str| {
            credentials[name]
                .as_str()
                .ok_or("Invalid human fixture credentials file")
        };
        let mut builder = Client::builder(env::var("A13N_SERVICE_URL")?);
        if let Some(ca) = env::var_os("A13N_CA_BUNDLE") {
            builder = builder.ca_bundle(&std::fs::read(ca)?)?;
        }
        let human = builder
            .login_session(field("email")?, field("password")?)
            .await?;
        assert_eq!(field("workspace_id")?, workspace);
        let missing_scope = |result: Error| {
            assert!(matches!(result, Error::Api(error) if error.status == 400));
        };
        missing_scope(
            human
                .providers()
                .types()
                .handle("model")
                .list()
                .await
                .unwrap_err(),
        );
        missing_scope(human.models().catalog().list().limit(1).await.unwrap_err());
        let scoped = human.with_workspace(&workspace)?;
        assert_eq!(
            scoped
                .providers()
                .types()
                .handle("model")
                .list()
                .send_raw()
                .await?
                .status,
            200
        );
        assert_eq!(
            scoped
                .models()
                .catalog()
                .list()
                .limit(1)
                .send_raw()
                .await?
                .status,
            200
        );
        let organization = scoped
            .workspaces()
            .handle(&workspace)
            .get()
            .await?
            .organization_id;
        let apps = scoped
            .organizations()
            .handle(organization)
            .app_plugins()
            .list()
            .await?;
        for app in apps.items {
            assert!(serde_json::to_value(app)?["provider_types"].is_array());
        }
    }
    println!("Installed crate verified the Service 0.23.0 workflow fixtures");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    offline().await?;
    if !env::args().any(|arg| arg == "--offline") {
        live().await?;
    }
    Ok(())
}

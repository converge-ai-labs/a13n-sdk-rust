//! Independent executable consuming only the extracted a13n .crate archive.
use a13n::{
    Answer, Client, Delivery, Error, PreviewInterruptedKind,
    models::{ItemState, ResponseListRunItems, ResponseListThreads, RunStatus},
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
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nX-Request-ID: offline-request\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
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
    assert!(matches!(raw.value, ResponseListThreads::AnyOf0(page) if page.items.is_empty()));
    server.await?;
    Ok(())
}

async fn live() -> Result<()> {
    let client = Client::from_env()?;
    let workspace = env::var("A13N_WORKSPACE")?;
    let agent = client.agents().handle(env::var("A13N_AGENT")?);
    let tool_agent = client.agents().handle(env::var("A13N_CLIENT_TOOL_AGENT")?);
    let async_agent = client.agents().handle(env::var("A13N_ASYNC_TOOL_AGENT")?);

    let hello = agent.run("say hello").await?;
    assert_eq!(hello.text(), Some("Hello from a13n scripted model."));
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
        human.with_workspace(&workspace)?.agents().list().await?;
    }
    println!("Installed crate verified Service 0.9.0 workflow fixtures");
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

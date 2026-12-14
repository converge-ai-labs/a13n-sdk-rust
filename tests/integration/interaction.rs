use crate::common::{Reply, client, sample, server};
use a13n::{Answer, Delivery, Error, RunStatus, ToolLoopConfig, models};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

fn receipt(thread: &str) -> Value {
    let mut value = sample("Submitted");
    value["thread"]["id"] = json!(thread);
    value["entry"]["id"] = json!("entry");
    value["entry"]["thread_id"] = json!(thread);
    value["run"] = Value::Null;
    value
}
fn entry(status: &str, assigned: &str) -> Value {
    let mut value = sample("EntryView");
    value["id"] = json!("entry");
    value["thread_id"] = json!("thread");
    value["status"] = json!(status);
    value["assigned_run_id"] = json!(assigned);
    value
}
fn snapshot(id: &str, status: &str, output: Value) -> Value {
    let mut value = sample("RunView");
    value["id"] = json!(id);
    value["thread_id"] = json!("thread");
    value["status"] = json!(status);
    value["output"] = output;
    value
}
fn delta(run: &str, seq: u64, event: Value) -> String {
    format!(
        "event: delta\nid: {seq}-0\ndata: {}\n\n",
        json!({"run_id":run,"attempt":1,"sequence":seq,"event":event,"item":null})
    )
}

#[tokio::test]
async fn submit_does_not_wait_and_result_only_binds_consumed() {
    let count = AtomicUsize::new(0);
    let mut fixture = server(move |request| {
        if request.method == "POST" {
            return Reply::json(201, receipt("thread"));
        }
        if request.target.contains("/inbox/entry") {
            let (status, id) = if count.fetch_add(1, Ordering::Relaxed) == 0 {
                ("assigned", "provisional")
            } else {
                ("consumed", "actual")
            };
            return Reply::json(200, entry(status, id));
        }
        assert!(request.target.ends_with("/runs/actual?view=detailed"));
        Reply::json(200, snapshot("actual", "completed", json!({"answer":42})))
    })
    .await;
    let client = client(&fixture);
    let agent = client.agents().handle("agent");
    drop(client);
    let accepted = tokio::spawn(async move {
        agent
            .submit("hello")
            .delivery(Delivery::NextRun)
            .idempotency_key("intent-1")
            .send_raw()
            .await
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(accepted.status, 201);
    assert_eq!(accepted.request_id.as_deref(), Some("req_test"));
    let posted = fixture.requests.recv().await.unwrap();
    assert_eq!(posted.header("idempotency-key").unwrap(), "intent-1");
    assert_eq!(posted.json()["delivery"], "next_run");
    assert_eq!(posted.json()["input"]["content"][0]["text"], "hello");
    assert!(fixture.requests.try_recv().is_err());
    let run = accepted.value.wait().await.unwrap();
    assert_eq!(run.status, RunStatus::Completed);
    assert!(run.text().is_none());
    assert_eq!(
        run.output_as::<HashMap<String, u32>>().unwrap()["answer"],
        42
    );
}

#[tokio::test]
async fn failed_or_withdrawn_entries_stay_unincorporated_with_optional_run_evidence() {
    for status in ["failed", "withdrawn"] {
        let fixture = server(move |request| {
            if request.target.contains("/inbox/") {
                Reply::json(200, entry(status, "assigned"))
            } else {
                Reply::json(200, snapshot("assigned", "completed", json!("unrelated")))
            }
        })
        .await;
        let sdk = client(&fixture);
        let err = sdk
            .threads()
            .handle("thread")
            .inbox()
            .handle("entry")
            .wait()
            .await
            .unwrap_err();
        let Error::InboxEntry { entry, run } = err else {
            panic!("{err}");
        };
        assert_eq!(entry.status.to_string(), status);
        assert_eq!(run.unwrap().id, "assigned");
    }
}

#[tokio::test]
async fn every_incorporating_helper_stops_on_the_first_blocked_entry_read() {
    for mode in ["run", "stream", "wait"] {
        let mut fixture = server(|request| {
            if request.method == "POST" {
                return Reply::json(201, receipt("thread"));
            }
            assert!(
                request
                    .target
                    .ends_with("/threads/thread/inbox/entry?view=detailed")
            );
            let mut blocked = entry("pending", "provisional");
            blocked["assigned_run_id"] = Value::Null;
            blocked["blocked_by_run_id"] = json!("run_blocking");
            Reply::json(200, blocked)
        })
        .await;
        let sdk = client(&fixture);
        let agent = sdk.agents().handle("agent");
        let failure = match mode {
            "run" => agent
                .run("queued")
                .thread("thread")
                .delivery(Delivery::NextRun)
                .await
                .err(),
            "stream" => agent
                .stream("queued")
                .thread("thread")
                .delivery(Delivery::NextRun)
                .await
                .err(),
            _ => agent
                .submit("queued")
                .thread("thread")
                .delivery(Delivery::NextRun)
                .await
                .unwrap()
                .wait()
                .await
                .err(),
        }
        .expect("blocked entry must stop observation");
        assert!(failure.to_string().contains("run_blocking"));
        let Error::InboxEntry { entry, run: None } = failure else {
            panic!("{failure}");
        };
        assert_eq!(entry.status, models::EntryStatus::Pending);
        assert_eq!(
            entry.blocked_by_run_id.flatten().as_deref(),
            Some("run_blocking")
        );
        assert_eq!(fixture.requests.recv().await.unwrap().method, "POST");
        assert_eq!(fixture.requests.recv().await.unwrap().method, "GET");
        assert!(fixture.requests.try_recv().is_err());
    }
}

#[tokio::test]
async fn incompatible_steer_keeps_the_service_conflict_reason_and_details() {
    let details = json!({"kind":"run","id":"active","reason":"steer_incompatible"});
    let response = details.clone();
    let mut fixture = server(move |request| {
        assert_eq!(request.method, "POST");
        assert!(request.target.ends_with("/threads/thread/inbox"));
        assert_eq!(request.json()["delivery"], "steer");
        Reply::json(409, json!({"error":{"code":"conflict","message":"Incompatible with active Run","details":response,"request_id":"req_steer"}}))
    }).await;
    let Error::Api(error) = client(&fixture)
        .agents()
        .handle("agent")
        .run("hello")
        .thread("thread")
        .delivery(Delivery::Steer)
        .await
        .unwrap_err()
    else {
        panic!("expected Service conflict");
    };
    assert_eq!(error.status, 409);
    assert_eq!(error.reason.as_deref(), Some("steer_incompatible"));
    assert_eq!(error.details, details);
    assert_eq!(error.request_id.as_deref(), Some("req_steer"));
    fixture.requests.recv().await.unwrap();
    assert!(fixture.requests.try_recv().is_err());
}

#[tokio::test]
async fn chat_keeps_accepted_thread_and_run_failure_is_data() {
    let mut fixture = server(|request| {
        if request.method == "POST" {
            Reply::json(200, receipt("thread"))
        } else if request.target.contains("/inbox/entry") {
            Reply::json(200, entry("consumed", "run"))
        } else {
            Reply::json(200, snapshot("run", "failed", Value::Null))
        }
    })
    .await;
    let sdk = client(&fixture);
    let chat = sdk.agents().handle("agent").chat(None);
    assert_eq!(chat.run("one").await.unwrap().status, RunStatus::Failed);
    assert_eq!(chat.thread_id().await.as_deref(), Some("thread"));
    chat.submit("two").await.unwrap();
    let request = fixture.requests.recv().await.unwrap();
    assert!(request.target.ends_with("/threads"));
    for _ in 0..2 {
        fixture.requests.recv().await.unwrap();
    }
    assert!(
        fixture
            .requests
            .recv()
            .await
            .unwrap()
            .target
            .ends_with("/threads/thread/inbox")
    );
}

#[tokio::test]
async fn resume_is_atomic_and_async_tools_and_mcp_have_distinct_targets() {
    let mut fixture = server(|request| match request.target.rsplit('/').next().unwrap() {
        "resume" => Reply::json(201, snapshot("successor", "accepted", Value::Null)),
        "respond" if request.target.contains("tool-executions") => {
            Reply::json(200, sample("ExecutionView"))
        }
        _ => Reply::bytes(204, "application/json", Vec::new()),
    })
    .await;
    let sdk = client(&fixture);
    let successor = sdk
        .runs()
        .handle("original")
        .resume(HashMap::from([
            ("approval".to_owned(), Answer::approve()),
            ("value".to_owned(), Answer::returned(Value::Null)),
            ("failure".to_owned(), Answer::failed("broken")),
            ("deny".to_owned(), Answer::deny("not approved")),
        ]))
        .await
        .unwrap();
    assert_eq!(successor.id(), "successor");
    let req = fixture.requests.recv().await.unwrap();
    assert!(req.target.ends_with("/runs/original/resume"));
    assert_eq!(req.json()["approvals"]["deny"]["reason"], "not approved");
    assert_eq!(req.json()["calls"]["value"]["value"], Value::Null);
    let execution = sdk
        .threads()
        .handle("thread")
        .tool_executions()
        .handle("exec");
    execution.succeed(json!({"ok":true})).await.unwrap();
    let req = fixture.requests.recv().await.unwrap();
    assert!(req.target.ends_with("/tool-executions/exec/respond"));
    assert_eq!(
        req.json(),
        json!({"status":"succeeded","value":{"ok":true}})
    );
    sdk.runs()
        .handle("original")
        .mcp_inputs()
        .handle("request")
        .decline()
        .await
        .unwrap();
    let req = fixture.requests.recv().await.unwrap();
    assert!(
        req.target
            .ends_with("/runs/original/mcp-inputs/request/response")
    );
    assert_eq!(req.json(), json!({"action":"decline"}));
    assert_eq!(ToolLoopConfig::default().max_rounds, 10);
}

#[tokio::test]
async fn compacted_text_discloses_interruption_and_keeps_run_readback() {
    use futures_util::{StreamExt, pin_mut};
    let fixture = server(|request| {
        if request.method == "POST" {
            Reply::json(201, receipt("thread"))
        } else if request.target.contains("inbox/") {
            Reply::json(200, entry("consumed", "run"))
        } else if request.target.ends_with("/stream") {
            let start = delta(
                "run",
                1,
                json!({"type":"TEXT_MESSAGE_START","messageId":"m","role":"assistant"}),
            );
            let frame = json!({"run_id":"run","attempt":1,"sequence":2,
                "event":{"type":"TEXT_MESSAGE_CONTENT","messageId":"m","delta":""},
                "item":{"changes":[{"op":"update","id":"text","set":{"text":"projected"}}]}});
            Reply::sse(&format!("{start}event: delta\nid: 2-0\ndata: {frame}\n\n"))
        } else {
            Reply::json(200, snapshot("run", "completed", json!("authoritative")))
        }
    })
    .await;
    let mut stream = client(&fixture)
        .agents()
        .handle("agent")
        .stream("hi")
        .await
        .unwrap();
    {
        let text = stream.text_stream();
        pin_mut!(text);
        assert!(matches!(
            text.next().await,
            Some(Err(Error::PreviewInterrupted(error))) if error.kind == a13n::PreviewInterruptedKind::CompactedText
        ));
    }
    assert_eq!(stream.result().await.unwrap().text(), Some("authoritative"));
}

#[tokio::test]
async fn text_preview_excludes_foreign_and_child_events_and_drop_does_not_cancel() {
    use futures_util::{StreamExt, pin_mut};
    let fixture=server(|request| {
        if request.method == "POST" { return Reply::json(200,receipt("thread")); }
        if request.target.contains("inbox/") { return Reply::json(200, entry("consumed","run")); }
        if request.target.ends_with("/stream") {
            return Reply::sse(&format!("{}{}{}{}",
                delta("old",1,json!({"type":"TEXT_MESSAGE_START","messageId":"foreign","role":"assistant"})),
                delta("run",2,json!({"type":"TEXT_MESSAGE_START","messageId":"ours","role":"assistant"})),
                delta("run",3,json!({"type":"TEXT_MESSAGE_CONTENT","messageId":"child","delta":"ignored","subagentRunId":"sub"})),
                delta("run",4,json!({"type":"TEXT_MESSAGE_CONTENT","messageId":"ours","delta":"hello"})),
            ));
        }
        Reply::json(200,snapshot("run","completed",json!("authoritative")))
    }).await;
    let sdk = client(&fixture);
    let mut run = sdk
        .agents()
        .handle("agent")
        .stream("hi")
        .timeout(Duration::from_secs(5))
        .await
        .unwrap();
    {
        let text = run.text_stream();
        pin_mut!(text);
        assert_eq!(text.next().await.unwrap().unwrap(), "hello");
    }
    assert_eq!(run.result().await.unwrap().text(), Some("authoritative"));
}

#[test]
fn run_and_thread_are_data_and_handles_can_cross_tasks() {
    fn send_sync<T: Send + Sync + 'static>() {}
    send_sync::<a13n::Client>();
    send_sync::<a13n::AgentHandle>();
    send_sync::<a13n::ThreadHandle>();
    send_sync::<a13n::InboxEntryHandle>();
    send_sync::<a13n::RunHandle>();
    let status: models::RunStatus = serde_json::from_str("\"new_service_state\"").unwrap();
    assert_eq!(
        status,
        models::RunStatus::Unknown("new_service_state".into())
    );
    assert_eq!(
        serde_json::to_string(&status).unwrap(),
        "\"new_service_state\""
    );
}

#[tokio::test]
async fn a_foreign_success_receipt_preserves_key_and_never_rebinds_chat() {
    for (reply, kind) in [
        (
            Reply::json(200, receipt("other-thread")),
            a13n::ProtocolKind::InvalidReceipt,
        ),
        (
            Reply::bytes(200, "application/json", b"{".to_vec()),
            a13n::ProtocolKind::InvalidJson,
        ),
    ] {
        let mut fixture = server(move |_| reply.clone()).await;
        let sdk = client(&fixture);
        let chat = sdk.agents().handle("agent").chat(Some("thread"));
        let outcome = chat.submit("hello").idempotency_key("fixed-key").await;
        assert!(
            matches!(outcome, Err(Error::UnknownOutcome { idempotency_key, http_status: Some(200), cause, .. })
            if idempotency_key == "fixed-key" && matches!(cause.as_ref(), Error::UnexpectedResponse(error)
                if error.kind == kind && error.request_id.as_deref() == Some("req_test")))
        );
        assert_eq!(chat.thread_id().await.as_deref(), Some("thread"));
        assert!(
            fixture
                .requests
                .recv()
                .await
                .unwrap()
                .target
                .ends_with("/threads/thread/inbox")
        );
        assert!(fixture.requests.try_recv().is_err());
    }
}

#[tokio::test]
async fn preview_handshake_failure_leaves_the_bound_run_available() {
    let mut fixture = server(|request| {
        if request.method == "POST" {
            return Reply::json(201, receipt("thread"));
        }
        if request.target.contains("inbox/") {
            return Reply::json(200, entry("consumed", "run"));
        }
        if request.target.ends_with("/stream") {
            return Reply::json(503, json!({}));
        }
        Reply::json(200, snapshot("run", "completed", json!("authoritative")))
    })
    .await;
    let sdk = client(&fixture);
    let mut preview = sdk.agents().handle("agent").stream("hello").await.unwrap();
    assert_eq!(preview.run().id(), "run");
    for _ in 0..2 {
        fixture.requests.recv().await.unwrap();
    }
    assert!(fixture.requests.try_recv().is_err());
    assert!(matches!(preview.next_event().await, Err(Error::Api(error)) if error.status == 503));
    assert_eq!(
        preview.result().await.unwrap().text(),
        Some("authoritative")
    );
}

#[tokio::test]
async fn an_earlier_checkpoint_does_not_cut_off_delayed_terminal_preview() {
    use futures_util::{StreamExt, pin_mut};
    let fixture = server(|request| {
        if request.method == "POST" { return Reply::json(201, receipt("thread")); }
        if request.target.contains("inbox/") { return Reply::json(200, entry("consumed", "run")); }
        if request.target.ends_with("/stream") {
            let mut reply = Reply::sse("");
            reply.chunks = vec![
                (Duration::ZERO, (delta("run", 1, json!({"type":"TEXT_MESSAGE_START","messageId":"m","role":"assistant"})) +
                    "event: boundary\nid: 2-0\ndata: {\"run_id\":\"run\",\"attempt\":1,\"sequence\":1}\n\n").into_bytes()),
                (Duration::from_millis(750), (delta("run", 2, json!({"type":"TEXT_MESSAGE_CONTENT","messageId":"m","delta":"tail"})) +
                    &delta("run", 3, json!({"type":"TEXT_MESSAGE_END","messageId":"m"})) +
                    &delta("run", 4, json!({"type":"RUN_FINISHED"})) +
                    "event: boundary\nid: 5-0\ndata: {\"run_id\":\"run\",\"attempt\":1,\"sequence\":4}\n\n").into_bytes()),
            ];
            return reply;
        }
        Reply::json(200, snapshot("run", "completed", json!("tail")))
    }).await;
    let sdk = client(&fixture);
    let mut preview = sdk
        .agents()
        .handle("agent")
        .stream("hello")
        .timeout(Duration::from_secs(3))
        .await
        .unwrap();
    {
        let text = preview.text_stream();
        pin_mut!(text);
        assert_eq!(text.next().await.unwrap().unwrap(), "tail");
        assert!(text.next().await.is_none());
    }
    assert_eq!(preview.result().await.unwrap().text(), Some("tail"));
}

#[tokio::test]
async fn a_sealed_run_without_a_stream_boundary_reports_incomplete_preview() {
    use futures_util::{StreamExt, pin_mut};
    let fixture = server(|request| {
        if request.method == "POST" {
            return Reply::json(201, receipt("thread"));
        }
        if request.target.contains("inbox/") {
            return Reply::json(200, entry("consumed", "run"));
        }
        if request.target.ends_with("/stream") {
            let mut reply = Reply::sse("");
            let prefix = delta(
                "run",
                1,
                json!({"type":"TEXT_MESSAGE_START","messageId":"m","role":"assistant"}),
            ) + &delta(
                "run",
                2,
                json!({"type":"TEXT_MESSAGE_CONTENT","messageId":"m","delta":"partial"}),
            );
            reply.chunks = vec![
                (Duration::ZERO, prefix.into_bytes()),
                (Duration::from_secs(5), b": still open\n\n".to_vec()),
            ];
            return reply;
        }
        Reply::json(200, snapshot("run", "completed", json!("authoritative")))
    })
    .await;
    let mut stream = client(&fixture)
        .agents()
        .handle("agent")
        .stream("hello")
        .timeout(Duration::from_secs(4))
        .await
        .unwrap();
    {
        let text = stream.text_stream();
        pin_mut!(text);
        assert_eq!(text.next().await.unwrap().unwrap(), "partial");
        assert!(
            matches!(text.next().await, Some(Err(Error::PreviewInterrupted(error)))
            if error.kind == a13n::PreviewInterruptedKind::MissingTerminalBoundary)
        );
    }
    assert_eq!(stream.result().await.unwrap().text(), Some("authoritative"));
}

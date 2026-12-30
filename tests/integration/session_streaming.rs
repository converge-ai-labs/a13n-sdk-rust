use crate::common::*;
use a13n::{
    Error, ProtocolKind,
    streaming::{SessionFrame, SessionStreamOptions},
};
use serde_json::{Value, json};
use std::time::Duration;

fn thread() -> Value {
    json!({"thread":sample("ThreadView"),"current_run":null,"last_run":null,"entries":[]})
}
fn items() -> Value {
    json!({"thread_id":"t","run_id":"r","first":6,"items":[],"complete":false})
}
fn delta() -> Value {
    json!({"thread_id":"t","run_id":"r","attempt":1,"sequence":2,
        "event":{"type":"CUSTOM","name":"future","value":[false,0,null,[],{"text":"中文"}]},"item":null})
}
fn frame(name: &str, value: Value) -> String {
    format!("event: {name}\ndata: {value}\n\n")
}

#[tokio::test]
async fn desktop_overlay_custom_event_decodes_in_session_and_thread_streams() {
    let snapshot =
        json!({"revision":4,"items":[],"target":null,"virtual_cursor":null,"ttl_ms":null});
    let custom = json!({"type":"CUSTOM","name":"a13n.desktop.overlay","value":{"event":{
        "source":"a13n.overlay", "payload": snapshot
    }}});
    let mut data = delta();
    data["event"] = custom.clone();
    let session_wire = frame("delta", data.clone());
    let thread_wire = format!("event: delta\nid: 1-1\ndata: {data}\n\n");
    let fixture = server(move |request| {
        Reply::sse(if request.target.contains("/sessions/") {
            &session_wire
        } else {
            &thread_wire
        })
    })
    .await;
    let sdk = client(&fixture);
    let mut session = sdk.sessions().handle("s").stream().await.unwrap();
    let Some(SessionFrame::Delta(delta)) = session.next().await.unwrap() else {
        panic!("session delta")
    };
    let mut thread = sdk.threads().handle("t").stream().await.unwrap();
    let Some(a13n::streaming::ThreadFrame::Delta { data, .. }) = thread.next().await.unwrap()
    else {
        panic!("thread delta")
    };
    for event in [delta.ag_ui_event().unwrap(), data.ag_ui_event().unwrap()] {
        let a13n::AgUiEvent::DesktopOverlay(decoded) = event else {
            panic!("desktop overlay")
        };
        assert_eq!(serde_json::to_value(decoded).unwrap(), snapshot);
    }
}

#[tokio::test]
async fn session_snapshot_decodes_the_accepted_private_network_policy() {
    let mut payload = thread();
    let mut run = sample("RunView");
    run["options"] = json!({"configuration": {"private_network_access": "deny"}});
    payload["last_run"] = run;
    let wire = frame("thread", payload);
    let fixture = server(move |_| Reply::sse(&wire)).await;
    let mut stream = client(&fixture)
        .sessions()
        .handle("s")
        .stream()
        .await
        .unwrap();
    let Some(SessionFrame::Thread(snapshot)) = stream.next().await.unwrap() else {
        panic!("expected a thread snapshot");
    };
    let options = snapshot.last_run.unwrap().options;
    let a13n::Patch::Value(configuration) = options.configuration else {
        panic!("expected accepted run configuration");
    };
    assert_eq!(
        configuration.private_network_access,
        a13n::Patch::Value(a13n::models::PrivateNetworkAccess::Deny)
    );
}

#[tokio::test]
async fn session_schedule_and_occurrence_frames_preserve_native_payloads() {
    let schedule: Value =
        serde_json::from_str(include_str!("../fixtures/ScheduleEvent.json")).unwrap();
    let occurrence: Value =
        serde_json::from_str(include_str!("../fixtures/OccurrenceEvent.json")).unwrap();
    let body = format!(
        "{}{}",
        frame("schedule", schedule.clone()),
        frame("occurrence", occurrence.clone())
    );
    let fixture = server(move |_| Reply::sse(&body)).await;
    let sdk = client(&fixture);
    let mut reader = a13n::raw::session_stream(&sdk, "s", Default::default())
        .await
        .unwrap();
    let Some(SessionFrame::Schedule(value)) = reader.next().await.unwrap() else {
        panic!("schedule")
    };
    assert_eq!(serde_json::to_value(value).unwrap(), schedule);
    let Some(SessionFrame::Occurrence(value)) = reader.next().await.unwrap() else {
        panic!("occurrence")
    };
    assert_eq!(serde_json::to_value(value).unwrap(), occurrence);
    assert!(reader.next().await.unwrap().is_none());
}

#[tokio::test]
async fn session_occurrence_status_accepts_additive_values_and_rejects_invalid_frames() {
    use a13n::models::OccurrenceStatus;

    let occurrence: Value =
        serde_json::from_str(include_str!("../fixtures/OccurrenceEvent.json")).unwrap();
    for status in [
        Some(json!("deferred")),
        None,
        Some(json!("")),
        Some(json!(123)),
    ] {
        let mut payload = occurrence.clone();
        if let Some(value) = &status {
            payload["occurrence"]["status"] = value.clone();
        } else {
            payload["occurrence"]
                .as_object_mut()
                .unwrap()
                .remove("status");
        }
        let body = frame("occurrence", payload) + &frame("delta", delta());
        let fixture = server(move |_| Reply::sse(&body)).await;
        let sdk = client(&fixture);
        let mut reader = sdk.sessions().handle("s").stream().await.unwrap();
        let frame = reader.next().await;
        if status == Some(json!("deferred")) {
            let Ok(Some(SessionFrame::Occurrence(value))) = frame else {
                panic!("expected an occurrence frame, got {frame:?}")
            };
            assert_eq!(
                value.occurrence.status,
                OccurrenceStatus::Unknown("deferred".into())
            );
            assert!(matches!(
                reader.next().await.unwrap(),
                Some(SessionFrame::Delta(_))
            ));
        } else {
            assert!(
                matches!(frame, Err(Error::UnexpectedResponse(ref e)) if e.kind == ProtocolKind::InvalidFrame),
                "status {status:?}: expected invalid frame, got {frame:?}"
            );
        }
        assert!(reader.next().await.unwrap().is_none());
    }
}

#[tokio::test]
async fn session_frames_are_typed_snapshot_based_and_distinct_from_thread_cursors() {
    let body = format!(
        "\u{feff}: heartbeat\r\n\r\nevent: future\ndata: not JSON\n\n{}{}{}{}",
        frame("thread", thread()),
        frame("items", items()),
        frame("delta", delta()),
        frame("gap", json!({"thread_id":"t","run_id":"r"}))
    );
    let expected = delta();
    let mut fixture = server(move |_| Reply::sse(&body)).await;
    let sdk = client(&fixture);
    for _ in 0..2 {
        let mut reader = a13n::raw::session_stream(&sdk, "s /", Default::default())
            .await
            .unwrap();
        let (status, headers) = reader.response().unwrap();
        assert_eq!(status, 200);
        assert_eq!(headers["x-request-id"], "req_test");
        assert!(
            matches!(reader.next().await.unwrap(),Some(SessionFrame::Thread(state)) if state.current_run.is_none() && state.entries.is_empty())
        );
        assert!(
            matches!(reader.next().await.unwrap(),Some(SessionFrame::Items(state)) if state.first==6 && !state.complete)
        );
        let Some(SessionFrame::Delta(event)) = reader.next().await.unwrap() else {
            panic!("delta")
        };
        assert_eq!(serde_json::to_value(event).unwrap(), expected);
        assert!(
            matches!(reader.next().await.unwrap(),Some(SessionFrame::Gap(signal)) if signal.thread_id=="t")
        );
        assert!(reader.next().await.unwrap().is_none());
        assert!(reader.next().await.unwrap().is_none());
        let request = fixture.requests.recv().await.unwrap();
        assert_eq!(request.target, "/prefix/api/v1/sessions/s%20%2F/stream");
        assert!(!request.headers.contains("last-event-id"));
        assert!(request.headers.contains("authorization:"));
    }
    assert!(fixture.requests.try_recv().is_err()); // Explicit opens only; no automatic reconnect.
}

#[tokio::test]
async fn session_cancelled_read_retains_partial_utf8_and_close_is_local() {
    let body = frame("delta", delta());
    let split = body.find('中').unwrap() + 1;
    let mut fixture = server(move |_| {
        let mut reply = Reply::sse("");
        reply.chunks = vec![
            (Duration::ZERO, body.as_bytes()[..split].to_vec()),
            (
                Duration::from_millis(150),
                body.as_bytes()[split..].to_vec(),
            ),
        ];
        reply
    })
    .await;
    let sdk = client(&fixture);
    let mut reader = a13n::raw::session_stream(&sdk, "s", Default::default())
        .await
        .unwrap();
    assert!(
        tokio::time::timeout(Duration::from_millis(20), reader.next())
            .await
            .is_err()
    );
    assert!(matches!(
        reader.next().await.unwrap(),
        Some(SessionFrame::Delta(_))
    ));
    reader.close();
    assert!(reader.next().await.unwrap().is_none());
    assert_eq!(fixture.requests.recv().await.unwrap().method, "GET");
    assert!(fixture.requests.try_recv().is_err());
}

#[tokio::test]
async fn known_session_frames_require_nullable_fields_and_reject_ids_wrong_shapes_and_truncation() {
    let mut no_item = delta();
    no_item.as_object_mut().unwrap().remove("item");
    let mut no_items = items();
    no_items.as_object_mut().unwrap().remove("items");
    let mut no_current = thread();
    no_current.as_object_mut().unwrap().remove("current_run");
    let mut wrong = items();
    wrong["first"] = json!(false);
    for (body, kind) in [
        (frame("delta", no_item), ProtocolKind::InvalidFrame),
        (frame("items", no_items), ProtocolKind::InvalidFrame),
        (frame("thread", no_current), ProtocolKind::InvalidFrame),
        (frame("items", wrong), ProtocolKind::InvalidFrame),
        (
            format!("id: 1-0\n{}", frame("delta", delta())),
            ProtocolKind::InvalidFrame,
        ),
        (
            "event: items\ndata: {}".into(),
            ProtocolKind::IncompleteFrame,
        ),
    ] {
        let fixture = server(move |_| Reply::sse(&body)).await;
        let sdk = client(&fixture);
        let mut reader = a13n::raw::session_stream(&sdk, "s", Default::default())
            .await
            .unwrap();
        assert!(
            matches!(reader.next().await,Err(Error::UnexpectedResponse(ref e)) if e.kind==kind)
        );
        assert!(reader.next().await.unwrap().is_none());
    }
    let fixture = server(|_| Reply::sse("event: future\ndata: oversized\n\n")).await;
    let sdk = client(&fixture);
    let mut reader = a13n::raw::session_stream(
        &sdk,
        "s",
        SessionStreamOptions {
            max_frame_bytes: Some(8),
        },
    )
    .await
    .unwrap();
    assert!(
        matches!(reader.next().await,Err(Error::UnexpectedResponse(ref e)) if e.kind==ProtocolKind::FrameTooLarge)
    );
}

#[tokio::test]
async fn session_open_preserves_http_errors_content_type_and_parent_cancellation() {
    let fixture = server(|request| match request.target.as_str() {
        "/prefix/api/v1/sessions/denied/stream" => Reply::json(
            403,
            json!({"error":{"code":"forbidden","message":"denied","details":{}}}),
        ),
        "/prefix/api/v1/sessions/wrong/stream" => Reply::json(200, json!({})),
        _ => Reply::sse(&frame("gap", json!({"thread_id":"t","run_id":"r"}))),
    })
    .await;
    let sdk = client(&fixture);
    assert!(
        matches!(a13n::raw::session_stream(&sdk, "denied",Default::default()).await,Err(Error::Api(e)) if e.status==403)
    );
    assert!(
        matches!(a13n::raw::session_stream(&sdk, "wrong",Default::default()).await,Err(Error::UnexpectedResponse(e)) if e.kind==ProtocolKind::UnexpectedContentType)
    );
    assert!(matches!(
        a13n::raw::session_stream(
            &sdk,
            "s",
            SessionStreamOptions {
                max_frame_bytes: Some(0)
            }
        )
        .await,
        Err(Error::InvalidInput)
    ));
    let mut reader = a13n::raw::session_stream(&sdk, "s", Default::default())
        .await
        .unwrap();
    sdk.close();
    assert!(matches!(reader.next().await, Err(Error::Closed)));
}

#[tokio::test]
async fn session_nested_required_fields_and_display_bounds_stop_invalid_frames() {
    let mut missing_thread_field = thread();
    missing_thread_field["thread"]
        .as_object_mut()
        .unwrap()
        .remove("current_run_id");
    let mut missing_run_field = thread();
    missing_run_field["current_run"] = sample("RunView");
    missing_run_field["current_run"]
        .as_object_mut()
        .unwrap()
        .remove("output");
    let mut invalid = vec![
        ("thread", missing_thread_field),
        ("thread", missing_run_field),
    ];
    let mut empty_thread = thread();
    empty_thread["thread"] = json!({});
    invalid.push(("thread", empty_thread));
    let mut empty_item = items();
    empty_item["items"] = json!([{}]);
    invalid.push(("items", empty_item));
    let mut missing_input = thread();
    let mut entry = sample("EntryView");
    entry.as_object_mut().unwrap().remove("input");
    missing_input["entries"] = json!([entry]);
    invalid.push(("thread", missing_input));
    for (kind, value) in invalid {
        let body = frame(kind, value);
        let fixture = server(move |_| Reply::sse(&body)).await;
        let sdk = client(&fixture);
        let mut reader = a13n::raw::session_stream(&sdk, "s", Default::default())
            .await
            .unwrap();
        assert!(
            matches!(reader.next().await,Err(Error::UnexpectedResponse(ref error)) if error.kind==ProtocolKind::InvalidFrame),
            "invalid {kind} accepted"
        );
        assert!(reader.next().await.unwrap().is_none());
    }
}

#[tokio::test]
async fn session_full_snapshots_reuse_canonical_models_and_preserve_skill_policy_unions() {
    for policy in [
        json!({"mode":"shared","overwrite":false,"cleanup":false}),
        json!({"mode":"isolated","cache_count":0}),
    ] {
        let mut state = thread();
        let mut run = sample("RunView");
        run["options"] = json!({"overrides":{"skill_sync":policy.clone()}});
        state["current_run"] = run.clone();
        state["last_run"] = run;
        let mut snapshot = items();
        snapshot["items"] = json!([sample("Item")]);
        let body = format!("{}{}", frame("thread", state), frame("items", snapshot));
        let fixture = server(move |_| Reply::sse(&body)).await;
        let sdk = client(&fixture);
        let mut reader = a13n::raw::session_stream(&sdk, "s", Default::default())
            .await
            .unwrap();
        let Some(SessionFrame::Thread(value)) = reader.next().await.unwrap() else {
            panic!("thread")
        };
        let value = serde_json::to_value(value).unwrap();
        assert_eq!(
            value["current_run"]["options"]["overrides"]["skill_sync"],
            policy
        );
        assert_eq!(
            value["last_run"]["options"]["overrides"]["skill_sync"],
            policy
        );
        assert!(
            matches!(reader.next().await.unwrap(),Some(SessionFrame::Items(value)) if value.items.len()==1)
        );
        reader.close();
    }
}

#[tokio::test]
async fn session_default_accepts_large_native_snapshots_and_callers_can_bound_frames() {
    let mut item = sample("Item");
    item["content"] = json!({"text":"x".repeat(32_768)});
    let mut snapshot = items();
    snapshot["items"] = json!(vec![item; 40]);
    let body = frame("items", snapshot);
    assert!(body.len() > 1 << 20);
    let fixture = server(move |_| Reply::sse(&body)).await;
    let sdk = client(&fixture);
    let mut reader = a13n::raw::session_stream(&sdk, "s", Default::default())
        .await
        .unwrap();
    assert!(
        matches!(reader.next().await.unwrap(),Some(SessionFrame::Items(value)) if value.items.len()==40)
    );
    reader.close();
    let mut bounded = a13n::raw::session_stream(
        &sdk,
        "s",
        SessionStreamOptions {
            max_frame_bytes: Some(1 << 20),
        },
    )
    .await
    .unwrap();
    assert!(
        matches!(bounded.next().await,Err(Error::UnexpectedResponse(ref e)) if e.kind==ProtocolKind::FrameTooLarge)
    );
    assert!(bounded.next().await.unwrap().is_none());
}

#[tokio::test]
async fn session_desktop_wait_preserves_pending_snapshot_without_control() {
    let mut run = sample("RunView");
    run["status"] = json!("waiting");
    run["wait_reason"] = json!("desktop_control");
    run["pending"] = json!({"approvals":[{"tool_call_id":"a","tool_name":"approval","arguments":{}}],"calls":[{"tool_call_id":"c","tool_name":"call","arguments":{}}],"desktop_control_id":"desktop"});
    let mut snapshot = thread();
    snapshot["current_run"] = run;
    let body = frame("thread", snapshot.clone());
    let mut fixture = server(move |_| Reply::sse(&body)).await;
    let sdk = client(&fixture);
    let mut reader = a13n::raw::session_stream(&sdk, "s", Default::default())
        .await
        .unwrap();
    let Some(SessionFrame::Thread(value)) = reader.next().await.unwrap() else {
        panic!("thread")
    };
    assert_eq!(serde_json::to_value(&value).unwrap(), snapshot);
    let run = value.current_run.unwrap();
    assert_eq!(
        run.wait_reason,
        Some(a13n::raw::models::WaitReason::DesktopControl)
    );
    assert!(matches!(
        run.pending.as_deref(),
        Some(a13n::raw::models::Pending1::AnyOf1(p)) if p.desktop_control_id == "desktop" && p.calls[0].tool_call_id == "c" && p.approvals[0].tool_call_id == "a"
    ));
    reader.close();
    assert_eq!(fixture.requests.recv().await.unwrap().method, "GET");
    assert!(fixture.requests.try_recv().is_err());
}

#[tokio::test]
async fn app_ready_is_typed_repeatable_and_rejects_malformed_payloads_and_ids() {
    let value = json!({"thread_id":"t","run_id":"r","apps":[{
        "app_id":"app","connection_id":"con","agent_definition_id":"agent","source_run_id":"r",
        "tool_call_id":"call","tool_name":"chart","resource_uri":"ui://chart"
    }]});
    let body = frame("app_ready", value.clone()).repeat(2);
    let fixture = server(move |_| Reply::sse(&body)).await;
    let sdk = client(&fixture);
    let mut reader = a13n::raw::session_stream(&sdk, "s", Default::default())
        .await
        .unwrap();
    for _ in 0..2 {
        let Some(SessionFrame::AppReady(ready)) = reader.next().await.unwrap() else {
            panic!("missing readiness")
        };
        assert_eq!(serde_json::to_value(ready).unwrap(), value);
    }
    assert!(reader.next().await.unwrap().is_none());
    let mut invalid = vec![
        format!("id: 1-0\n{}", frame("app_ready", value.clone())),
        frame(
            "app_ready",
            json!({"thread_id":"t","run_id":"r","apps":[{}]}),
        ),
        frame(
            "app_ready",
            json!({"thread_id":"t","run_id":"r","apps":null}),
        ),
    ];
    for field in ["thread_id", "run_id", "apps"] {
        let mut missing = value.clone();
        missing.as_object_mut().unwrap().remove(field);
        invalid.push(frame("app_ready", missing));
    }
    for body in invalid {
        let fixture = server(move |_| Reply::sse(&body)).await;
        let sdk = client(&fixture);
        let mut reader = a13n::raw::session_stream(&sdk, "s", Default::default())
            .await
            .unwrap();
        assert!(matches!(
            reader.next().await,
            Err(Error::UnexpectedResponse(_))
        ));
    }
}

#[tokio::test]
async fn session_current_pending_preserves_calls_and_approvals() {
    let mut run = sample("RunView");
    run["status"] = json!("waiting");
    run["pending"] = json!({"calls":[{"tool_call_id":"c","tool_name":"call","arguments":{}}],"approvals":[{"tool_call_id":"a","tool_name":"approval","arguments":{}}]});
    let mut snapshot = thread();
    snapshot["current_run"] = run;
    let body = frame("thread", snapshot);
    let fixture = server(move |_| Reply::sse(&body)).await;
    let sdk = client(&fixture);
    let mut reader = a13n::raw::session_stream(&sdk, "s", Default::default())
        .await
        .unwrap();
    let Some(SessionFrame::Thread(value)) = reader.next().await.unwrap() else {
        panic!("thread")
    };
    assert!(
        matches!(value.current_run.unwrap().pending.as_deref(), Some(a13n::raw::models::Pending1::AnyOf0(p)) if p.calls[0].tool_call_id == "c" && p.approvals[0].tool_call_id == "a")
    );
}

#[tokio::test]
async fn session_run_finding_analysis_id_preserves_absence_null_and_value() {
    for finding in [None, Some(Value::Null), Some(json!("ana_1"))] {
        let mut state = thread();
        let mut run = sample("RunView");
        run.as_object_mut().unwrap().remove("finding_analysis_id");
        if let Some(value) = &finding {
            run["finding_analysis_id"] = value.clone();
        }
        state["current_run"] = run;
        let body = frame("thread", state);
        let fixture = server(move |_| Reply::sse(&body)).await;
        let sdk = client(&fixture);
        let mut reader = a13n::raw::session_stream(&sdk, "s", Default::default())
            .await
            .unwrap();
        let Some(SessionFrame::Thread(value)) = reader.next().await.unwrap() else {
            panic!("thread")
        };
        let run = value.current_run.unwrap();
        match &finding {
            None => assert_eq!(run.finding_analysis_id, None),
            Some(Value::Null) => assert_eq!(run.finding_analysis_id, Some(None)),
            Some(Value::String(id)) => assert_eq!(run.finding_analysis_id, Some(Some(id.clone()))),
            _ => unreachable!(),
        }
        let result = serde_json::to_value(run).unwrap();
        assert_eq!(result.get("finding_analysis_id"), finding.as_ref());
        reader.close();
    }
}

#[tokio::test]
async fn session_thread_preserves_no_environment_and_platform_groups() {
    let mut state = thread();
    let mut run = sample("RunView");
    run["options"]["environment"] = json!({"mode":"none"});
    let connection =
        json!({"connection_id":"con_fixture","tool_prefix":true,"tool_prefix_explicit":false});
    let group = json!({"description":"Recent usage","platform_groups":["usage","subscriptions","egress_credentials"]});
    run["options"]["overrides"] = json!({
        "toolsets":{"usage":{},"subscriptions":{},"egress_credentials":{}},
        "connection_tools":[connection],
        "tool_search":{"groups":{"usage":group}}
    });
    state["current_run"] = run;
    let body = frame("thread", state);
    let fixture = server(move |_| Reply::sse(&body)).await;
    let sdk = client(&fixture);
    let mut reader = a13n::raw::session_stream(&sdk, "s", Default::default())
        .await
        .unwrap();
    let Some(SessionFrame::Thread(value)) = reader.next().await.unwrap() else {
        panic!("thread")
    };
    let result = serde_json::to_value(value).unwrap();
    let options = &result["current_run"]["options"];
    assert_eq!(options["environment"], json!({"mode":"none"}));
    assert_eq!(options["overrides"]["connection_tools"][0], connection);
    assert_eq!(
        options["overrides"]["tool_search"]["groups"]["usage"],
        group
    );
    for key in ["usage", "subscriptions", "egress_credentials"] {
        assert!(
            options["overrides"]["toolsets"].get(key).is_some(),
            "missing {key}"
        );
    }
}

#[tokio::test]
async fn interactions_replace_and_clear_pending_without_dispatch() {
    let requests = json!({"thread_id":"t","requests":[
        {"request_id":"req1","thread_id":"t","server_id":"mcp","mode":"form","message":"Choose","expires_at":"2026-11-27T12:00:00Z","schema":{"type":"object"}},
        {"request_id":"req2","thread_id":"t","server_id":"mcp","mode":"url","message":"Confirm","expires_at":"2026-11-27T12:00:00Z","url":"https://example.com/confirm"}
    ]});
    let clear = json!({"thread_id":"t","requests":[]});
    let body = frame("interactions", requests) + &frame("interactions", clear);
    let mut fixture = server(move |_| Reply::sse(&body)).await;
    let sdk = client(&fixture);
    let mut reader = a13n::raw::session_stream(&sdk, "s", Default::default())
        .await
        .unwrap();
    let Some(SessionFrame::Interactions(value)) = reader.next().await.unwrap() else {
        panic!("missing interactions")
    };
    assert_eq!(value.thread_id, "t");
    assert_eq!(value.requests.len(), 2);
    let Some(SessionFrame::Interactions(value)) = reader.next().await.unwrap() else {
        panic!("missing clear")
    };
    assert!(value.requests.is_empty());
    assert!(reader.next().await.unwrap().is_none());
    assert_eq!(fixture.requests.recv().await.unwrap().method, "GET");
    assert!(fixture.requests.try_recv().is_err());
    for body in [
        frame("interactions", json!({"thread_id":"t"})),
        format!(
            "id: bad\n{}",
            frame("interactions", json!({"thread_id":"t","requests":[]}))
        ),
    ] {
        let fixture = server(move |_| Reply::sse(&body)).await;
        let sdk = client(&fixture);
        let mut reader = a13n::raw::session_stream(&sdk, "s", Default::default())
            .await
            .unwrap();
        assert!(matches!(
            reader.next().await,
            Err(Error::UnexpectedResponse(_))
        ));
    }
}

#[tokio::test]
async fn session_reassembles_citations_and_reconnects_without_a_cursor() {
    use a13n::AgUiEvent;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let assembled = json!({"type":"CUSTOM","name":"a13n.text_citations","value":{"event":{
        "message_id":"m","citations":[{"sources":[{"kind":"web","url":"https://example.invalid/"}]}]
    }}})
    .to_string();
    let (head, tail) = assembled.split_at(assembled.len() / 2);
    let patch = json!({"changes":[{"op":"update","id":"m","set":{"citations":[]}}]});
    let fragment = |index, data| {
        frame(
            "delta",
            json!({"thread_id":"t","run_id":"r","attempt":1,"sequence":index+1,
        "item":if index == 0 { Value::Null } else { patch.clone() },"event":{"type":"CUSTOM","name":"a13n.stream.fragment","value":{"id":"r:fragment","index":index,"count":2,"data":data}}}),
        )
    };
    let wire = fragment(0, head) + &fragment(1, tail);
    let snapshot = frame("thread", thread());
    let connections = AtomicUsize::new(0);
    let mut fixture = server(move |_| {
        if connections.fetch_add(1, Ordering::Relaxed) == 0 {
            Reply::sse(&wire)
        } else {
            Reply::sse(&snapshot)
        }
    })
    .await;
    let sdk = client(&fixture);
    let mut stream = sdk.sessions().handle("s").stream().await.unwrap();
    let Some(SessionFrame::Delta(delta)) = stream.next().await.unwrap() else {
        panic!("expected a reassembled delta")
    };
    assert_eq!(delta.sequence, 2);
    assert_eq!(serde_json::to_value(&delta.item).unwrap(), patch);
    let AgUiEvent::TextCitations(citations) = delta.ag_ui_event().unwrap() else {
        panic!("expected citations")
    };
    assert_eq!(citations.message_id, "m");
    assert_eq!(citations.citations.len(), 1);
    assert!(stream.next().await.unwrap().is_none());
    stream.reconnect().await.unwrap();
    assert!(matches!(
        stream.next().await.unwrap(),
        Some(SessionFrame::Thread(_))
    ));
    for _ in 0..2 {
        let request = fixture.requests.recv().await.unwrap();
        assert!(request.target.ends_with("/sessions/s/stream"));
        assert!(request.header("last-event-id").is_none());
    }
}

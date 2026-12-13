mod common;
use a13n::{Client, Error, Patch, models};
use common::{Reply, client, sample, server};
use futures_util::{StreamExt, pin_mut};
use serde_json::{Value, json};
use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

#[tokio::test]
async fn paginates_empty_pages_and_stops_at_repeated_cursor() {
    let mut fixture = server(|request| {
        let body = if request.target.contains("cursor=second") {
            json!({"items":[],"next_cursor":"second"})
        } else if request.target.contains("cursor=first") {
            let mut agent = sample("Agent");
            agent["id"] = json!("agent");
            json!({"items":[agent],"next_cursor":"second"})
        } else {
            json!({"items":[],"next_cursor":"first"})
        };
        Reply::json(200, body)
    })
    .await;
    let sdk = client(&fixture);
    let stream = sdk.agents().list_all();
    pin_mut!(stream);
    assert_eq!(stream.next().await.unwrap().unwrap().id, "agent");
    assert!(
        matches!(stream.next().await,Some(Err(Error::UnexpectedResponse(error))) if error.kind==a13n::ProtocolKind::RepeatedCursor)
    );
    assert!(stream.next().await.is_none());
    for _ in 0..3 {
        fixture.requests.recv().await.unwrap();
    }
    assert!(fixture.requests.try_recv().is_err());
}

#[tokio::test]
async fn keyed_post_retries_with_same_key_and_same_payload() {
    let attempt = AtomicUsize::new(0);
    let mut fixture = server(move |_| {
        if attempt.fetch_add(1, Ordering::Relaxed) == 0 {
            return Reply::json(503, json!({"message":"proxy"}));
        }
        let mut receipt = sample("Submitted");
        receipt["thread"]["id"] = json!("thread");
        receipt["entry"]["thread_id"] = json!("thread");
        receipt["entry"]["id"] = json!("entry");
        Reply::json(201, receipt)
    })
    .await;
    let sdk = client(&fixture);
    sdk.agents()
        .handle("agent")
        .submit("retry me")
        .idempotency_key("once")
        .timeout(Duration::from_secs(2))
        .await
        .unwrap();
    let first = fixture.requests.recv().await.unwrap();
    let second = fixture.requests.recv().await.unwrap();
    assert_eq!(first.header("idempotency-key").unwrap(), "once");
    assert_eq!(second.header("idempotency-key").unwrap(), "once");
    assert_eq!(first.body, second.body);
}

#[tokio::test]
async fn ambiguous_write_retains_key_and_status_and_cas_is_never_retried() {
    let mut fixture = server(|_| Reply::json(503, json!({"detail":"proxy"}))).await;
    let sdk = Client::builder(&fixture.url)
        .max_retries(0)
        .build()
        .unwrap();
    match sdk
        .agents()
        .handle("agt")
        .submit("persist")
        .idempotency_key("write-key")
        .await
    {
        Err(Error::UnknownOutcome {
            idempotency_key,
            http_status,
            ..
        }) => {
            assert_eq!(idempotency_key, "write-key");
            assert_eq!(http_status, Some(503));
        }
        _ => panic!("expected ambiguous write"),
    }
    let expected = "\"agent:8\"";
    let sdk = client(&fixture);
    let result = sdk
        .agents()
        .handle("agent")
        .update(models::AgentUpdate::default())
        .if_match(expected)
        .await;
    assert!(matches!(result,Err(Error::Api(error)) if error.status==503));
    fixture.requests.recv().await.unwrap();
    let update = fixture.requests.recv().await.unwrap();
    assert_eq!(update.header("if-match").unwrap(), expected);
    assert!(fixture.requests.try_recv().is_err());
}

#[tokio::test]
async fn nullable_patches_and_parent_etags() {
    let mut fixture = server(|_| {
        let mut agent = sample("Agent");
        agent["id"] = json!("agent");
        agent["version"] = json!(9);
        Reply::json(200, agent)
    })
    .await;
    let sdk = client(&fixture);
    let update = models::AgentUpdate {
        description: Patch::Null,
        name: Some("new".into()),
        ..Default::default()
    };
    let model = sdk
        .agents()
        .handle("agent")
        .update(update)
        .if_match("\"agent:8\"")
        .await
        .unwrap();
    let request = fixture.requests.recv().await.unwrap();
    assert_eq!(request.json(), json!({"description":null,"name":"new"}));
    assert_eq!(model.etag(), "\"agent:9\"");
    let mut file = sample("MemoryFile");
    file["id"] = json!("file_id");
    file["path"] = json!("notes/a.md");
    file["version"] = json!(7);
    let file: models::MemoryFile = serde_json::from_value(file).unwrap();
    assert_eq!(file.etag(), "\"file_id:7\"");
    let absent: models::AgentUpdate = serde_json::from_value(json!({"description":null})).unwrap();
    assert_eq!(absent.name, None);
    assert_eq!(absent.description, Patch::Null);
    assert!(matches!(
        sdk.agents()
            .handle("agent")
            .update(Default::default())
            .await,
        Err(Error::MissingParameter("If-Match"))
    ));
    assert!(fixture.requests.try_recv().is_err());
}

#[tokio::test]
async fn login_scopes_only_the_derived_client_and_redacts_secret_debug() {
    let mut fixture = server(|request| {
        if request.target.ends_with("/login") {
            let mut reply = Reply::json(
                200,
                json!({"csrf_token":"csrf-secret","principal_id":"person"}),
            );
            reply
                .headers
                .push_str("Set-Cookie: session=cookie-secret; Path=/; HttpOnly\r\n");
            reply
        } else {
            Reply::json(200, sample("Agent"))
        }
    })
    .await;
    let login = Client::login_session(&fixture.url, "local@example.invalid", "private-password")
        .await
        .unwrap();
    let scoped = login.with_workspace("workspace").unwrap();
    scoped
        .agents()
        .handle("agent")
        .update(Default::default())
        .if_match("\"agent:1\"")
        .await
        .unwrap();
    login.agents().handle("agent").get().await.unwrap();
    let auth = fixture.requests.recv().await.unwrap();
    assert_eq!(auth.json()["password"], "private-password");
    let scoped = fixture.requests.recv().await.unwrap();
    assert_eq!(scoped.header("cookie").unwrap(), "session=cookie-secret");
    assert_eq!(scoped.header("x-csrf-token").unwrap(), "csrf-secret");
    assert_eq!(scoped.header("x-workspace-id").unwrap(), "workspace");
    let original = fixture.requests.recv().await.unwrap();
    assert!(original.header("x-workspace-id").is_none());
    assert_eq!(original.header("cookie").unwrap(), "session=cookie-secret");
    let input = models::LoginInput::new("local@example.invalid".into(), "private-password".into());
    assert!(!format!("{input:?}").contains("private-password"));
    assert_eq!(
        serde_json::to_value(input).unwrap()["password"],
        "private-password"
    );
    assert!(matches!(
        Client::new(&fixture.url, "api-key")
            .unwrap()
            .with_workspace("workspace"),
        Err(Error::WorkspaceRequiresLogin)
    ));
}

#[tokio::test]
async fn asset_upload_keys_only_the_upload_and_registers_its_returned_id() {
    let attempt = AtomicUsize::new(0);
    let mut fixture = server(move |request| {
        if request.target.ends_with("/uploads") {
            if attempt.fetch_add(1, Ordering::Relaxed) == 0 {
                return Reply::json(503, json!({"message":"unavailable"}));
            }
            let mut upload = sample("Upload");
            upload["upload_id"] = json!("upload_id");
            Reply::json(200, upload)
        } else {
            Reply::json(201, sample("Asset"))
        }
    })
    .await;
    let sdk = client(&fixture);
    let asset = sdk
        .assets()
        .upload(b"example".to_vec())
        .filename("note.TXT")
        .idempotency_key("intent")
        .await
        .unwrap();
    let first = fixture.requests.recv().await.unwrap();
    let upload = fixture.requests.recv().await.unwrap();
    let register = fixture.requests.recv().await.unwrap();
    assert_eq!(first.header("idempotency-key"), Some("intent:upload"));
    assert_eq!(upload.header("idempotency-key"), Some("intent:upload"));
    assert_eq!(first.header("content-type"), upload.header("content-type"));
    assert_eq!(first.body, upload.body);
    assert!(String::from_utf8_lossy(&upload.body).contains("text/plain"));
    assert!(register.header("idempotency-key").is_none());
    assert_eq!(
        register.json(),
        json!({"upload_id":"upload_id","name":"note.TXT"})
    );
    assert_eq!(
        serde_json::to_value(a13n::Input::parts([&asset])).unwrap()["content"][0]["asset_id"],
        json!(asset.id)
    );
}

#[test]
fn webhook_validates_exact_bytes_time_and_key_rotation() {
    use a13n::webhooks::{Event, WebhookError, unwrap};
    use base64::{Engine, engine::general_purpose::STANDARD};
    use reqwest::header::{HeaderMap, HeaderValue};
    use std::time::{SystemTime, UNIX_EPOCH};
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let body=br#"{"id":"delivery","type":"schedule.updated","workspace_id":"workspace","occurred_at":"2026-11-01T00:00:00Z","schedule":{"id":"schedule","agent_id":"agent","session_id":null,"name":"Example","state":"active","pause_reason":null,"version":2}}"#;
    let mut signed = format!("delivery.{timestamp}.").into_bytes();
    signed.extend_from_slice(body);
    let secret = b"an offline test key";
    let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, secret);
    let mut headers = HeaderMap::new();
    headers.insert("webhook-id", HeaderValue::from_static("delivery"));
    headers.insert("webhook-timestamp", timestamp.to_string().parse().unwrap());
    headers.insert(
        "webhook-signature",
        format!(
            "v1,AAAA v1,{}",
            STANDARD.encode(ring::hmac::sign(&key, &signed))
        )
        .parse()
        .unwrap(),
    );
    let secret = format!("whsec_{}", STANDARD.encode(secret));
    let event = unwrap(body, &headers, &secret, Duration::from_secs(300)).unwrap();
    assert_eq!(event.delivery_id, "delivery");
    assert!(matches!(event.event,Event::Schedule(schedule) if schedule.version==2));
    let changed = body.iter().copied().chain(*b" ").collect::<Vec<_>>();
    assert_eq!(
        unwrap(&changed, &headers, &secret, Duration::from_secs(300)).unwrap_err(),
        WebhookError::InvalidSignature
    );
    headers.insert("webhook-timestamp", "1".parse().unwrap());
    assert_eq!(
        unwrap(body, &headers, &secret, Duration::from_secs(300)).unwrap_err(),
        WebhookError::OutsideTolerance
    );
}

#[tokio::test]
async fn a_later_authorization_rejection_does_not_erase_an_ambiguous_attempt() {
    let attempts = AtomicUsize::new(0);
    let mut fixture = server(move |_| {
        if attempts.fetch_add(1, Ordering::Relaxed) == 0 {
            let mut reply = Reply::json(200, json!({}));
            reply.disconnect = true;
            return reply;
        }
        Reply::json(403, json!({"error":{"code":"forbidden","message":"Forbidden","details":{},"request_id":null}}))
    }).await;
    let sdk = client(&fixture);
    assert!(
        matches!(sdk.agents().handle("agent").submit("one intent").idempotency_key("ambiguous-write").await,
        Err(Error::UnknownOutcome { idempotency_key, http_status: Some(403), cause, .. })
            if idempotency_key == "ambiguous-write" && matches!(cause.as_ref(), Error::Api(error) if error.status == 403))
    );
    for _ in 0..2 {
        assert_eq!(
            fixture
                .requests
                .recv()
                .await
                .unwrap()
                .header("idempotency-key"),
            Some("ambiguous-write")
        );
    }
    assert!(fixture.requests.try_recv().is_err());
}

#[tokio::test]
async fn page_stream_yields_empty_pages_and_keeps_the_continuation() {
    let mut fixture = server(|request| {
        if request.target.contains("cursor=second") {
            Reply::json(200, json!({"items":[], "next_cursor":null}))
        } else {
            Reply::json(200, json!({"items":[], "next_cursor":"second"}))
        }
    })
    .await;
    let sdk = client(&fixture);
    let stream = sdk.agents().list().pages();
    pin_mut!(stream);
    let first = stream.next().await.unwrap().unwrap();
    assert!(first.items.is_empty());
    assert_eq!(first.next_cursor.as_deref(), Some("second"));
    fixture.requests.recv().await.unwrap();
    assert!(
        fixture.requests.try_recv().is_err(),
        "no request before the next poll"
    );
    assert!(stream.next().await.unwrap().unwrap().next_cursor.is_none());
    assert!(
        fixture
            .requests
            .recv()
            .await
            .unwrap()
            .target
            .contains("cursor=second")
    );
    assert!(stream.next().await.is_none());
}

#[tokio::test]
async fn bounded_error_body_still_keeps_http_metadata_and_unconfirmed_mutation() {
    let mut fixture = server(|_| {
        let mut reply = Reply::bytes(409, "text/html", "gateway-body".repeat(100).into_bytes());
        reply
            .headers
            .push_str("Retry-After: 3\r\nX-Gateway: upstream\r\n");
        reply
    })
    .await;
    let sdk = Client::builder(&fixture.url)
        .response_limit(96)
        .no_retries()
        .build()
        .unwrap();
    let error = sdk.agents().handle("agent").get().await.unwrap_err();
    let Error::Api(error) = error else {
        panic!("expected HTTP error with metadata")
    };
    assert_eq!(error.status, 409);
    assert_eq!(error.code, "http_error");
    assert_eq!(error.message, "Service request failed");
    assert_eq!(error.request_id.as_deref(), Some("req_test"));
    assert_eq!(error.retry_after.as_deref(), Some("3"));
    assert_eq!(error.headers["x-gateway"], "upstream");
    assert!(!format!("{error:?}").contains("upstream"));
    let error = sdk
        .agents()
        .handle("agent")
        .submit("readback required")
        .idempotency_key("keep-key")
        .await
        .err()
        .unwrap();
    assert!(
        matches!(error, Error::UnknownOutcome { http_status: Some(409), cause, .. }
        if matches!(cause.as_ref(), Error::Api(error) if error.headers["x-gateway"] == "upstream"))
    );
    for _ in 0..2 {
        fixture.requests.recv().await.unwrap();
    }
    assert!(fixture.requests.try_recv().is_err());
}

#[tokio::test]
async fn bearer_overrides_keep_request_identity_separate_at_the_proxy_path() {
    let mut fixture = server(|_| Reply::json(200, sample("Agent"))).await;
    let base = fixture.url.replace("/prefix", "/a13n");
    let original = Client::builder(&base)
        .connect_timeout(Duration::from_secs(2))
        .timeout(Duration::from_secs(5))
        .bearer("first".into())
        .build()
        .unwrap();
    let second = original.with_bearer("second").unwrap();
    for (client, expected) in [(&original, "first"), (&second, "second")] {
        client.agents().handle("agent").get().await.unwrap();
        let request = fixture.requests.recv().await.unwrap();
        assert_eq!(request.target, "/a13n/api/v1/agents/agent");
        assert_eq!(
            request.header("authorization").unwrap().split_once(' '),
            Some(("bearer", expected))
        );
        assert!(request.header("x-workspace-id").is_none());
    }
    let session = Client::builder(&base)
        .session(Default::default(), || None)
        .build()
        .unwrap();
    assert!(session.with_bearer("not-a-session").is_err());
    assert!(matches!(
        Client::builder(base)
            .workspace("ws")
            .bearer("key".into())
            .build(),
        Err(Error::WorkspaceRequiresLogin)
    ));
    original.close();
    assert!(matches!(
        second.agents().handle("agent").get().await,
        Err(Error::Closed)
    ));
}

#[tokio::test]
async fn typed_wire_receipts_preserve_resource_ids_and_http_evidence() {
    let mut fixture = server(|request| {
        if request.target.ends_with("/resume") {
            let mut run = sample("RunView");
            run["id"] = json!("successor");
            run["thread_id"] = json!("thread");
            Reply::json(201, run)
        } else {
            let mut receipt = sample("Submitted");
            receipt["entry"]["id"] = json!("entry");
            receipt["entry"]["thread_id"] = json!("thread");
            receipt["thread"]["id"] = json!("thread");
            receipt["run"] = Value::Null;
            Reply::json(201, receipt)
        }
    })
    .await;
    let sdk = client(&fixture);
    let payload = models::MessagePayload::new(vec![models::Part::Text(Box::new(
        models::TextPart::new("hello".into(), models::text_part::Type::Text),
    ))]);
    let creation = sdk
        .threads()
        .create(models::NewThread::new("agent".into(), payload.clone()))
        .idempotency_key("create")
        .send_receipt()
        .await
        .unwrap();
    let submission = sdk
        .threads()
        .handle("thread")
        .inbox()
        .create(models::Message::new("agent".into(), payload.clone()))
        .idempotency_key("submit")
        .send_receipt()
        .await
        .unwrap();
    let fork = sdk
        .runs()
        .handle("predecessor")
        .fork(models::Fork::new("agent".into(), payload))
        .idempotency_key("fork")
        .send_receipt()
        .await
        .unwrap();
    for receipt in [creation, submission, fork] {
        let _: &models::Submitted = &receipt.value;
        assert_eq!(receipt.value.thread.id, "thread");
        assert_eq!(receipt.value.entry.id, "entry");
        assert!(receipt.value.run.is_none());
        assert_eq!(receipt.etag(), Some("\"v1\""));
        assert_eq!(receipt.request_id.as_deref(), Some("req_test"));
    }
    let next = sdk
        .runs()
        .handle("predecessor")
        .resume_request(models::Resume::default())
        .send_receipt()
        .await
        .unwrap();
    assert_eq!(next.value.id, "successor");
    assert_eq!(next.etag(), Some("\"v1\""));
    for _ in 0..4 {
        fixture.requests.recv().await.unwrap();
    }
    assert!(fixture.requests.try_recv().is_err());
}

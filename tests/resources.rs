#![cfg(feature = "raw")]
mod common;
use a13n::{raw::models, raw::resources::*, *};
use common::*;
use serde_json::json;
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
#[tokio::test]
async fn explicit_bindings_cas_headers_and_nullable_bodies() {
    let mut server = server(|_| Reply::json(200, sample("Agent"))).await;
    let client = client(&server);
    let resource = a13n::raw::resources(&client).agents().at("agent /+中");
    assert!(server.requests.try_recv().is_err());
    let body = models::AgentUpdate {
        description: a13n::Patch::Null,
        labels: Some([("team".into(), "dev".into())].into()),
        ..Default::default()
    };
    assert!(matches!(
        resource.update(&body, AgentUpdateOptions::default()).await,
        Err(Error::InvalidInput)
    ));
    assert!(server.requests.try_recv().is_err());
    let response = resource
        .update(
            &body,
            AgentUpdateOptions {
                if_match: "\"v1\"".into(),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(response.etag(), Some("\"v1\""));
    assert_eq!(response.request_id(), Some("req_test"));
    let request = server.requests.recv().await.unwrap();
    assert_eq!(request.method, "PATCH");
    assert_eq!(
        request.target,
        "/prefix/api/v1/agents/agent%20%2F+%E4%B8%AD"
    );
    assert!(request.headers.contains("if-match: \"v1\""));
    assert_eq!(
        request.json(),
        json!({"description":null,"labels":{"team":"dev"}})
    );
    for bad in ["", ".", ".."] {
        assert!(matches!(
            a13n::raw::resources(&client)
                .workspaces()
                .at(bad)
                .get()
                .await,
            Err(Error::InvalidInput)
        ));
    }
    client.close();
    assert!(matches!(
        resource.get(Default::default()).await,
        Err(Error::Closed)
    ));
}
#[tokio::test]
async fn paging_is_lazy_owned_repeated_query_and_loop_checked() {
    let mut server=server(|request|Reply::json(200,json!({"items":[],"next_cursor":if request.target.contains("cursor=later") {json!(null)}else{json!("later")}}))).await;
    let client = client(&server);
    let mut original = AgentsListOptions {
        label: Some(vec!["team:中文".into(), "enabled:true".into()]),
        q: Some("a b".into()),
        limit: Some(2),
        ..Default::default()
    };
    let mut pages = a13n::raw::resources(&client)
        .agents()
        .pages(original.clone());
    original.q = Some("changed".into());
    assert!(server.requests.try_recv().is_err());
    assert_eq!(pages.next().await.unwrap().unwrap().etag(), Some("\"v1\""));
    assert!(pages.next().await.unwrap().is_some());
    assert!(pages.next().await.unwrap().is_none());
    for cursor in [None, Some("later")] {
        let request = server.requests.recv().await.unwrap();
        let url = reqwest::Url::parse(&format!("http://localhost{}", request.target)).unwrap();
        let query: Vec<_> = url.query_pairs().collect();
        assert!(query.contains(&("q".into(), "a b".into())));
        assert_eq!(query.iter().filter(|(key, _)| key == "label").count(), 2);
        assert_eq!(
            query
                .iter()
                .find(|(key, _)| key == "cursor")
                .map(|(_, v)| v.as_ref()),
            cursor
        );
    }
    let looping = server_loop().await;
    let client = common::client(&looping);
    let mut pages = a13n::raw::resources(&client)
        .workspaces()
        .pages(Default::default());
    pages.next().await.unwrap();
    assert!(matches!(
        pages.next().await,
        Err(Error::UnexpectedResponse(_))
    ));
    assert!(pages.next().await.unwrap().is_none());
}
async fn server_loop() -> Server {
    server(|_| Reply::json(200, json!({"items":[],"next_cursor":"same"}))).await
}
#[tokio::test]
async fn structured_failures_bounds_no_retry_and_redirect_policy() {
    for status in [403, 409, 412, 429, 503] {
        let mut server=server(move |_|{let mut reply=Reply::json(status,json!({"error":{"code":"precondition_failed","message":"Changed","details":{"version":2},"request_id":"req_body"}}));reply.headers.push_str("Retry-After: 5\r\n");reply}).await;
        let client = client(&server);
        let Error::Api(error) = a13n::raw::resources(&client)
            .workspaces()
            .at("w")
            .get()
            .await
            .unwrap_err()
        else {
            panic!("api error")
        };
        assert_eq!(error.status, status);
        assert_eq!(error.request_id.as_deref(), Some("req_body"));
        assert_eq!(error.retry_after.as_deref(), Some("5"));
        assert_eq!(error.details["version"], 2);
        assert_eq!(error.headers["etag"], "\"v1\"");
        server.requests.recv().await.unwrap();
        assert!(server.requests.try_recv().is_err());
    }
    for body in [b"malformed".to_vec(), vec![b'x'; 1025]] {
        let server = server(move |_| Reply::bytes(200, "application/json", body.clone())).await;
        let client = Client::builder(&server.url)
            .response_limit(1024)
            .build()
            .unwrap();
        assert!(matches!(
            a13n::raw::resources(&client)
                .workspaces()
                .at("w")
                .get()
                .await,
            Err(Error::UnexpectedResponse(_))
        ));
    }
    let mut server = server(|_| {
        let mut reply = Reply::json(200, json!({}));
        reply.disconnect = true;
        reply
    })
    .await;
    let client = client(&server);
    assert!(matches!(
        a13n::raw::resources(&client)
            .threads()
            .create(
                &models::NewThread::new("a".into(), a13n::raw::text_input("hi")),
                ThreadsCreateOptions {
                    idempotency_key: "same".into(),
                    ..Default::default()
                }
            )
            .await,
        Err(Error::Connection(_))
    ));
    server.requests.recv().await.unwrap();
    assert!(server.requests.try_recv().is_err());
    let mut callback = common::server(|_| {
        let mut reply = Reply::bytes(303, "text/plain", Vec::new());
        reply
            .headers
            .push_str("Location: https://example.invalid/finish\r\n");
        reply
    })
    .await;
    let client = common::client(&callback);
    let response = a13n::raw::resources(&client)
        .connections()
        .callback()
        .get(ConnectionsCallbackGetOptions {
            state: "state".into(),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(response.status, 303);
    assert_eq!(
        response.headers["location"],
        "https://example.invalid/finish"
    );
    callback.requests.recv().await.unwrap();
    assert!(callback.requests.try_recv().is_err());
}
#[tokio::test]
async fn explicit_workspace_header_replaces_session_default_once_and_unscoped_stays_clean() {
    let mut server = server(|request| {
        if request.target.contains("/agents/") {
            Reply::json(200, sample("Agent"))
        } else {
            Reply::json(200, sample("Workspace"))
        }
    })
    .await;
    let client = Client::builder(&server.url)
        .session(Default::default(), || None)
        .workspace("workspace_A")
        .build()
        .unwrap();
    a13n::raw::resources(&client)
        .agents()
        .at("a")
        .get(AgentGetOptions {
            x_workspace_id: Some("workspace_B".into()),
        })
        .await
        .unwrap();
    a13n::raw::resources(&client)
        .agents()
        .at("a")
        .get(Default::default())
        .await
        .unwrap();
    a13n::raw::resources(&client)
        .workspaces()
        .at("w")
        .get()
        .await
        .unwrap();
    let scope = |headers: &str| -> Vec<String> {
        headers
            .lines()
            .filter(|line| line.starts_with("x-workspace-id:"))
            .map(str::to_owned)
            .collect()
    };
    let explicit = server.requests.recv().await.unwrap();
    assert_eq!(scope(&explicit.headers), ["x-workspace-id: workspace_b"]);
    let default = server.requests.recv().await.unwrap();
    assert_eq!(scope(&default.headers), ["x-workspace-id: workspace_a"]);
    let unscoped = server.requests.recv().await.unwrap();
    assert!(scope(&unscoped.headers).is_empty());
}

#[tokio::test]
async fn session_uses_current_csrf_and_shared_cookie_jar() {
    let mut server = server(|_| Reply::json(200, sample("Workspace"))).await;
    let jar = Arc::new(reqwest::cookie::Jar::default());
    jar.add_cookie_str(
        "session=valid; Path=/",
        &reqwest::Url::parse(&server.url).unwrap(),
    );
    let csrf = Arc::new(Mutex::new("first".to_string()));
    let current = csrf.clone();
    let client = Client::builder(&server.url)
        .session(jar.clone(), move || Some(current.lock().unwrap().clone()))
        .http_builder(reqwest::Client::builder().no_proxy())
        .build()
        .unwrap();
    let workspace = a13n::raw::resources(&client).workspaces().at("w");
    workspace.get().await.unwrap();
    let request = server.requests.recv().await.unwrap();
    assert!(request.headers.contains("cookie: session=valid"));
    assert!(!request.headers.contains("x-csrf-token"));
    assert!(!request.headers.contains("authorization"));
    for token in ["first", "second"] {
        *csrf.lock().unwrap() = token.into();
        workspace
            .update(
                &models::WorkspaceUpdate::default(),
                WorkspaceUpdateOptions {
                    if_match: "v1".into(),
                },
            )
            .await
            .unwrap();
        assert!(
            server
                .requests
                .recv()
                .await
                .unwrap()
                .headers
                .contains(&format!("x-csrf-token: {token}"))
        );
    }
    *csrf.lock().unwrap() = "advanced".into();
    client
        .execute(async |api| {
            a13n::raw::apis::tenancy_api::update_workspace(
                api,
                "w",
                models::WorkspaceUpdate::default(),
                Some("v1"),
            )
            .await
        })
        .await
        .unwrap();
    assert!(
        server
            .requests
            .recv()
            .await
            .unwrap()
            .headers
            .contains("x-csrf-token: advanced")
    );
    assert!(
        Client::builder(&server.url)
            .bearer(Secret::new("token"))
            .session(jar, || None)
            .build()
            .is_err()
    );
}
#[tokio::test]
async fn streaming_download_and_owned_uploads_preserve_mime_and_shutdown() {
    let mut server = server(|request| {
        if request.target.ends_with("/uploads") {
            Reply::json(200, sample("Upload"))
        } else if request.method == "PUT" {
            Reply::json(200, sample("Workspace"))
        } else {
            let mut reply = Reply::bytes(200, "application/octet-stream", vec![1; 300000]);
            reply.chunks.push((Duration::from_secs(30), vec![2]));
            reply
        }
    })
    .await;
    let client = client(&server);
    let workspace = a13n::raw::resources(&client).workspaces().at("w");
    let file = UploadFile {
        name: "upload.bin".into(),
        content_type: "application/octet-stream".into(),
        body: vec![7; 300000].into(),
    };
    a13n::raw::resources(&client)
        .uploads()
        .create(
            file,
            UploadsCreateOptions {
                idempotency_key: "upload".into(),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let request = server.requests.recv().await.unwrap();
    assert!(request.headers.contains("multipart/form-data"));
    assert!(
        request
            .body
            .windows(300000)
            .any(|b| b.iter().all(|&v| v == 7))
    );
    assert!(
        request
            .body
            .windows(b"filename=\"upload.bin\"".len())
            .any(|b| b == b"filename=\"upload.bin\"")
    );
    workspace
        .icon()
        .replace(
            vec![137, 80, 78, 71].into(),
            IconReplaceOptions {
                if_match: "v1".into(),
                content_type: "image/png".into(),
            },
        )
        .await
        .unwrap();
    let request = server.requests.recv().await.unwrap();
    assert!(request.headers.contains("content-type: image/png"));
    assert_eq!(request.body, [137, 80, 78, 71]);
    assert!(matches!(
        workspace
            .icon()
            .replace(
                vec![1].into(),
                IconReplaceOptions {
                    if_match: "v1".into(),
                    content_type: "text/plain".into()
                }
            )
            .await,
        Err(Error::InvalidInput)
    ));
    let mut response = tokio::time::timeout(
        Duration::from_secs(1),
        a13n::raw::resources(&client)
            .assets()
            .at("a")
            .content()
            .get(Default::default()),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(response.status, 200);
    let mut received = 0;
    while received < 300000 {
        received += response.chunk().await.unwrap().unwrap().len();
    }
    client.close();
    assert!(matches!(response.chunk().await, Err(Error::Closed)));
}
#[tokio::test]
async fn low_level_thread_create_preserves_imported_native_message_order_without_readback_history()
{
    let history = json!([
        {"kind":"request", "parts":[{"part_kind":"user-prompt", "content":"First"}],
         "metadata":{"imported_from":"other-app"}},
        {"kind":"response", "parts":[{"part_kind":"text", "content":"Second"}]}
    ]);
    let receipt = sample("Submitted");
    let mut server = server(move |_| Reply::json(201, receipt.clone())).await;
    let client = client(&server);
    let mut body = models::NewThread::new("agent".into(), a13n::raw::text_input("Continue"));
    body.message_history = Some(serde_json::from_value(history.clone()).unwrap());
    let response = a13n::raw::resources(&client)
        .threads()
        .create(
            &body,
            ThreadsCreateOptions {
                idempotency_key: "import-one".into(),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(response.status.as_u16(), 201);
    assert!(
        serde_json::to_value(&response.data.thread)
            .unwrap()
            .get("message_history")
            .is_none()
    );
    let sent = server.requests.recv().await.unwrap();
    assert_eq!(sent.json()["message_history"], history);
    assert_eq!(
        sent.json()["message_history"][0]["metadata"]["imported_from"],
        "other-app"
    );
}

#[tokio::test]
async fn submitted_uses_canonical_scope_and_queued_entry_has_no_run() {
    let mut receipt = sample("Submitted");
    receipt["thread"]["workspace_id"] = json!("ws_canonical");
    receipt["thread"]["id"] = json!("thread_canonical");
    receipt["entry"]["id"] = json!("entry_canonical");
    receipt["entry"]["thread_id"] = json!("thread_canonical");
    receipt["run"] = serde_json::Value::Null;
    let mut server = server(move |request| {
        if request.method == "POST" {
            Reply::json(200, receipt.clone())
        } else {
            Reply::json(200, sample("ThreadDetail"))
        }
    })
    .await;
    let client = client(&server);
    let body = models::NewThread::new("agent".into(), a13n::raw::text_input("hi"));
    let raw = a13n::raw::resources(&client)
        .threads()
        .create(
            &body,
            ThreadsCreateOptions {
                idempotency_key: "request".into(),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(raw.data.run.is_none());
    assert_eq!(raw.status, 200);
    client
        .threads()
        .handle(&raw.data.thread.id)
        .get()
        .await
        .unwrap();
    server.requests.recv().await.unwrap();
    assert_eq!(
        server.requests.recv().await.unwrap().target,
        "/prefix/api/v1/threads/thread_canonical"
    );
}
#[tokio::test]
async fn waits_use_exact_identity_and_cancel_requests_and_sleeps() {
    let count = Arc::new(AtomicUsize::new(0));
    let calls = count.clone();
    let mut server = server(move |request| {
        let n = calls.fetch_add(1, Ordering::SeqCst);
        if request.target.contains("/runs/") {
            let mut run = sample("RunView");
            run["id"] = json!("exact");
            run["status"] = json!(if n == 0 { "running" } else { "waiting" });
            Reply::json(200, run)
        } else {
            let mut entry = sample("EntryView");
            entry["id"] = json!("e");
            entry["thread_id"] = json!("t");
            entry["status"] = json!(if n == 2 { "assigned" } else { "consumed" });
            Reply::json(200, entry)
        }
    })
    .await;
    let client = client(&server);
    let result = client.runs().handle("exact").result().await.unwrap();
    assert_eq!(result.status, models::RunStatus::Waiting);
    let result = client
        .threads()
        .handle("t")
        .inbox()
        .handle("e")
        .get()
        .await
        .unwrap();
    assert_eq!(result.status, models::EntryStatus::Assigned);
    for _ in 0..2 {
        assert!(
            server
                .requests
                .recv()
                .await
                .unwrap()
                .target
                .ends_with("/runs/exact?view=detailed")
        );
    }
    assert!(
        server
            .requests
            .recv()
            .await
            .unwrap()
            .target
            .ends_with("/inbox/e?view=detailed")
    );
    let mut hung = common::server(|_| {
        let mut reply = Reply::json(200, sample("RunView"));
        reply.delay = Duration::from_secs(30);
        reply
    })
    .await;
    let client = Arc::new(common::client(&hung));
    let caller = client.clone();
    let pending = tokio::spawn(async move { caller.runs().handle("r").result().await.map(|_| ()) });
    hung.requests.recv().await.unwrap();
    client.close();
    assert!(matches!(pending.await.unwrap(), Err(Error::Closed)));
    let sleeping = common::server(|_| {
        let mut run = sample("RunView");
        run["id"] = json!("r");
        run["status"] = json!("running");
        Reply::json(200, run)
    })
    .await;
    let client = common::client(&sleeping);
    let run = client.runs().handle("r");
    assert!(
        tokio::time::timeout(Duration::from_millis(30), run.result())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn model_provider_oauth_and_discovery_share_scoped_transport_and_faithful_status_bodies() {
    let mut fixture = server(|request| {
        if request.target.ends_with("/authorize") {
            let mut body = sample("AuthorizationStart");
            body["method"] = json!("manual_callback");
            return Reply::json(200, body);
        }
        if request.target.ends_with("/models") {
            return Reply::json(200, json!([{"slug":"model","display_name":"Model"}]));
        }
        if request.method == "DELETE" {
            return Reply::json(
                200,
                json!({"local_tokens_cleared":true,"revocation_confirmed":null}),
            );
        }
        Reply::json(200, sample("AuthorizationStatus"))
    })
    .await;
    let sdk = Client::builder(&fixture.url)
        .session(Arc::new(reqwest::cookie::Jar::default()), || {
            Some("csrf".into())
        })
        .workspace("session-ws")
        .build()
        .unwrap();
    let provider = a13n::raw::resources(&sdk).model_providers().at("p /中");
    let status = provider
        .authorization()
        .get(Default::default())
        .await
        .unwrap();
    assert_eq!(status.status.as_u16(), 200);
    assert_eq!(status.request_id(), Some("req_test"));
    provider
        .authorize(
            &models::ProviderAuthorizationRequest {
                new_registration: Some(false),
            },
            Default::default(),
        )
        .await
        .unwrap();
    provider
        .authorization()
        .callback(
            &models::AuthorizationCallback::new(
                "attempt".into(),
                "https://callback.example/?code=sensitive".into(),
            ),
            ModelProviderAuthorizationCallbackOptions {
                x_workspace_id: Some("explicit-ws".into()),
            },
        )
        .await
        .unwrap();
    let disconnect = provider
        .authorization()
        .delete(Default::default())
        .await
        .unwrap();
    assert_eq!(disconnect.data.revocation_confirmed, Some(None));
    provider.models().get(Default::default()).await.unwrap();
    for (method, suffix, scope) in [
        ("GET", "/authorization", "session-ws"),
        ("POST", "/authorize", "session-ws"),
        ("POST", "/authorization/callback", "explicit-ws"),
        ("DELETE", "/authorization", "session-ws"),
        ("GET", "/models", "session-ws"),
    ] {
        let request = fixture.requests.recv().await.unwrap();
        assert_eq!(request.method, method);
        assert_eq!(
            request.target,
            format!("/prefix/api/v1/model-providers/p%20%2F%E4%B8%AD{suffix}")
        );
        assert!(
            request
                .headers
                .contains(&format!("x-workspace-id: {scope}"))
        );
        assert_eq!(
            request.headers.contains("x-csrf-token: csrf"),
            method != "GET"
        );
        if suffix == "/authorize" {
            assert_eq!(request.json(), json!({"new_registration":false}));
        }
        if suffix == "/authorization/callback" {
            assert_eq!(
                request.json(),
                json!({"attempt_id":"attempt","callback_url":"https://callback.example/?code=sensitive"})
            );
        }
    }
    let key = client(&fixture);
    a13n::raw::resources(&key)
        .model_providers()
        .at("p")
        .authorization()
        .get(Default::default())
        .await
        .unwrap();
    assert!(
        !fixture
            .requests
            .recv()
            .await
            .unwrap()
            .headers
            .contains("x-workspace-id:")
    );
    assert!(fixture.requests.try_recv().is_err());
}

#![cfg(feature = "raw")]
//! Service contract wire regression; no live Service required.
mod common;
use a13n::{raw::models, raw::resources::OrganizationAppPluginReplaceOptions};
use common::{Reply, client, server};
use serde_json::json;

#[tokio::test]
async fn app_plugins_get_put_preserves_false_and_if_match() {
    let mut fixture = server(|_| {
        Reply::json(
            200,
            json!({"id":"org_1","version":2,"permissions":[],"items":[]}),
        )
    })
    .await;
    let sdk = client(&fixture);
    let collection = a13n::raw::resources(&sdk)
        .organizations()
        .at("org_1")
        .app_plugins();
    let result = collection.list().await.unwrap();
    assert_eq!(result.data.version, 2);
    collection
        .at("app_1")
        .replace(
            &models::AppUpdate::new(false),
            OrganizationAppPluginReplaceOptions {
                if_match: "\"org_1:1\"".into(),
            },
        )
        .await
        .unwrap();
    let first = fixture.requests.recv().await.unwrap();
    let second = fixture.requests.recv().await.unwrap();
    assert_eq!(
        (first.method.as_str(), first.target.as_str()),
        ("GET", "/prefix/api/v1/organizations/org_1/app-plugins")
    );
    assert_eq!(
        (second.method.as_str(), second.target.as_str()),
        (
            "PUT",
            "/prefix/api/v1/organizations/org_1/app-plugins/app_1"
        )
    );
    assert!(
        second
            .headers
            .to_ascii_lowercase()
            .contains("if-match: \"org_1:1\"")
    );
    assert_eq!(second.json(), json!({"enabled":false}));
}

#[test]
fn cloudflare_create_uuid_serializes_as_a_string_and_redacts_secret() {
    let request_id = uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap();
    let request = models::DeploymentCreate::new(
        "0123456789abcdef0123456789abcdef".into(),
        "test-secret".into(),
        "example".into(),
        request_id,
    );
    let value = serde_json::to_value(&request).unwrap();
    assert_eq!(value["request_id"], "00000000-0000-4000-8000-000000000001");
    assert_eq!(value["api_token"], "test-secret");
    assert!(!format!("{request:?}").contains("test-secret"));
    let decoded: models::DeploymentCreate = serde_json::from_value(value).unwrap();
    assert_eq!(decoded.request_id, request_id);
}

#[test]
fn cloudflare_deployment_cleanup_is_a_typed_map_on_the_wire() {
    let value = json!({
        "account_id": "0123456789abcdef0123456789abcdef",
        "attempts": 0,
        "cancel_requested": false,
        "created_at": "2026-09-26T00:00:00Z",
        "due_at": "2026-09-26T00:00:00Z",
        "envd_update_available": false,
        "envd_version": null,
        "gateway_revision": 1,
        "in_flight": false,
        "max_attempts": 3,
        "target_envd_version": null,
        "target_fingerprint": "fingerprint",
        "target_gateway_revision": 1,
        "updated_at": "2026-09-26T00:00:00Z",
        "upgrade_target": null,
        "worker_update_available": false,
        "cleanup": {"worker": "removed", "route": "pending"},
        "endpoint": null,
        "error": null,
        "id": "dep_one",
        "name": "example",
        "operation": "deploy",
        "provider_id": null,
        "source_image": "image",
        "stage": "complete",
        "status": "ready",
        "version": 3,
        "worker_name": "worker"
    });
    let deployment: models::Deployment = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(deployment.cleanup.len(), 2);
    assert_eq!(serde_json::to_value(&deployment).unwrap(), value);
    let mut invalid = value;
    invalid["cleanup"]["worker"] = json!("unexpected");
    let future: models::Deployment = serde_json::from_value(invalid.clone()).unwrap();
    assert!(
        matches!(&future.cleanup["worker"], models::DeploymentCleanupStatus::Unknown(value) if value == "unexpected")
    );
    assert_eq!(serde_json::to_value(future).unwrap(), invalid);
}

#[tokio::test]
async fn session_usage_selectors_and_typed_page_round_trip() {
    use a13n::raw::resources::UsageSessionsListOptions;
    let mut fixture = server(|_| Reply::json(200, json!({
        "items": [{"session_id":"ses_123", "title":null,
            "usage":{"requests":2,"input_tokens":12,"output_tokens":4,"cache_read_tokens":0,"cache_hit_rate":null,"cost":null,"unpriced_requests":1},
            "runs":{"runs":3,"average_duration_seconds":null}}], "next_cursor":"later"
    }))).await;
    let sdk = client(&fixture);
    let response = a13n::raw::resources(&sdk)
        .usage()
        .sessions()
        .list(UsageSessionsListOptions {
            start: "2026-01-01T00:00:00+00:00".parse().unwrap(),
            end: "2026-01-02T00:00:00+00:00".parse().unwrap(),
            agent_id: "agt_123".into(),
            limit: Some(7),
            cursor: Some("next +/".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(response.data.items[0].session_id, "ses_123");
    assert_eq!(response.data.items[0].usage.input_tokens, 12);
    assert_eq!(response.data.next_cursor.as_deref(), Some("later"));
    let request = fixture.requests.recv().await.unwrap();
    let url = url::Url::parse(&format!("https://example.test{}", request.target)).unwrap();
    let query: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
    assert_eq!(url.path(), "/prefix/api/v1/usage/sessions");
    assert_eq!(query.get("agent_id").map(String::as_str), Some("agt_123"));
    assert_eq!(query.get("cursor").map(String::as_str), Some("next +/"));
    assert_eq!(query.get("limit").map(String::as_str), Some("7"));
}

#[tokio::test]
async fn scoped_password_reset_and_trace_decimal_filters_preserve_wire_values() {
    use a13n::raw::resources::TracesSearchListOptions;
    let mut fixture = server(|request| {
        if request.target.contains("password-reset") {
            Reply::json(200, json!({"email_queued":false,"reset_url":null}))
        } else {
            Reply::json(200, json!({"items":[],"next_cursor":null,"total":0,"collected_at":"2026-01-01T00:00:00Z"}))
        }
    }).await;
    let sdk = client(&fixture);
    let reset = a13n::raw::resources(&sdk)
        .organizations()
        .at("org /1")
        .members()
        .at("user /2")
        .password_reset()
        .await
        .unwrap();
    assert!(!reset.data.email_queued);
    let timestamp = chrono::DateTime::parse_from_rfc3339("2026-01-01T00:00:00Z").unwrap();
    let options = TracesSearchListOptions {
        started_after: timestamp,
        started_before: timestamp,
        min_duration_seconds: Some("0".into()),
        max_duration_seconds: Some("10.25".into()),
        min_cost_usd: Some("0.000000000000001".into()),
        max_cost_usd: Some("1".into()),
        ..Default::default()
    };
    a13n::raw::resources(&sdk)
        .traces()
        .search()
        .list(options)
        .await
        .unwrap();
    let first = fixture.requests.recv().await.unwrap();
    let second = fixture.requests.recv().await.unwrap();
    assert_eq!(first.method, "POST");
    assert_eq!(
        first.target,
        "/prefix/api/v1/organizations/org%20%2F1/members/user%20%2F2/password-reset"
    );
    let url = reqwest::Url::parse(&format!("https://example.test{}", second.target)).unwrap();
    let query: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
    for (key, expected) in [
        ("min_duration_seconds", "0"),
        ("max_duration_seconds", "10.25"),
        ("min_cost_usd", "0.000000000000001"),
        ("max_cost_usd", "1"),
    ] {
        assert_eq!(query.get(key).map(String::as_str), Some(expected));
    }
}

#[tokio::test]
async fn validation_details_and_skill_policy_error_remain_structured_and_redacted() {
    let fixture = server(|request| {
        let (status, code, details) = if request.target.ends_with("/policy") {
            (422, "invalid_skill_policy", json!({"reason":"unknown_skill"}))
        } else {
            (400, "invalid_argument", json!({"fields":[{"field":"body.name","reason":"string_too_short"}],"other":"private"}))
        };
        Reply::json(status, json!({"error":{"code":code,"message":"Request rejected","details":details,"request_id":"req_1"}}))
    }).await;
    let sdk = client(&fixture);
    let mut errors = Vec::new();
    for id in ["validation", "policy"] {
        let error = sdk.agents().handle(id).get().await.unwrap_err();
        assert!(!error.to_string().contains("private"));
        assert!(!format!("{error:?}").contains("private"));
        let a13n::Error::Api(error) = error else {
            panic!("expected Service error")
        };
        assert_eq!(error.request_id.as_deref(), Some("req_1"));
        errors.push(error);
    }
    assert_eq!(errors[0].status, 400);
    assert_eq!(errors[0].code, "invalid_argument");
    assert_eq!(errors[0].details["other"], "private");
    assert_eq!(
        errors[0].field_issues().collect::<Vec<_>>(),
        [("body.name", "string_too_short")]
    );
    assert_eq!(errors[1].status, 422);
    assert_eq!(errors[1].reason.as_deref(), Some("unknown_skill"));
    let code = serde_json::from_value::<models::ErrorCode>(json!(errors[1].code)).unwrap();
    assert_eq!(code, models::ErrorCode::InvalidSkillPolicy);
}

#[tokio::test]
async fn catalog_reads_use_only_the_login_session_workspace_header() {
    use a13n::raw::apis::providers_api;
    let mut fixture = server(|request| {
        if request.target.contains("provider-types") {
            Reply::json(200, json!({"items":[]}))
        } else {
            Reply::json(200, common::sample("ModelCatalogPage"))
        }
    })
    .await;
    let bearer = client(&fixture);
    let session = a13n::Client::builder(&fixture.url)
        .session(Default::default(), || Some("csrf".into()))
        .workspace("selection")
        .build()
        .unwrap();
    for (sdk, workspace) in [(&bearer, None), (&session, Some("selection"))] {
        sdk.providers()
            .types()
            .handle("model")
            .list()
            .await
            .unwrap();
        sdk.models().catalog().list().limit(1).await.unwrap();
        for _ in 0..2 {
            let request = fixture.requests.recv().await.unwrap();
            assert_eq!(request.header("x-workspace-id"), workspace);
            assert!(request.header("x-csrf-token").is_none());
        }
    }
    session
        .execute(async |config| providers_api::list_provider_types(config, "model", None).await)
        .await
        .unwrap();
    assert_eq!(
        fixture
            .requests
            .recv()
            .await
            .unwrap()
            .header("x-workspace-id"),
        Some("selection")
    );
    assert!(
        bearer
            .execute(async |config| providers_api::list_provider_types(
                config,
                "model",
                Some("conflict")
            )
            .await)
            .await
            .is_err()
    );
    assert!(fixture.requests.try_recv().is_err());
}

#[tokio::test]
async fn device_auth_remains_separate_on_owned_and_raw_requests() {
    use a13n::raw::apis::client_environments_api;
    let mut fixture = server(|request| {
        if request.target.ends_with("/claim") {
            Reply::json(200, common::sample("ClaimResult"))
        } else {
            Reply::json(200, common::sample("Pairing"))
        }
    })
    .await;
    let public = a13n::Client::public(&fixture.url).unwrap();
    let claim = models::DeviceClaim::new("/workspace".into(), "device".into(), "Test".into());
    let recognition = models::Recognition::new("device".into(), "environment".into());
    public
        .environments()
        .clients()
        .pairings()
        .handle("pairing")
        .claim("own-device", claim.clone())
        .await
        .unwrap();
    public
        .execute(async |configuration| {
            client_environments_api::recognize_client_pairing(
                configuration,
                "pairing",
                recognition,
                "raw-device",
            )
            .await
        })
        .await
        .unwrap();
    for token in ["bearer own-device", "bearer raw-device"] {
        let request = fixture.requests.recv().await.unwrap();
        assert_eq!(request.header("x-a13n-device-credential"), Some(token));
        for header in ["authorization", "cookie", "x-csrf-token", "x-workspace-id"] {
            assert!(request.header(header).is_none(), "unexpected {header}");
        }
    }
    let session = a13n::Client::builder(&fixture.url)
        .session(Default::default(), || Some("csrf".into()))
        .workspace("workspace")
        .build()
        .unwrap();
    assert!(matches!(
        session
            .environments()
            .clients()
            .pairings()
            .handle("pairing")
            .claim("device-token", claim)
            .await,
        Err(a13n::Error::DeviceCredentialRequiresPublicClient)
    ));
    assert!(fixture.requests.try_recv().is_err());
}

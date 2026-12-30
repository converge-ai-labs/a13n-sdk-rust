//! Service contract wire regression; no live Service required.
use crate::common::{self, Reply, client, sample, server};
use a13n::{raw::models, raw::resources::OrganizationAppPluginReplaceOptions};
use serde_json::json;

#[test]
fn device_metrics_decode_wide_integers_and_preserve_presence() {
    let body = include_str!("../fixtures/DeviceMetricsWideCounters.json");
    let Ok(models::ResponseQueryDeviceMetrics::AnyOf1(local)) = serde_json::from_str(body) else {
        panic!("expected a typed local device metrics response");
    };
    let sample = local.observation.sample.unwrap().unwrap();
    let cgroup = sample.cgroup_v2.unwrap().unwrap();
    let connections = sample.connections.unwrap().unwrap();
    assert_eq!(sample.sequence, u64::MAX);
    assert_eq!(cgroup.cpu_usage_usec, Some(Some(u64::MAX)));
    assert_eq!(cgroup.memory_current_bytes, Some(Some(4 * 1024_u64.pow(3))));
    assert_eq!(connections.tcp_states.unwrap()["established"], u64::MAX);
    assert_eq!(sample.system.logical_cpu_count, Some(Some(u32::MAX)));
    assert_eq!(sample.system.memory_available_bytes, Some(None));
    assert_eq!(sample.system.memory_cache_bytes, None);
}

#[test]
fn non_metrics_schema_ranges_also_survive_decoding() {
    let browse: models::Browse = serde_json::from_value(json!({
        "action": "list", "environment_id": "env_fixture", "path": ".", "offset": i64::MAX
    }))
    .unwrap();
    assert_eq!(browse.offset, Some(i64::MAX));
    let vm: models::VmIsolation = serde_json::from_value(json!({
        "backend": "boxlite", "cpus": 1, "image": "example", "memory_mib": u32::MAX, "mode": "vm"
    }))
    .unwrap();
    assert_eq!(vm.memory_mib, u32::MAX);
    let lifecycle: models::SessionLifecyclePolicy = serde_json::from_value(json!({
        "idle_timeout_ms": u64::MAX, "max_lifetime_ms": u64::MAX
    }))
    .unwrap();
    assert_eq!(lifecycle.idle_timeout_ms, u64::MAX);
    assert_eq!(lifecycle.max_lifetime_ms, Some(Some(u64::MAX)));
}

#[test]
fn directory_continuation_offset_can_feed_the_next_browse_request() {
    let offset = i64::from(i32::MAX) + 1;
    let page: models::Directory = serde_json::from_value(json!({
        "binding": "fixture", "entries": [], "next_offset": offset
    }))
    .unwrap();
    let mut next = models::Browse::new(
        models::browse::Action::List,
        "env_fixture".into(),
        ".".into(),
    );
    next.offset = page.next_offset;
    assert_eq!(serde_json::to_value(next).unwrap()["offset"], json!(offset));
}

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

#[test]
fn budget_amount_preserves_wire_number_or_decimal_and_patch_presence() {
    use a13n::Patch;
    use models::{BudgetCreate, BudgetLimitAmount, BudgetUpdate};
    let empty = BudgetUpdate::default();
    assert_eq!(serde_json::to_value(&empty).unwrap(), json!({}));
    assert_eq!(empty.warning_percent, Patch::Omit);
    assert_eq!(empty.reset_day, Patch::Omit);
    for amount in [json!(10), json!(25.5), json!("10.50")] {
        let limit: BudgetLimitAmount = serde_json::from_value(amount.clone()).unwrap();
        assert_eq!(serde_json::to_value(&limit).unwrap(), amount);
        let create = BudgetCreate::new(
            limit,
            models::BudgetMetric::Usd,
            models::BudgetMode::Notify,
            models::BudgetPeriod::Month,
            models::BudgetScope::Workspace,
        );
        let create_wire = serde_json::to_value(&create).unwrap();
        assert_eq!(create_wire["limit_amount"], amount);
        assert_eq!(
            serde_json::from_value::<BudgetCreate>(create_wire).unwrap(),
            create
        );
        let patch = json!({"limit_amount": amount,"enabled":false,"reset_hour":0,"reset_day":null,"warning_percent":80});
        let model: BudgetUpdate = serde_json::from_value(patch.clone()).unwrap();
        assert_eq!(model.reset_day, Patch::Null);
        assert_eq!(model.warning_percent, Patch::Value(80));
        assert_eq!(serde_json::to_value(model).unwrap(), patch);
    }
    let swapped = json!({"reset_day":1,"warning_percent":null});
    let patch: BudgetUpdate = serde_json::from_value(swapped.clone()).unwrap();
    assert_eq!(patch.reset_day, Patch::Value(1));
    assert_eq!(patch.warning_percent, Patch::Null);
    assert_eq!(serde_json::to_value(patch).unwrap(), swapped);
    for field in [
        "enabled",
        "limit_amount",
        "mode",
        "period",
        "reset_hour",
        "timezone",
    ] {
        assert!(
            serde_json::from_value::<BudgetUpdate>(json!({field:null})).is_err(),
            "{field}"
        );
    }
}

#[test]
fn budget_create_only_accepts_non_null_default_overrides() {
    let minimal = json!({"scope":"workspace", "period":"day", "metric":"usd",
        "limit_amount":"25.50", "mode":"block"});
    let create: models::BudgetCreate = serde_json::from_value(minimal.clone()).unwrap();
    assert_eq!(serde_json::to_value(create).unwrap(), minimal);
    let mut explicit = minimal.clone();
    for (field, value) in [
        ("enabled", json!(false)),
        ("reset_hour", json!(0)),
        ("timezone", json!("UTC")),
    ] {
        explicit[field] = value;
        let mut invalid = minimal.clone();
        invalid[field] = json!(null);
        assert!(
            serde_json::from_value::<models::BudgetCreate>(invalid).is_err(),
            "{field}"
        );
    }
    let create: models::BudgetCreate = serde_json::from_value(explicit.clone()).unwrap();
    assert_eq!(serde_json::to_value(create).unwrap(), explicit);
}

#[test]
fn budget_reads_bigint_counters() {
    let count = 2_147_483_648_i64;
    let timestamp = "2026-12-16T12:00:00Z";
    let wire = json!({"id":"bgt_fixture", "organization_id":"org_fixture",
        "workspace_id":"ws_fixture", "scope":"workspace", "agent_id":null, "principal_id":null,
        "target_name":"Workspace", "target_active":true, "period":"day", "timezone":"UTC",
        "reset_day":null, "reset_hour":0, "metric":"usd", "limit_amount":"25.50",
        "spent_amount":"0", "progress_percent":0., "requests":count, "unpriced_requests":count,
        "mode":"notify", "enabled":true, "state":"normal", "blocking":false,
        "warning_percent":null, "period_start":timestamp, "period_end":timestamp,
        "effective_start":timestamp, "as_of":timestamp, "last_reset_at":null,
        "created_at":timestamp, "created_by_id":"usr_fixture", "updated_at":timestamp,
        "updated_by_id":"usr_fixture", "version":1});
    let budget: models::Budget = serde_json::from_value(wire).unwrap();
    assert_eq!((budget.requests, budget.unpriced_requests), (count, count));
    let encoded = serde_json::to_value(budget).unwrap();
    assert_eq!(encoded["requests"], count);
    assert_eq!(encoded["unpriced_requests"], count);
}

#[test]
fn tool_prefix_wire_shapes_and_platform_groups_are_typed() {
    use models::{
        ConnectionSelection, ConnectorConfig, DiscoverySource, McpConfig, PlatformGroup,
        ToolSearchGroup,
    };
    for value in [json!("github"), json!(true), json!(false), json!(null)] {
        let mcp = serde_json::from_value::<McpConfig>(
            json!({"url":"https://example.invalid/mcp","tool_prefix":value}),
        );
        let connector = serde_json::from_value::<ConnectorConfig>(
            json!({"app":"github","actions":[],"tool_prefix":value}),
        );
        if value.is_null() {
            assert!(mcp.is_err() && connector.is_err());
        } else {
            assert_eq!(
                serde_json::to_value(mcp.unwrap()).unwrap()["tool_prefix"],
                value
            );
            assert_eq!(
                serde_json::to_value(connector.unwrap()).unwrap()["tool_prefix"],
                value
            );
        }
        let selection: ConnectionSelection = serde_json::from_value(json!({
            "connection_id":"con_fixture","tool_prefix":value,"tool_prefix_explicit":false
        }))
        .unwrap();
        assert_eq!(selection.tool_prefix_explicit, Some(false));
        let output = serde_json::to_value(selection).unwrap();
        assert_eq!(output.get("tool_prefix"), Some(&value));
        assert_eq!(output["tool_prefix_explicit"], false);
        let source = serde_json::from_value::<DiscoverySource>(json!({
            "kind":"connections","id":"con_fixture","display_name":"GitHub","description":"test",
            "group_name":"github","fallback_group_name":"conn-fallback","default_tool_prefix":value
        }));
        if value == true {
            assert!(source.is_err());
        } else {
            let source = source.unwrap();
            assert_eq!(source.fallback_group_name.as_deref(), Some("conn-fallback"));
            let output = serde_json::to_value(source).unwrap();
            assert_eq!(output.get("default_tool_prefix"), Some(&value));
            assert_eq!(output["fallback_group_name"], "conn-fallback");
        }
    }
    let mcp: McpConfig =
        serde_json::from_value(json!({"url":"https://example.invalid/mcp"})).unwrap();
    assert!(
        serde_json::to_value(mcp)
            .unwrap()
            .get("tool_prefix")
            .is_none()
    );
    let flags = json!({"connection_id":"con_fixture","tool_prefix_explicit":null});
    let selection = serde_json::from_value::<ConnectionSelection>(flags).unwrap();
    assert_eq!(selection.tool_prefix_explicit, None);
    let raw: serde_json::Value =
        serde_json::from_str(include_str!("../../contract/openapi.json")).unwrap();
    let groups = &raw["components"]["schemas"]["PlatformGroup"]["enum"];
    let decoded = serde_json::from_value::<ToolSearchGroup>(
        json!({"description":"Platform","platform_groups":groups}),
    )
    .unwrap();
    assert_eq!(decoded.platform_groups.len(), 13);
    assert!(
        decoded
            .platform_groups
            .contains(&PlatformGroup::EgressCredentials)
    );
    assert_eq!(
        serde_json::to_value(decoded).unwrap()["platform_groups"],
        *groups
    );
    let empty: ToolSearchGroup = serde_json::from_value(json!({"description":"Platform"})).unwrap();
    assert!(empty.platform_groups.is_empty());
    assert!(
        serde_json::from_value::<ToolSearchGroup>(
            json!({"description":"Platform","platform_groups":null})
        )
        .is_err()
    );
}

#[test]
fn audio_input_policy_and_lifecycle_kinds_round_trip() {
    let wire = json!({"audio_input":{"max_audio_bytes":4294967296_u64}});
    let model: models::HarnessModelCharacteristics = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(
        model
            .audio_input
            .as_ref()
            .unwrap()
            .max_audio_bytes
            .unwrap()
            .get(),
        4294967296
    );
    assert_eq!(serde_json::to_value(model).unwrap(), wire);
    for invalid in [
        json!(null),
        json!({"max_audio_bytes":null}),
        json!({"max_audio_bytes":0}),
    ] {
        assert!(
            serde_json::from_value::<models::HarnessModelCharacteristics>(
                json!({"audio_input":invalid})
            )
            .is_err()
        );
    }
    for (wire, kind) in [
        ("budget.warning", models::LifecycleKind::BudgetWarning),
        ("budget.exceeded", models::LifecycleKind::BudgetExceeded),
    ] {
        assert_eq!(
            serde_json::from_value::<models::LifecycleKind>(json!(wire)).unwrap(),
            kind
        );
        assert_eq!(serde_json::to_value(kind).unwrap(), wire);
    }
}

#[tokio::test]
async fn budget_conflict_details_remain_intact() {
    let details =
        json!({"kind":"budget","reason":"budget_exceeded","resets_at":"2027-01-01T00:00:00Z"});
    let fixture_details = details.clone();
    let fixture = server(move |_| Reply::json(409, json!({"error":{
        "code":"conflict","message":"Budget exceeded","details":fixture_details,"request_id":null
    }}))).await;
    let Err(a13n::Error::Api(err)) = client(&fixture).budgets().list().await else {
        panic!("budget conflict")
    };
    assert_eq!(err.status, 409);
    assert_eq!(err.details, details);
}

const WEBHOOK_DELIVERY: &str = "dlv_fixture";

fn unwrap_signed(
    body: &serde_json::Value,
) -> Result<a13n::webhooks::WebhookEvent, a13n::webhooks::WebhookError> {
    use a13n::webhooks;
    use base64::{Engine, engine::general_purpose::STANDARD};
    use reqwest::header::HeaderMap;
    use ring::hmac;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let secret = b"signed-webhook-test-fixture";
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret);
    let body = body.to_string();
    let tag = hmac::sign(
        &key,
        format!("{WEBHOOK_DELIVERY}.{stamp}.{body}").as_bytes(),
    );
    let mut headers = HeaderMap::new();
    headers.insert("webhook-id", WEBHOOK_DELIVERY.parse().unwrap());
    headers.insert("webhook-timestamp", stamp.to_string().parse().unwrap());
    headers.insert(
        "webhook-signature",
        format!("v1,{}", STANDARD.encode(tag)).parse().unwrap(),
    );
    webhooks::unwrap(
        body.as_bytes(),
        &headers,
        &format!("whsec_{}", STANDARD.encode(secret)),
        Duration::from_secs(60),
    )
}

fn webhook_envelope(kind: &str) -> serde_json::Value {
    json!({"id": WEBHOOK_DELIVERY, "type": kind,
        "occurred_at": "2026-12-16T12:00:00Z", "workspace_id": "ws_fixture"})
}

#[test]
fn verifies_warning_and_exceeded_budget_alerts() {
    use a13n::webhooks::{self, BudgetAlertKind, Event};

    for (kind, threshold, alert_kind) in [
        ("warning", 80, BudgetAlertKind::Warning),
        ("exceeded", 100, BudgetAlertKind::Exceeded),
    ] {
        let body = json!({
            "id": WEBHOOK_DELIVERY, "type": format!("budget.{kind}"),
            "occurred_at": "2026-12-16T12:00:00Z", "workspace_id": "ws_fixture",
            "budget": {"id": "bgt_fixture", "scope": "workspace", "agent_id": null,
                "principal_id": null, "metric": "usd", "mode": "notify", "period": "month",
                "timezone": "UTC", "reset_day": null, "reset_hour": 0},
            "alert": {"id": "bal_fixture", "kind": kind, "threshold_percent": threshold,
                "period_start": "2026-12-01T00:00:00Z", "period_end": "2027-01-01T00:00:00Z",
                "limit_amount": "10.00", "observed_amount": "10.50", "unpriced_requests": 0},
        });
        let event = unwrap_signed(&body).unwrap();
        assert_eq!(event.kind, format!("budget.{kind}"));
        let Event::Budget { budget, alert } = event.event else {
            panic!("expected a typed budget alert")
        };
        assert_eq!(budget.scope, models::BudgetScope::Workspace);
        assert_eq!(alert.kind, alert_kind);
        assert_eq!(alert.threshold_percent, threshold);
        assert_eq!(alert.observed_amount, "10.50");
        for key in ["agent_id", "principal_id", "reset_day"] {
            let mut missing = body.clone();
            missing["budget"].as_object_mut().unwrap().remove(key);
            assert!(
                matches!(
                    unwrap_signed(&missing),
                    Err(webhooks::WebhookError::InvalidPayload)
                ),
                "{key}"
            );
        }
    }
}

#[test]
fn signed_schedule_occurrence_webhooks_use_the_service_family_and_require_its_payload() {
    use a13n::webhooks::{Event, WebhookError};

    let sample: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/OccurrenceEvent.json")).unwrap();
    for status in ["submitted", "completed"] {
        let kind = format!("schedule_occurrence.{status}");
        let mut body = webhook_envelope(&kind);
        assert_eq!(
            unwrap_signed(&body).unwrap_err(),
            WebhookError::InvalidPayload
        );
        body["occurrence"] = json!({"status": status});
        assert_eq!(
            unwrap_signed(&body).unwrap_err(),
            WebhookError::InvalidPayload
        );
        body["occurrence"] = sample["occurrence"].clone();
        body["occurrence"]["status"] = json!(status);
        let event = unwrap_signed(&body).unwrap();
        assert_eq!(event.kind, kind);
        let Event::Occurrence(payload) = event.event else {
            panic!("expected a typed schedule occurrence");
        };
        assert_eq!(serde_json::to_value(payload).unwrap(), body["occurrence"]);
    }
}

#[test]
fn signed_future_webhooks_preserve_payloads_with_reused_field_names() {
    use a13n::webhooks::Event;

    for kind in ["budget.forecast", "future.changed", "occurrence.submitted"] {
        let mut unknown = webhook_envelope(kind);
        unknown["budget"] = json!("future-budget-reference");
        unknown["alert"] = json!({"forecast_hours": 6});
        unknown["run"] = json!("future-run-reference");
        unknown["attempt"] = json!(4);
        unknown["schedule"] = json!(["future-schedule"]);
        unknown["occurrence"] = json!({"future": true});
        assert!(
            matches!(unwrap_signed(&unknown).unwrap().event, Event::Unknown(body) if body == unknown),
            "{kind}"
        );
    }
}

#[test]
fn signed_run_webhooks_require_an_attempt_only_for_run_attempt_events() {
    use a13n::webhooks::{Event, WebhookError};

    let mut body = webhook_envelope("run.accepted");
    body["run"] = json!({"id": "run_fixture", "session_id": null, "thread_id": "th_fixture",
        "agent_id": "agt_fixture", "agent_revision_id": "agr_fixture", "status": "accepted",
        "trigger": {"kind": "entry"}, "wait_reason": null, "failure": null, "schedule_origin": null});
    body["attempt"] = serde_json::Value::Null;
    assert!(matches!(
        unwrap_signed(&body).unwrap().event,
        Event::Run { attempt: None, .. }
    ));
    body["type"] = json!("run_attempt.leased");
    body["run"]["status"] = json!("running");
    assert_eq!(
        unwrap_signed(&body).unwrap_err(),
        WebhookError::InvalidPayload
    );
    body["attempt"] = json!({"id": "att_fixture", "number": 1, "status": "leased",
        "start_reason": null, "yield_reason": null, "failure": null});
    assert!(
        matches!(unwrap_signed(&body).unwrap().event, Event::RunAttempt { run, attempt }
            if run.status == models::RunStatus::Running && attempt.number == 1)
    );
}

#[tokio::test]
async fn secret_stores_lifecycle_uses_workspace_routes_and_required_etags() {
    let fixture = server(|request| {
        let mut store = sample("SecretStore");
        store["id"] = json!("store");
        match (request.method.as_str(), request.target.as_str()) {
            ("GET", "/prefix/api/v1/secret-store-types") => {
                Reply::json(200, json!([sample("SecretStoreType")]))
            }
            ("GET", "/prefix/api/v1/secret-stores?limit=20") => {
                Reply::json(200, json!({"items": [store], "next_cursor": null}))
            }
            ("POST", "/prefix/api/v1/secret-stores") => {
                assert_eq!(request.json(), json!({"name":"fixtures", "type":"test"}));
                Reply::json(201, store)
            }
            ("GET", "/prefix/api/v1/secret-stores/store") => Reply::json(200, store),
            ("PATCH", "/prefix/api/v1/secret-stores/store") => {
                assert_eq!(request.header("if-match"), Some("\"v1\""));
                assert_eq!(request.json(), json!({"enabled": false}));
                store["enabled"] = json!(false);
                Reply::json(200, store)
            }
            ("POST", "/prefix/api/v1/secret-stores/store/test") => {
                Reply::bytes(204, "application/json", Vec::new())
            }
            ("DELETE", "/prefix/api/v1/secret-stores/store") => {
                assert_eq!(request.header("if-match"), Some("\"v1\""));
                Reply::bytes(204, "application/json", Vec::new())
            }
            _ => Reply::json(404, json!({})),
        }
    })
    .await;
    let stores = client(&fixture).secret_stores();
    assert_eq!(stores.list_types().await.unwrap()[0].r#type, "test");
    assert_eq!(stores.list().limit(20).await.unwrap().items[0].id, "store");
    let created = stores
        .create(models::SecretStoreCreate::new(
            "fixtures".into(),
            "test".into(),
        ))
        .await
        .unwrap();
    let store = stores.handle(created.id);
    let current = store.get().send_raw().await.unwrap();
    let etag = current.etag().unwrap();
    let update = models::SecretStoreUpdate {
        enabled: Some(false),
        ..Default::default()
    };
    assert!(!store.update(update).if_match(etag).await.unwrap().enabled);
    store.test().await.unwrap();
    store.delete().if_match(etag).await.unwrap();
}

#[tokio::test]
async fn egress_credential_create_rotate_and_refresh_use_typed_sources() {
    use models::credential::Source;

    let mut fixture = server(|request| {
        let mut result = sample("Credential");
        result["secret_store_id"] = json!(null);
        match (request.method.as_str(), request.target.as_str()) {
            ("POST", "/prefix/api/v1/egress-credentials") => Reply::json(201, result),
            ("PUT", "/prefix/api/v1/egress-credentials/cred/value")
            | ("POST", "/prefix/api/v1/egress-credentials/cred/refresh") => {
                result["secret_store_id"] = json!("sstore_00000000000000000000000000000000");
                result["source"] = json!("external");
                Reply::json(202, result)
            }
            _ => Reply::json(404, json!({})),
        }
    })
    .await;
    let creds = client(&fixture).environments().egress_credentials();
    let mut create =
        models::CredentialCreate::new(vec!["example.test".into()], Some("fixture".into()));
    create.value = Some("inline-fixture".into());
    assert!(!format!("{create:?}").contains("inline-fixture"));
    let created = creds.create(create).await.unwrap();
    assert_eq!(created.source, Source::Inline);
    assert_eq!(created.secret_store_id, None);
    assert_eq!(
        fixture.requests.try_recv().unwrap().json(),
        json!({
            "name":"fixture", "allowed_hosts":["example.test"], "value":"inline-fixture"
        })
    );

    let store_id = "sstore_00000000000000000000000000000000";
    let reference = models::ExternalSecretRef::new("external-fixture".into(), store_id.into());
    let mut rotation = models::CredentialRotation::new();
    rotation.secret_ref = Some(Box::new(reference));
    assert!(!format!("{rotation:?}").contains("external-fixture"));
    let cred = creds.handle("cred");
    assert_eq!(
        cred.value()
            .replace(rotation)
            .if_match("\"v1\"")
            .await
            .unwrap()
            .source,
        Source::External
    );
    let rotate = fixture.requests.try_recv().unwrap();
    assert_eq!(rotate.header("if-match"), Some("\"v1\""));
    assert_eq!(
        rotate.json(),
        json!({"secret_ref":{"store_id":store_id, "key":"external-fixture"}})
    );

    let refreshed = cred.refresh().await.unwrap();
    assert_eq!(refreshed.source, Source::External);
    assert_eq!(refreshed.secret_store_id.as_deref(), Some(store_id));
    let refresh = fixture.requests.try_recv().unwrap();
    assert!(refresh.body.is_empty());
    assert_eq!(refresh.header("if-match"), None);
}

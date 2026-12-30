"""Generator adapters and generated binding behavior."""

import importlib.util
import json
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "codegen"))
SPEC = importlib.util.spec_from_file_location("sdk_codegen", ROOT / "codegen/generate.py")
assert SPEC and SPEC.loader
codegen = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(codegen)


def merge_input() -> dict:
    document = json.loads((ROOT / "contract/openapi.json").read_text())
    session = json.loads((ROOT / "contract/session-stream.schema.json").read_text())
    return codegen.with_session_models(codegen.project_operations(document), session)


@pytest.mark.parametrize("direction", ["Input", "Output"])
@pytest.mark.parametrize("location", ["name", "reference", "mapping"])
def test_merge_rejects_residual_directional_names(direction: str, location: str) -> None:
    name = f"Single-{direction}"
    ref = f"#/components/schemas/{name}"
    schema = {"type": "string"}
    schemas = {"Example": schema}
    if location == "name":
        schemas[name] = {"type": "object"}
    elif location == "reference":
        schema["items"] = {"$ref": ref}
    else:
        schema["discriminator"] = {"propertyName": "kind", "mapping": {"example": ref}}
    with pytest.raises(ValueError, match=f"Unmerged directional schema: .*{name}"):
        codegen.merge_models({"components": {"schemas": schemas}, "paths": {}})


def test_run_options_keep_one_rust_type_and_distinct_wire_schemas() -> None:
    raw = json.loads((ROOT / "contract/openapi.json").read_text())
    cli = json.loads((ROOT / "a13n-service-cli/src/schemas.json").read_text())
    assert cli["components"] == raw["components"]["schemas"]

    merged = codegen.merge_models(merge_input())
    schemas = merged["components"]["schemas"]
    assert {name for name in schemas if name.startswith(("RunOptions", "RunConfiguration"))} == {
        "RunOptions",
        "RunConfiguration",
    }
    configuration = schemas["RunOptions"]["properties"]["configuration"]
    assert configuration["anyOf"][0] == {"$ref": "#/components/schemas/RunConfiguration"}
    policy = schemas["RunConfiguration"]["properties"]["private_network_access"]
    assert policy["x-rust-patch"] is True
    assert codegen.wire_shape(policy) == {
        "anyOf": [{"$ref": "#/components/schemas/PrivateNetworkAccess"}, {"type": "null"}]
    }


@pytest.mark.parametrize(
    ("owner", "field", "target"),
    [
        ("Message", "options", "RunOptions"),
        ("Message", "options", "RunOptionsInput-Output"),
        ("RunOptionsInput-Input", "configuration", "RunConfiguration"),
        ("RunOptionsInput-Output", "configuration", "RunConfigurationInput-Input"),
    ],
)
def test_run_options_merge_rejects_misdirected_http_references(owner: str, field: str, target: str) -> None:
    document = merge_input()
    prop = document["components"]["schemas"][owner]["properties"][field]
    reference = prop["anyOf"][0] if field == "configuration" else prop
    reference["$ref"] = f"#/components/schemas/{target}"
    with pytest.raises(
        ValueError, match=f"Unexpected Run options reference at /components/schemas/{owner}/properties/{field}"
    ):
        codegen.merge_models(document)


def test_run_options_merge_rejects_a_new_unclassified_reference() -> None:
    document = merge_input()
    document["components"]["schemas"]["Probe"] = {"$ref": "#/components/schemas/RunOptionsInput-Input"}
    with pytest.raises(ValueError, match="Unexpected Run options reference at /components/schemas/Probe/"):
        codegen.merge_models(document)


def test_run_options_merge_rejects_swapped_accepted_and_submitted_configurations() -> None:
    document = merge_input()
    schemas = document["components"]["schemas"]
    accepted = schemas["RunOptions"]["properties"]["configuration"]["anyOf"][0]
    submitted = schemas["RunOptionsInput-Input"]["properties"]["configuration"]["anyOf"][0]
    accepted["$ref"], submitted["$ref"] = submitted["$ref"], accepted["$ref"]
    with pytest.raises(ValueError, match="Unexpected Run options reference at /components/schemas/RunOptions/"):
        codegen.merge_models(document)


@pytest.mark.parametrize(
    ("owner", "field", "target"),
    [
        ("EntryView", "options", "RunOptions"),
        ("RunOptionsInput", "configuration", "RunConfiguration"),
    ],
)
def test_session_import_rejects_misdirected_run_options_references(owner: str, field: str, target: str) -> None:
    document = json.loads((ROOT / "contract/openapi.json").read_text())
    stream = json.loads((ROOT / "contract/session-stream.schema.json").read_text())
    prop = stream["$defs"][owner]["properties"][field]
    reference = prop["anyOf"][0] if field == "configuration" else prop
    reference["$ref"] = f"#/$defs/{target}"
    with pytest.raises(ValueError, match=rf"Unexpected Run options reference at /\$defs/{owner}/properties/{field}"):
        codegen.with_session_models(document, stream)


def test_run_options_merge_rejects_an_incompatible_accepted_policy() -> None:
    document = merge_input()
    policy = document["components"]["schemas"]["RunConfiguration"]["properties"]["private_network_access"]
    policy["default"] = "allow"
    with pytest.raises(ValueError, match="Unexpected submitted/accepted private network access shapes"):
        codegen.merge_models(document)


@pytest.mark.parametrize("name", ["CredentialCreate", "CredentialRotation"])
def test_credential_source_constraint_is_removed_only_from_rust_generator_input(name: str) -> None:
    source = json.loads((ROOT / "contract/openapi.json").read_text())
    original = source["components"]["schemas"][name]
    cli = json.loads((ROOT / "a13n-service-cli/src/schemas.json").read_text())
    assert (
        original["oneOf"]
        == cli["components"][name]["oneOf"]
        == [
            {"required": ["value"]},
            {"required": ["secret_ref"]},
        ]
    )
    adapted = codegen.prepare(source)["components"]["schemas"][name]
    assert "oneOf" not in adapted
    assert adapted["properties"].keys() == original["properties"].keys()
    assert adapted["x-rust-sensitive"] is True
    for field in ("value", "secret_ref"):
        assert adapted["properties"][field]["x-rust-non-null"] is True


def test_merge_rejects_unlisted_directional_difference() -> None:
    document = merge_input()
    schemas = document["components"]["schemas"]
    schemas["Unknown-Input"] = {"properties": {"value": {"type": "integer"}}}
    schemas["Unknown-Output"] = {"properties": {"value": {"type": "string"}}}
    with pytest.raises(ValueError, match=r"Unexpected input/output divergence: Unknown\.value"):
        codegen.merge_models(document)


def test_merge_rejects_stale_directional_difference() -> None:
    document = merge_input()
    schemas = document["components"]["schemas"]
    response = schemas["PriceComponent-Output"]["properties"]["price"]
    schemas["PriceComponent-Input"]["properties"]["price"] = response.copy()
    with pytest.raises(ValueError, match=r"Stale input/output divergence allowlist: PriceComponent\.price"):
        codegen.merge_models(document)


@pytest.mark.parametrize("direction", ["Input", "Output"])
def test_merge_rejects_unexpected_allowlisted_shape(direction: str) -> None:
    document = merge_input()
    prop = document["components"]["schemas"][f"PriceComponent-{direction}"]["properties"]
    prop["price"] = {"type": "boolean"}
    with pytest.raises(ValueError, match=r"Unexpected allowlisted input/output shapes: PriceComponent\.price"):
        codegen.merge_models(document)


def set_decimal_string_keyword(document: dict, name: str, field: str, keyword: str, value: object) -> None:
    schemas = document["components"]["schemas"]
    for direction in ("Input", "Output"):
        schema = schemas[f"{name}-{direction}"]["properties"][field]
        branch = next(arm for arm in schema.get("anyOf", [schema]) if arm.get("type") == "string")
        branch[keyword] = value


@pytest.mark.parametrize("with_pattern", [False, True])
@pytest.mark.parametrize(
    ("name", "field", "number", "nullable"),
    [
        ("PriceComponent", "price", {"type": "number", "minimum": 0}, False),
        ("PriceTier", "price", {"type": "number", "minimum": 0}, False),
        ("UsageLimits", "cost_limit", {"type": "number"}, True),
    ],
)
def test_merge_keeps_numeric_and_decimal_string_input(
    name: str, field: str, number: dict, nullable: bool, with_pattern: bool
) -> None:
    document = merge_input()
    string = {"type": "string"}
    if with_pattern:
        pattern = r"^(?!^[-+.]*$)[+-]?0*\d*\.?\d*$"
        set_decimal_string_keyword(document, name, field, "pattern", pattern)
        string["pattern"] = pattern
    merged = codegen.merge_models(document)
    schema = merged["components"]["schemas"][name]["properties"][field]
    expected = [number, string]
    if nullable:
        expected.append({"type": "null"})
    assert schema["anyOf"] == expected


@pytest.mark.parametrize(("keyword", "value"), [("enum", ["0.25"]), ("format", "decimal")])
@pytest.mark.parametrize(
    ("name", "field"), [("PriceComponent", "price"), ("PriceTier", "price"), ("UsageLimits", "cost_limit")]
)
def test_merge_rejects_shared_decimal_string_constraint(name: str, field: str, keyword: str, value: object) -> None:
    document = merge_input()
    set_decimal_string_keyword(document, name, field, keyword, value)
    with pytest.raises(ValueError, match=rf"Unexpected allowlisted input/output shapes: {name}\.{field}"):
        codegen.merge_models(document)


@pytest.mark.parametrize("reverse_input", [False, True])
@pytest.mark.parametrize("reverse_output", [False, True])
def test_merge_media_overrides_preserves_nullable_input(reverse_input: bool, reverse_output: bool) -> None:
    document = merge_input()
    schemas = document["components"]["schemas"]
    fields = schemas["MediaProfileOverride-Input"]["properties"]
    media_fields = [name for name in fields if name.startswith("supported_")]
    assert len(media_fields) == 4
    for direction, reverse in [("Input", reverse_input), ("Output", reverse_output)]:
        props = schemas[f"MediaProfileOverride-{direction}"]["properties"]
        if reverse:
            for name in media_fields:
                props[name]["anyOf"].reverse()
    merged = codegen.merge_models(document)["components"]["schemas"]["MediaProfileOverride"]["properties"]
    expected = [{"type": "array", "items": {"type": "string"}, "uniqueItems": True}, {"type": "null"}]
    for name in media_fields:
        assert merged[name]["anyOf"] == (expected[::-1] if reverse_input else expected)
        assert merged[name]["x-rust-patch"] is True


def test_adapter_keeps_typed_unions_and_contract_unchanged() -> None:
    document = json.loads((ROOT / "contract/openapi.json").read_text())
    before = json.dumps(document)
    adapted = codegen.prepare(document)
    assert json.dumps(document) == before
    schemas = adapted["components"]["schemas"]
    for name in ["Part", "ConnectionConfig"]:
        assert schemas[name] == document["components"]["schemas"][name]
    assert schemas["RunStatus"]["x-rust-unknown-enum"]
    assert schemas["Control"]["properties"]["control"] == {"$ref": "#/components/schemas/DesktopControlState"}
    assert (
        schemas["DesktopControlState"]["enum"]
        == document["components"]["schemas"]["Control"]["properties"]["control"]["enum"]
    )
    assert all(schemas[name]["x-rust-deny-unknown-fields"] for name in ("Pending", "HistoricalDesktopPending"))
    assert schemas["ItemKind"]["x-rust-unknown-enum"]
    for name in ("NewThread",):
        assert schemas[name]["properties"]["message_history"]["x-rust-type"] == (
            "Vec<serde_json::Map<String, serde_json::Value>>"
        )
    assert schemas["RunView"]["properties"]["memory_mounts"]["items"] == {"$ref": "#/components/schemas/RunMemoryMount"}
    legacy, frozen = schemas["MemoryMount"], schemas["RunMemoryMount"]
    assert legacy["required"] == frozen["required"]
    assert all(value == frozen["properties"][name] for name, value in legacy["properties"].items())
    assert frozen["properties"]["roots"]["x-rust-non-null"]
    for name in ["ToolSearch", "ToolSearchGroup", "ToolSearchConfig", "NativeToolSearch", "AutomaticToolSearch"]:
        assert schemas[name]["x-rust-deny-unknown-fields"]
    assert schemas["ToolSearch"]["properties"]["config"]["x-rust-non-null"]
    assert "NativeToolSearchConfig" not in schemas
    for name in ("AgentConfig-Input", "AgentConfig-Output", "AgentOverride-Input", "AgentOverride-Output"):
        original = document["components"]["schemas"][name]["properties"]["tool_search"]
        prepared = schemas[name]["properties"]["tool_search"]
        assert prepared == {
            **original,
            "title": "AgentToolSearchSelection",
            "anyOf": [*original["anyOf"][:-1], {**original["anyOf"][-1], "x-rust-type": "()"}],
        }
    for path in ["/api/v1/usage/context"]:
        assert adapted["paths"][path]["get"]["x-rust-nullable-response"]
    assert "x-rust-nullable-response" not in adapted["paths"]["/api/v1/runs/{run_id}"]["get"]
    logout = adapted["paths"]["/api/v1/auth/logout"]["post"]
    assert logout["x-rust-nullable-response"] and logout["x-rust-empty-response"]
    for path in ("browsers", "egress-credentials", "environments", "memory-spaces", "schedules", "sessions"):
        params = adapted["paths"][f"/api/v1/{path}"]["get"]["parameters"]
        app_id = next(param for param in params if param["name"] == "app_id")
        assert app_id["x-rust-string-query"]
    for api in ("browsers", "egress_credentials", "environments", "memory_spaces", "schedules", "runs"):
        generated = (ROOT / f"src/generated/apis/{api}_api.rs").read_text()
        assert 'query(&[("app_id", &param_value.to_string())])' in generated
        assert 'query(&[("app_id", &serde_json::to_string(param_value)?)]' not in generated


def test_schema_adapters_preserve_presence_constants_binary_and_sensitive_data() -> None:
    document = {
        "components": {
            "schemas": {
                "RunStatus": {"type": "string"},
                "Arbitrary": {},
                "OpenUnion": {"anyOf": [{"$ref": "#/components/schemas/Arbitrary"}, {"type": "string"}]},
                "Constant": {"type": "boolean", "const": False},
                "Object": {
                    "type": "object",
                    "properties": {
                        "secret": {"type": "string", "writeOnly": True},
                        "empty": {"type": "null"},
                    },
                },
            }
        },
        "paths": {
            "/binary": {
                "put": {
                    "requestBody": {
                        "content": {
                            "image/webp": {"schema": {"type": "string", "format": "binary"}},
                        }
                    }
                }
            }
        },
    }
    adapted = codegen.prepare(document)
    schemas = adapted["components"]["schemas"]
    assert schemas["OpenUnion"]["x-rust-type"] == "serde_json::Value"
    assert schemas["Constant"]["x-rust-boolean-value"] == "false"
    assert schemas["Object"]["x-rust-sensitive"]
    assert schemas["Object"]["properties"]["empty"]["x-rust-null-only"]
    assert schemas["Object"]["properties"]["empty"]["x-rust-type"] == "()"
    assert adapted["paths"]["/binary"]["put"]["x-rust-binary-content-type"] == "image/webp"


def test_cli_has_independent_workspace_and_is_excluded_from_sdk_package() -> None:
    import subprocess
    import tomllib

    sdk = tomllib.loads((ROOT / "Cargo.toml").read_text())
    cli = tomllib.loads((ROOT / "a13n-service-cli/Cargo.toml").read_text())
    assert cli["dependencies"]["a13n"] == {"path": "..", "features": ["raw"]}
    assert cli["package"]["publish"] is False
    assert "a13n-service-cli/**" in sdk["package"]["exclude"]
    assert "tmp/**" in sdk["package"]["exclude"]
    for manifest in [ROOT / "Cargo.toml", ROOT / "a13n-service-cli/Cargo.toml"]:
        output = subprocess.check_output(
            [
                "cargo",
                "metadata",
                "--locked",
                "--no-deps",
                "--format-version",
                "1",
                "--manifest-path",
                str(manifest),
            ],
            cwd=ROOT,
            text=True,
        )
        metadata = json.loads(output)
        assert Path(metadata["workspace_root"]).resolve() == manifest.parent.resolve()
        assert len(metadata["workspace_members"]) == 1
    package = subprocess.check_output(["cargo", "package", "--locked", "--allow-dirty", "--list"], cwd=ROOT, text=True)
    assert not any(name.startswith(("a13n-service-cli/", "tmp/")) for name in package.splitlines())


def test_changed_http_contract_regenerates_bindings(tmp_path: Path) -> None:
    """Exercise the real pinned generator, not the sync test's fake make."""
    document = {
        "openapi": "3.1.0",
        "info": {"title": "Autogen fixture", "version": "1"},
        "components": {"schemas": {"RunStatus": {"type": "string", "enum": ["queued", "running"]}}},
        "paths": {
            "/api/v1/autogen-probe": {
                "get": {"operationId": "autogen_probe", "responses": {"204": {"description": "No content"}}}
            }
        },
    }
    # Uncountable resource names must distinguish collections from selected items.
    for path, method, operation_id, selectors in [
        ("/api/v1/desktop-assistance/{assistance_id}/view", "post", "desktop_view", ["assistance_id"]),
        ("/api/v1/runs/{run_id}/desktop-assistance/{call_id}", "get", "run_desktop", ["run_id", "call_id"]),
    ]:
        document["paths"][path] = {
            method: {
                "operationId": operation_id,
                "parameters": [
                    {"name": selector, "in": "path", "required": True, "schema": {"type": "string"}}
                    for selector in selectors
                ],
                "responses": {"204": {"description": "No content"}},
            }
        }
    document["paths"]["/api/v1/autogen-probe"]["get"]["parameters"] = [
        {"name": "autogen_probe_value", "in": "query", "schema": {"type": "string"}},
        {
            "name": "required_entries",
            "in": "query",
            "required": True,
            "schema": {"type": "array", "items": {"type": "string"}},
        },
        {
            "name": "flavor",
            "in": "query",
            "schema": {"anyOf": [{"type": "string", "enum": ["warm", "ice_cold"]}, {"type": "null"}]},
        },
    ]
    document["paths"]["/api/v1/autogen-probe"]["get"]["summary"] = "Read a future probe"
    document["paths"]["/api/v1/nullable-probe"] = {
        "get": {
            "operationId": "nullable_probe",
            "responses": {
                "200": {
                    "description": "Nullable",
                    "content": {
                        "application/json": {
                            "schema": {"anyOf": [{"$ref": "#/components/schemas/RunStatus"}, {"type": "null"}]}
                        }
                    },
                }
            },
        }
    }
    output = codegen.generate(document, tmp_path)
    target = tmp_path / "installed"
    target.mkdir()
    (target / "obsolete.txt").write_text("old generated output")
    codegen.install(output, target)
    assert not (target / "obsolete.txt").exists()
    assert "autogen_probe_value" in (target / "apis/default_api.rs").read_text()
    nodes, tests = codegen.generate_resources(document, target)
    codegen.generate_cli(document, nodes, tests, tmp_path / "cli/generated.rs")
    cli = (tmp_path / "cli/generated.rs").read_text()
    assert '"autogen-probe get"' in cli
    assert "raw::resources(client).autogen_probe().get(" in cli
    assert '"/api/v1/autogen-probe"' in cli
    assert 'required_entries: input::many(matches, "required_entries")?.ok_or_else(' in cli
    assert (tmp_path / "cli/schemas.json").exists()
    ordinary = (target / "resources.rs").read_text()
    assert "pub autogen_probe_value:Option<String>" in ordinary
    assert "pub fn autogen_probe(" in ordinary
    assert "Response<Option<models::RunStatus>>" in (target / "apis/default_api.rs").read_text()
    assert "Response<Option<models::RunStatus>>" in ordinary
    assert "pub async fn get(" in ordinary
    assert "/// Read a future probe." in ordinary
    assert "GET /api/v1/autogen-probe" in ordinary
    assert "pub flavor:Option<AutogenProbeFlavor>" in ordinary
    assert '#[serde(rename = "ice_cold")] IceCold' in ordinary
    assert "A local resource reference borrowing" in ordinary
    assert "pub struct DesktopAssistanceCollectionResource" in ordinary
    assert "pub struct DesktopAssistanceResource" in ordinary
    assert "pub struct RunDesktopAssistanceCollectionResource" in ordinary
    assert "pub struct RunDesktopAssistanceResource" in ordinary
    assert "raw::resources(client).desktop_assistance().at(" in cli
    assert "raw::resources(client).runs().at(" in cli
    assert "`None` omits this parameter" in ordinary
    assert "a13n::raw::resources(&client).autogen_probe().get(" in (target / "resource_tests.rs").read_text()


def test_streaming_and_multimime_adapters_preserve_pinned_contract() -> None:
    document = json.loads((ROOT / "contract/openapi.json").read_text())
    adapted = codegen.prepare(document)
    streaming = 0
    multimime = 0
    for path, item in document["paths"].items():
        for method, operation in item.items():
            if method not in {"get", "post", "put", "patch", "delete"}:
                continue
            converted = adapted["paths"][path][method]
            for status, response in operation.get("responses", {}).items():
                if status.startswith("2") and "text/event-stream" in response.get("content", {}):
                    streaming += 1
                    assert converted["responses"][status]["content"]["text/event-stream"]["schema"] == {
                        "type": "string",
                        "format": "binary",
                    }
            content = operation.get("requestBody", {}).get("content", {})
            if len(content) > 1 and all(
                media.get("schema", {}).get("format") == "binary" for media in content.values()
            ):
                multimime += 1
                parameter = next(p for p in converted["parameters"] if p["name"] == "Content-Type")
                assert parameter["in"] == "header"
                assert parameter["required"] is True
                assert parameter["schema"]["enum"] == list(content)
    assert streaming == 2
    assert multimime == 4
    assert document == json.loads((ROOT / "contract/openapi.json").read_text())


def test_snapshot_stream_and_native_settings_contract_is_preserved() -> None:
    document = json.loads((ROOT / "contract/openapi.json").read_text())
    schemas = document["components"]["schemas"]
    adapted = codegen.prepare(document)["components"]["schemas"]
    for name in ["ModelConfig-Input", "ModelConfig-Output"]:
        assert schemas[name]["properties"]["settings"]["additionalProperties"] == {
            "$ref": "#/components/schemas/JsonValue"
        }
        assert adapted[name]["properties"]["settings"] == schemas[name]["properties"]["settings"]
    assert set(schemas["RunItems"]["properties"]) == {"run", "items", "complete"}
    assert "display_position" not in schemas["RunView"]["properties"]
    assert "message_history" not in schemas["ThreadView"]["properties"]
    session = document["paths"]["/api/v1/sessions/{session_id}/stream"]["get"]
    assert not any(p["name"] in {"run", "position", "Last-Event-ID"} for p in session["parameters"])
    for name in ["AssetCreate", "UploadSource"]:
        assert schemas[name]["properties"]["upload_id"]["pattern"] == r"^upl_[a-f0-9]{32}$"
    for name in ["BootstrapInput", "PasswordChange", "PasswordResetConfirm"]:
        assert schemas[name]["properties"]["password"]["minLength"] == 8
    for name in ["LoginInput", "InvitationAccept"]:
        assert schemas[name]["properties"]["password"]["minLength"] == 1
    parameters = document["paths"]["/api/v1/threads/{thread_id}/stream"]["get"]["parameters"]
    assert [(p["name"], p["in"]) for p in parameters if p["name"] in {"run", "position", "Last-Event-ID"}] == [
        ("run", "query"),
        ("position", "query"),
        ("Last-Event-ID", "header"),
    ]


def test_session_export_extends_models_without_reintroducing_http_readback_fields() -> None:
    import pytest

    document = json.loads((ROOT / "contract/openapi.json").read_text())
    stream = json.loads((ROOT / "contract/session-stream.schema.json").read_text())
    original = json.dumps([document, stream])
    merged = codegen.with_session_models(document, stream)
    schemas = merged["components"]["schemas"]
    assert json.dumps([document, stream]) == original
    assert set(stream["frames"]) == {
        "thread",
        "items",
        "delta",
        "gap",
        "schedule",
        "occurrence",
        "app_ready",
        "interactions",
    }
    assert schemas["ThreadState"]["properties"]["thread"] == {"$ref": "#/components/schemas/ThreadView"}
    assert set(schemas["RunSnapshot"]["properties"]) == {"thread_id", "run_id", "first", "items", "complete"}
    assert schemas["Delta"]["properties"]["item"]["anyOf"][0] == {"$ref": "#/components/schemas/ItemPatch"}
    assert (
        json.loads(
            json.dumps(schemas["RunView"]),
            object_hook=lambda value: {key: child for key, child in value.items() if not key.startswith("x-rust-")},
        )
        == document["components"]["schemas"]["RunView"]
    )
    assert set(schemas["RunItems"]["properties"]) == {"run", "items", "complete"}
    assert "message_history" not in schemas["ThreadView"]["properties"]
    assert schemas["Delta"]["properties"]["event"]["x-rust-type"] == "serde_json::Map<String, serde_json::Value>"
    stream["$defs"]["RunView"]["properties"]["id"]["type"] = "boolean"
    with pytest.raises(ValueError, match="Session and HTTP models disagree: RunView"):
        codegen.with_session_models(document, stream)


def test_session_model_constraints_keep_omission_null_and_owned_integer_bounds_distinct() -> None:
    document = json.loads((ROOT / "contract/openapi.json").read_text())
    stream = json.loads((ROOT / "contract/session-stream.schema.json").read_text())
    schemas = codegen.with_session_models(document, stream)["components"]["schemas"]
    assert schemas["ItemPatch"]["properties"]["changes"]["x-rust-min-items"] == 1
    assert schemas["ItemAppend"]["properties"]["path"]["x-rust-min-items"] == 1
    assert "item" in schemas["Delta"]["required"]
    assert "op" in schemas["ItemCreation"]["required"]
    assert "op" in schemas["ItemUpdate"]["required"]
    for model, field in (("RunSnapshot", "first"), ("Delta", "attempt"), ("Delta", "sequence")):
        assert "x-rust-bounded-integer" not in schemas[model]["properties"][field]


def test_current_resource_names_do_not_collide() -> None:
    from resources import resource_name

    document = codegen.project_operations(json.loads((ROOT / "contract/openapi.json").read_text()))
    paths = set()
    for path in document["paths"]:
        relative = path.removeprefix("/api/v1/") if path.startswith("/api/v1/") else path.lstrip("/")
        parts = relative.split("/")
        paths.update("/".join(parts[:i]) for i in range(1, len(parts) + 1))
    names = [resource_name(path) for path in paths]
    assert len(names) == len(set(names))
    assert resource_name("memories/{memory_id}/organization") != resource_name("memory-organizations/{organization_id}")
    assert resource_name("threads/{thread_id}/session-bindings/{environment_id}") != resource_name(
        "threads/{thread_id}/session-bindings/{environment_id}/{name}"
    )


def test_deployment_cleanup_keeps_map_shape_and_promotes_value_enum() -> None:
    document = json.loads((ROOT / "contract/openapi.json").read_text())
    original = document["components"]["schemas"]["Deployment"]["properties"]["cleanup"]
    prepared = codegen.prepare(document)
    schemas = prepared["components"]["schemas"]
    assert schemas["Deployment"]["properties"]["cleanup"]["additionalProperties"] == {
        "$ref": "#/components/schemas/DeploymentCleanupStatus"
    }
    assert schemas["DeploymentCleanupStatus"]["enum"] == original["additionalProperties"]["enum"]
    assert "enum" in original["additionalProperties"]


def test_browser_navigation_projection_preserves_contract_and_all_other_operations() -> None:
    document = json.loads((ROOT / "contract/openapi.json").read_text())
    original = json.loads(json.dumps(document))
    projected = codegen.project_operations(document)
    methods = {"get", "put", "post", "delete", "options", "head", "patch", "trace"}

    def operations(value: dict) -> set[tuple[str, str, str]]:
        return {
            (path, method, operation["operationId"])
            for path, item in value["paths"].items()
            for method, operation in item.items()
            if method in methods
        }

    before, after = operations(document), operations(projected)
    assert {operation[2] for operation in before - after} == {
        "start_oidc_sign_in",
        "finish_oidc_sign_in",
        "oidc_backchannel_logout",
        "receive_connector_webhook",
    }
    assert len(before - after) == 4 and not after - before
    assert projected["components"] == document["components"]
    assert document == original


def test_generated_cli_inventory_covers_exact_supported_operations() -> None:
    import re

    document = json.loads((ROOT / "contract/openapi.json").read_text())
    excluded = {"start_oidc_sign_in", "finish_oidc_sign_in", "oidc_backchannel_logout", "receive_connector_webhook"}
    expected = {
        (method.upper(), path)
        for path, item in document["paths"].items()
        for method, operation in item.items()
        if method in {"get", "post", "put", "patch", "delete"} and operation["operationId"] not in excluded
    }
    cli = (ROOT / "a13n-service-cli/src/generated.rs").read_text()
    inventory = cli.split("pub const OPERATIONS:", 1)[1].split("];", 1)[0]
    actual = re.findall(r'\(\s*"[^"]+",\s*"(GET|POST|PUT|PATCH|DELETE)",\s*"([^"]+)",?\s*\)', inventory)
    assert len(actual) == len(expected)
    assert set(actual) == expected
    assert "/api/v1/auth/oidc" not in cli
    assert "reset_member_password" in (ROOT / "src/generated/apis/tenancy_api.rs").read_text()
    assert "search_traces" in (ROOT / "src/generated/apis/runs_api.rs").read_text()
    schemas = json.loads((ROOT / "a13n-service-cli/src/schemas.json").read_text())["components"]
    assert {"OIDCSignIn", "OIDCBrand", "AuthConfiguration"} <= set(schemas)


def test_generated_dispatch_matrix_covers_each_transport_shape() -> None:
    import re

    from resource_tests import dispatch_shapes, representative_tests

    document = codegen.project_operations(json.loads((ROOT / "contract/openapi.json").read_text()))
    tests = [
        {
            "op": {
                **operation,
                "verb": method,
                "parameters": item.get("parameters", []) + operation.get("parameters", []),
                "device_header": codegen.device_header(document, operation),
            }
        }
        for item in document["paths"].values()
        for method, operation in item.items()
        if method in {"get", "post", "put", "patch", "delete"}
    ]
    selected = representative_tests(tests)
    assert selected == representative_tests(tests[::-1])
    shapes = set().union(*(dispatch_shapes(test["op"]) for test in selected))
    assert shapes == set().union(*(dispatch_shapes(test["op"]) for test in tests))
    assert {
        "method:get",
        "method:post",
        "method:put",
        "method:patch",
        "method:delete",
        "path:string",
        "query:string",
        "body:json",
        "body:multipart",
        "body:binary",
        "response:binary",
        "status:204",
        "status:303",
        "workspace:scoped",
        "workspace:unscoped",
        "device:claim_client_pairing",
        "device:recognize_client_pairing",
        "if-match:required",
        "if-match:conditional",
        "idempotency-key",
    } <= shapes
    rust = (ROOT / "src/generated/resource_tests.rs").read_text()
    emitted = re.findall(r"async fn (\w+)\(", rust)
    assert len(emitted) <= 25
    assert emitted.count("raw_keyed_write_is_not_retried") == 1
    assert sorted(name for name in emitted if name != "raw_keyed_write_is_not_retried") == [
        test["op"]["operationId"] for test in selected
    ]


def test_overlay_covers_every_operation_and_rejects_collisions() -> None:
    import pytest

    document = json.loads((ROOT / "contract/openapi.json").read_text())
    overlay = json.loads((ROOT / "contract/sdk-overlay.json").read_text())
    codegen.validate_overlay(document, overlay)
    operations = overlay["operations"]
    assert len(operations) == 472
    assert len(overlay["excluded"]) == 4
    assert overlay["schema_merges"] == {}
    assert sum(row.get("pagination") == "cursor" for row in operations.values()) == 83
    assert sum(row.get("pagination") == "ordinal" for row in operations.values()) == 1
    assert sum(row.get("pagination") == "hybrid" for row in operations.values()) == 1
    operations["complete_authorization"]["retry"] = "safe_read"
    with pytest.raises(ValueError, match="wire policy drift: complete_authorization"):
        codegen.validate_overlay(document, overlay)
    operations["complete_authorization"]["retry"] = "none"
    operations["create_agent"]["sdk_method"] = operations["list_agents"]["sdk_method"]
    with pytest.raises(ValueError, match="method collision"):
        codegen.validate_overlay(document, overlay)


def test_patch_presence_matches_every_frozen_request_field() -> None:
    import re

    document = json.loads((ROOT / "contract/openapi.json").read_text())
    cli = json.loads((ROOT / "a13n-service-cli/src/schemas.json").read_text())
    counts = {"nullable": 0, "non_nullable": 0, "required": 0}
    operations = 0
    for item in document["paths"].values():
        if "patch" not in item:
            continue
        operations += 1
        schema = item["patch"]["requestBody"]["content"]["application/json"]["schema"]
        model = schema["$ref"].rsplit("/", 1)[-1]
        frozen = document["components"]["schemas"][model]
        assert cli["components"][model] == frozen and schema in cli["requests"].values()
        name = re.sub(r"(?<!^)(?=[A-Z])", "_", model).lower()
        generated = (ROOT / f"src/generated/models/{name}.rs").read_text()
        for field, field_schema in frozen["properties"].items():
            nullable = any(branch.get("type") == "null" for branch in field_schema.get("anyOf", []))
            rust = re.search(rf"pub (?:r#)?{field}:\s*([^\n]+)", generated)
            assert rust is not None, (model, field)
            if field in frozen.get("required", []):
                counts["required"] += 1
                assert not nullable and not rust[1].startswith(("Option<", "crate::Patch<")), (model, field, rust[1])
            elif nullable:
                counts["nullable"] += 1
                assert rust[1].startswith("crate::Patch<"), (model, field, rust[1])
            else:
                counts["non_nullable"] += 1
                assert rust[1].startswith("Option<") and not rust[1].startswith(
                    ("Option<Option<", "Option<serde_json::Value>")
                ), (model, field, rust[1])
    assert operations == 38
    assert counts == {"nullable": 33, "non_nullable": 110, "required": 5}

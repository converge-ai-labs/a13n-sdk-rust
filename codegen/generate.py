"""Generate the Rust SDK from its pinned local Service contract.

Generation does not import, check out, or execute the Service.
"""

import json
import math
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

from cli import generate_cli
from public_api import generate_model_exports, generate_public, validate_overlay
from resources import generate_resources

ROOT = Path(__file__).resolve().parents[1]
CONFIG = ROOT / "codegen"
TARGET = ROOT / "src/generated"


def run(*args: str, cwd: Path = ROOT) -> None:
    subprocess.run(args, cwd=cwd, check=True)


def prepare(document: dict) -> dict:
    """Generator-only annotations; the published 3.1 contract stays unchanged."""
    document = json.loads(json.dumps(document))
    schemas = document["components"]["schemas"]

    def unrestricted(schema: dict) -> bool:
        if "$ref" in schema:
            schema = schemas[schema["$ref"].split("/")[-1]]
        return not schema.keys() - {"title", "description", "default", "x-rust-type"}

    def visit(value: object) -> None:
        if isinstance(value, dict):
            if value.get("in") == "query":
                branches = value.get("schema", {}).get("anyOf", [])
                non_null = [branch for branch in branches if branch.get("type") != "null"]
                if len(non_null) == 1 and "$ref" in non_null[0]:
                    target = schemas.get(non_null[0]["$ref"].split("/")[-1], {})
                    if target.get("type") == "string" and "enum" not in target:
                        value["x-rust-string-query"] = True
            responses = value.get("responses", {})
            if "204" in responses and any(
                response.get("content", {}).get("application/json")
                for status, response in responses.items()
                if status.startswith("2") and status != "204"
            ):
                value["x-rust-nullable-response"] = True
                value["x-rust-empty-response"] = True
            content = value.get("requestBody", {}).get("content", {})
            if content and all(media.get("schema", {}).get("format") == "binary" for media in content.values()):
                if len(content) == 1:
                    value["x-rust-binary-content-type"] = next(iter(content))
                else:
                    value.setdefault("parameters", []).append(
                        {
                            "name": "Content-Type",
                            "in": "header",
                            "required": True,
                            "schema": {"type": "string", "enum": list(content)},
                        }
                    )
            # SSE is a streaming success body too, not a bodyless Response<()>.
            for status, response in value.get("responses", {}).items():
                if status.startswith("2"):
                    for media_type, media in response.get("content", {}).items():
                        response_schema = media.get("schema", {})
                        if any(branch.get("type") == "null" for branch in response_schema.get("anyOf", [])):
                            value["x-rust-nullable-response"] = True
                        if media_type == "text/event-stream" or (
                            media_type != "application/json" and not response_schema
                        ):
                            media["schema"] = {"type": "string", "format": "binary"}
            branches = value.get("anyOf", [])
            if any(unrestricted(branch) for branch in branches):
                value["x-rust-type"] = "serde_json::Value"
            if value.get("type") == "boolean" and isinstance(value.get("const"), bool):
                value["x-rust-boolean-const"] = True
                value["x-rust-boolean-true"] = value["const"]
                value["x-rust-boolean-value"] = str(value["const"]).lower()
            if value.get("type") == "null":
                value["x-rust-type"] = "()"
            if any(prop.get("writeOnly") for prop in value.get("properties", {}).values()):
                value["x-rust-sensitive"] = True
            for name, prop in value.get("properties", {}).items():
                if prop.get("type") == "null" and name not in value.get("required", []):
                    prop["x-rust-null-only"] = True
            for child in list(value.values()):
                visit(child)
        elif isinstance(value, list):
            for child in value:
                visit(child)

    if "Submitted" in schemas:
        # The public SDK consumes the wire receipt internally; only raw users construct it.
        schemas["Submitted"]["x-sdk-wire-only-constructor"] = True

    # OpenAPI Generator gives an inline enum the same Rust name as its parent
    # Control struct. Promote it in the generator input, preserving the wire schema.
    if "Control" in schemas:
        control = schemas["Control"]["properties"]["control"]
        schemas["DesktopControlState"] = {**control, "title": "DesktopControlState"}
        schemas["Control"]["properties"]["control"] = {"$ref": "#/components/schemas/DesktopControlState"}

    # Preserve the map shape: OpenAPI Generator mistakes an inline enum in
    # additionalProperties for an enum on the whole object property.
    if "Deployment" in schemas:
        cleanup = schemas["Deployment"]["properties"]["cleanup"]
        schemas["DeploymentCleanupStatus"] = {
            **cleanup["additionalProperties"],
            "title": "DeploymentCleanupStatus",
        }
        cleanup["additionalProperties"] = {"$ref": "#/components/schemas/DeploymentCleanupStatus"}

    # OpenAPI Generator treats pattern-only objects as generic JSON values.
    # Preserve the map type so a PATCH cannot encode a null in the object's place.
    for schema, field, ty in (
        ("ProviderUpdate", "extra_headers", "std::collections::HashMap<String, Option<String>>"),
        ("ThreadUpdate", "mcp_headers", "std::collections::HashMap<String, std::collections::HashMap<String, String>>"),
    ):
        if schema in schemas:
            schemas[schema]["properties"][field]["x-rust-type"] = ty

    # The nullable tool-search union otherwise inherits the title ToolSearch,
    # colliding with the distinct, named ToolSearch object in generator output.
    for name in (
        "AgentConfig",
        "AgentOverride",
        "AgentConfig-Input",
        "AgentConfig-Output",
        "AgentOverride-Input",
        "AgentOverride-Output",
    ):
        if name in schemas:
            schemas[name]["properties"]["tool_search"]["title"] = "AgentToolSearchSelection"

    def open_string_enum(schema: dict) -> None:
        # Single-value constants discriminate unions and must stay closed.
        if schema.get("type") == "string" and len(schema.get("enum", [])) > 1:
            schema["x-rust-unknown-enum"] = True
            if "unknown" in schema["enum"]:
                schema["enum"].remove("unknown")

    for name, schema in schemas.items():
        open_string_enum(schema)
        for property_schema in schema.get("properties", {}).values():
            open_string_enum(property_schema)
            for variant in property_schema.get("anyOf", []) + property_schema.get("oneOf", []):
                open_string_enum(variant)
            if isinstance(property_schema.get("items"), dict):
                open_string_enum(property_schema["items"])
        if any(
            field
            in {
                "csrf_token",
                "signing_secret",
                "mcp_headers",
                "credentials",
                "secret",
                "private_key",
                "ticket",
                "api_key",
                "password",
                "plaintext_key",
                "token",
                "access_token",
                "refresh_token",
                "client_secret",
            }
            for field in schema.get("properties", {})
        ):
            schema["x-rust-sensitive"] = True
        if name in {"Pending", "HistoricalDesktopPending"}:
            # Both union arms are closed; without this serde would accept the
            # historical arm as Pending and silently discard its control ID.
            schema["x-rust-deny-unknown-fields"] = True
        if name in {"ToolSearch", "ToolSearchGroup", "ToolSearchConfig", "NativeToolSearch", "AutomaticToolSearch"}:
            # Preserve closed configuration objects at the typed boundary.
            schema["x-rust-deny-unknown-fields"] = schema.get("additionalProperties") is False
            for field, prop in schema.get("properties", {}).items():
                nullable = any(branch.get("type") == "null" for branch in prop.get("anyOf", []))
                if field not in schema.get("required", []) and not nullable:
                    prop["x-rust-non-null"] = True
        if name == "NewThread":
            schema["properties"]["message_history"]["x-rust-type"] = "Vec<serde_json::Map<String, serde_json::Value>>"
        if name == "RunView":
            # RunMemoryMount contains every legacy MemoryMount field with the
            # same required set, plus optional roots/Space identity. Untagged anyOf
            # would match the legacy subset first and silently discard these.
            schema["properties"]["memory_mounts"]["items"] = {"$ref": "#/components/schemas/RunMemoryMount"}
        if name == "RunMemoryMount":
            # Missing roots stays omitted; explicit null is not a valid roots array.
            schema["properties"]["roots"]["x-rust-non-null"] = True
    visit(document)
    if "RunStatus" in schemas:
        schemas["RunStatus"]["x-rust-unknown-enum"] = True
    return document


def with_session_models(document: dict, stream: dict) -> dict:
    """Share HTTP output models; import display-only types from their owning export."""
    document = json.loads(json.dumps(document))
    schemas = document["components"]["schemas"]
    names = {
        name: name if name in schemas else f"{name}-Output" if f"{name}-Output" in schemas else name
        for name in stream["$defs"]
    }

    # Schedule stream configuration and observability HTTP configuration are
    # distinct contracts whose standalone exports share a short name.
    if "Configuration" in names:
        names["Configuration"] = "ScheduleConfiguration"

    def convert(value: object) -> object:
        if isinstance(value, dict):
            return {key: convert(child) for key, child in value.items()}
        if isinstance(value, list):
            return [convert(child) for child in value]
        if isinstance(value, str) and value.startswith("#/$defs/"):
            return f"#/components/schemas/{names[value.split('/')[-1]]}"
        return value

    def comparable(value: object) -> object:
        # Pydantic's standalone export retains default:null, OpenAPI omits it.
        if isinstance(value, dict):
            return {key: comparable(child) for key, child in value.items() if key != "default" or child is not None}
        if isinstance(value, list):
            return [comparable(child) for child in value]
        return value

    for name, definition in stream["$defs"].items():
        target = names[name]
        converted = convert(definition)
        if target in schemas:
            if comparable(schemas[target]) != comparable(converted):
                raise ValueError(f"Session and HTTP models disagree: {name}")
        else:
            if target != name and isinstance(converted, dict):
                converted["title"] = target
            schemas[target] = converted
    # The ItemChange discriminator is required on the wire, including when a caller writes a branch.
    for branch in ("ItemCreation", "ItemUpdate"):
        if branch in schemas and "op" not in schemas[branch].get("required", []):
            schemas[branch]["required"].append("op")

    # Preserve collection and integer lower bounds on the Session snapshot's canonical models.
    # Frame coordinates with no declared minimum remain unrestricted.
    for target in names.values():
        schema = schemas[target]
        for name, prop in schema.get("properties", {}).items():
            nullable = prop.get("type") == "null" or any(
                branch.get("type") == "null" for branch in prop.get("anyOf", []) + prop.get("oneOf", [])
            )
            if name not in schema.get("required", []) and not nullable:
                prop["x-rust-non-null"] = True
            if prop.get("type") == "array" and prop.get("minItems", 0) > 0 and name in schema.get("required", []):
                prop["x-rust-bounded-array"] = True
                prop["x-rust-min-items"] = prop["minItems"]
            if prop.get("type") == "integer" and "minimum" in prop and name in schema.get("required", []):
                prop["x-rust-bounded-integer"] = True
                prop["x-rust-minimum"] = math.ceil(prop["minimum"])
    schemas["Delta"]["properties"]["event"]["x-rust-type"] = "serde_json::Map<String, serde_json::Value>"
    return document


def merge_models(document: dict) -> dict:
    """Merge request/response views of the same type in generator inputs only."""
    schemas = document["components"]["schemas"]
    pairs = {name[:-6] for name in schemas if name.endswith("-Input") and name[:-6] + "-Output" in schemas}
    mapping = {f"{name}-{direction}": name for name in pairs for direction in ("Input", "Output")}
    for name in sorted(pairs):
        request, response = schemas.pop(name + "-Input"), schemas.pop(name + "-Output")
        if response.get("properties", {}).keys() != request.get("properties", {}).keys() or response.get(
            "required"
        ) != request.get("required"):
            raise ValueError(f"Cannot merge non-equivalent model pair: {name}")
        request["title"] = name
        for field in ("allowed_models", "operations", "capabilities", "video", "allowed_hosts"):
            if field in request.get("properties", {}) and request["properties"][field] != response["properties"][field]:
                request["properties"][field] = response["properties"][field]
        schemas[name] = request

    def substitute(value: object) -> None:
        if isinstance(value, dict):
            if "$ref" in value:
                prefix, _, name = value["$ref"].rpartition("/")
                if name in mapping:
                    value["$ref"] = f"{prefix}/{mapping[name]}"
            for child in value.values():
                substitute(child)
        elif isinstance(value, list):
            for child in value:
                substitute(child)

    substitute(document)
    patch_models = {
        item["patch"]["requestBody"]["content"]["application/json"]["schema"]["$ref"].rsplit("/", 1)[-1]
        for item in document["paths"].values()
        if "patch" in item
    }
    for name in pairs | patch_models | {name for name in schemas if name.endswith(("Update", "Patch"))}:
        schema = schemas[name]
        for field, prop in schema.get("properties", {}).items():
            if field in schema.get("required", []):
                continue
            if any(branch.get("type") == "null" for branch in prop.get("anyOf", [])):
                prop["x-rust-patch"] = True
            elif name in patch_models:
                prop["x-rust-non-null"] = True
    return document


def apply_patch_types(document: dict, output: Path) -> None:
    """Render presence for nullable properties normalized away by OpenAPI Generator."""
    for name, schema in document["components"]["schemas"].items():
        nullable = {name for name, prop in schema.get("properties", {}).items() if prop.get("x-rust-patch")}
        if not nullable:
            continue
        module = re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()
        file = output / "models" / f"{module}.rs"
        if not file.exists():
            continue
        text = file.read_text()
        for field in sorted(nullable):
            # The generated models derive serde. Replace only the field's presence adapter
            # while keeping its inferred value type (including boxes and nested aliases).
            match = re.search(
                r'    #\[serde\(\s*rename = "'
                + re.escape(field)
                + r'",[^#]*?    pub ((?:r#)?\w+): Option<Option<(.*)>>,',
                text,
            )
            if match is None:
                continue
            rust_name, ty = match.groups()
            text = (
                text[: match.start()]
                + (
                    f'    #[serde(rename = "{field}", default, skip_serializing_if = "crate::Patch::is_omit")]\n'
                    f"    pub {rust_name}: crate::Patch<{ty}>,"
                )
                + text[match.end() :]
            )
            text = re.sub(rf"\b{re.escape(rust_name)}: None\b", f"{rust_name}: crate::Patch::Omit", text)
        file.write_text(text)


def generate(document: dict, work: Path) -> Path:
    source = work / "openapi.json"
    source.write_text(json.dumps(prepare(document)))
    output = work / "output"
    raw = work / "rust"
    run(
        "uv",
        "tool",
        "run",
        "--from",
        "openapi-generator-cli[jdk4py]==7.25.0",
        "openapi-generator-cli",
        "generate",
        "-i",
        str(source),
        "-g",
        "rust",
        "-t",
        str(CONFIG / "templates"),
        "-o",
        str(raw),
        "--additional-properties=hideGenerationTimestamp=true",
        "--global-property=apiDocs=false,modelDocs=false,apiTests=false,modelTests=false",
    )
    shutil.copytree(raw / "src", output)
    (output / "lib.rs").rename(output / "mod.rs")
    for path in output.rglob("*.rs"):
        path.write_text(
            path.read_text()
            .replace("crate::models", "crate::generated::models")
            .replace("crate::apis", "crate::generated::apis")
            .replace("use crate::{", "use crate::generated::{")
        )
    run("rustfmt", "--edition", "2024", str(output / "mod.rs"))
    apply_patch_types(document, output)
    return output


def install(output: Path, target: Path) -> None:
    # Only generator-owned directories are replaced, including removed schemas.
    if target.exists():
        shutil.rmtree(target)
    shutil.copytree(output, target)


def project_operations(document: dict, overlay: dict | None = None) -> dict:
    """Omit provider protocol endpoints from callable bindings without changing the contract."""
    document = json.loads(json.dumps(document))
    if overlay is None:
        overlay = json.loads((ROOT / "contract/sdk-overlay.json").read_text())
    assert overlay is not None
    excluded = overlay["excluded"].keys()
    methods = {"get", "put", "post", "delete", "options", "head", "patch", "trace"}
    for path, item in list(document["paths"].items()):
        removed = False
        for method in methods:
            if item.get(method, {}).get("operationId") in excluded:
                del item[method]
                removed = True
        if removed and not methods.intersection(item):
            del document["paths"][path]
    return document


def main() -> None:
    document = json.loads((ROOT / "contract/openapi.json").read_text())
    overlay = json.loads((ROOT / "contract/sdk-overlay.json").read_text())
    validate_overlay(document, overlay)
    document = project_operations(document, overlay)
    with tempfile.TemporaryDirectory(prefix="a13n-codegen-") as temp:
        stream = json.loads((ROOT / "contract/session-stream.schema.json").read_text())
        output = generate(merge_models(with_session_models(document, stream)), Path(temp))
        nodes, tests = generate_resources(document, output)
        generate_model_exports(document, output)
        generate_public(document, overlay, tests, output)
        cli = Path(temp) / "cli/generated.rs"
        generate_cli(document, nodes, tests, cli)
        run("rustfmt", "--edition", "2024", str(cli))
        module = output / "mod.rs"
        module.write_text(
            module.read_text() + '\n#[cfg(feature = "raw")]\npub mod resources;\npub(crate) mod public_api;\n'
        )
        run("rustfmt", "--edition", "2024", str(module), str(output / "etags.rs"), str(output / "public_models.rs"))
        install(output, TARGET)
        shutil.copy2(cli, ROOT / "a13n-service-cli/src/generated.rs")
        shutil.copy2(cli.with_name("schemas.json"), ROOT / "a13n-service-cli/src/schemas.json")


if __name__ == "__main__":
    main()

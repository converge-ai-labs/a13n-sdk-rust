"""Generate the Rust SDK from its pinned local Service contract.

Generation does not import, check out, or execute the Service.
"""

import json
import math
import re
import shutil
import subprocess
import tempfile
from collections.abc import Iterator
from pathlib import Path

from cli import generate_cli
from public_api import generate_model_exports, generate_public, validate_overlay
from resources import device_header, generate_resources
from wire_tests import generate_wire_tests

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
            if value.get("type") == "integer" and "format" not in value:
                # Unformatted integers default to i32. Honor explicit wire ranges,
                # including inside nullable unions, without widening unbounded schemas.
                minimum = value.get("minimum", 0)
                maximum = value.get("maximum", 0)
                if minimum < -(2**31) or maximum > 2**31 - 1:
                    if value.get("minimum", -1) >= 0 and maximum <= 2**32 - 1:
                        value["format"] = "uint32"
                    elif -(2**63) <= minimum and maximum <= 2**63 - 1:
                        value["format"] = "int64"
                    elif value.get("minimum", -1) >= 0 and maximum <= 2**64 - 1:
                        value["format"] = "uint64"
                    else:
                        raise ValueError(f"Unrepresentable Rust integer range: {value}")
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

    # Required-only branches constrain one object; they are not Rust enum variants.
    # Keep the original oneOf in the CLI schema and let the Service enforce it for SDK calls.
    for name in ("CredentialCreate", "CredentialRotation"):
        if name not in schemas:
            continue
        schema = schemas[name]
        if schema.get("oneOf") != [{"required": ["value"]}, {"required": ["secret_ref"]}]:
            raise ValueError(f"Unexpected {name} credential source constraint")
        del schema["oneOf"]
        for field in ("value", "secret_ref"):
            schema["properties"][field]["x-rust-non-null"] = True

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

    # Budget create and update share one amount type. JSON Number retains integer
    # representation and cannot serialize a non-finite float as JSON null.
    if "BudgetCreate" in schemas:
        create_fields = schemas["BudgetCreate"]["properties"]
        update_fields = schemas["BudgetUpdate"]["properties"]
        amount = create_fields["limit_amount"]
        if wire_shape(amount) != wire_shape(update_fields["limit_amount"]):
            raise ValueError("BudgetCreate and BudgetUpdate limit_amount shapes disagree")
        numeric = next(branch for branch in amount["anyOf"] if branch.get("type") == "number")
        numeric["x-rust-type"] = "serde_json::Number"
        numeric["x-rust-default"] = "1.into()"
        schemas["BudgetLimitAmount"] = {**amount, "title": "BudgetLimitAmount"}
        amount_ref = {"$ref": "#/components/schemas/BudgetLimitAmount"}
        create_fields["limit_amount"] = amount_ref
        update_fields["limit_amount"] = {**amount_ref, "x-rust-non-null": True}
        for field in ("enabled", "reset_hour", "timezone"):
            create_fields[field]["x-rust-non-null"] = True

    # The Service persists these counters as PostgreSQL bigint. Their raw
    # OpenAPI integer schemas omit a format, which otherwise generates i32.
    if "Budget" in schemas:
        for field in ("requests", "unpriced_requests"):
            schemas["Budget"]["properties"][field]["format"] = "int64"

    # Carry the same width as Browse.offset so the response can continue a listing.
    if "Directory" in schemas:
        arms = schemas["Directory"]["properties"]["next_offset"]["anyOf"]
        next(arm for arm in arms if arm.get("type") == "integer")["format"] = "int64"

    # The generator drops inline boolean const constraints on anyOf arms.
    if "DiscoverySource" in schemas:
        fields = schemas["DiscoverySource"]["properties"]
        arms = fields["default_tool_prefix"]["anyOf"]
        if arms[1] != {"type": "boolean", "const": False}:
            raise ValueError("DiscoverySource.default_tool_prefix no longer has a false-only arm")
        schemas["DisabledToolPrefix"] = {
            "type": "string",
            "enum": ["false"],
            "x-rust-boolean-const": True,
            "x-rust-boolean-true": False,
            "x-rust-boolean-value": "false",
        }
        arms[1] = {"$ref": "#/components/schemas/DisabledToolPrefix"}
        fallback = fields["fallback_group_name"]
        if fallback.get("anyOf") != [{"type": "string"}, {"type": "null"}]:
            raise ValueError("DiscoverySource.fallback_group_name is no longer a nullable string")
        # This response-only field is omitted by Service when null.
        del fallback["anyOf"]
        fallback["type"] = "string"

    for name in ("McpConfig", "ConnectorConfig"):
        if name in schemas:
            schemas[name]["properties"]["tool_prefix"]["x-rust-non-null"] = True

    if "ConnectionSelection" in schemas:
        flag = schemas["ConnectionSelection"]["properties"]["tool_prefix_explicit"]
        if flag.get("anyOf") != [{"type": "boolean"}, {"type": "null"}]:
            raise ValueError("ConnectionSelection.tool_prefix_explicit is no longer a nullable boolean")
        # The Service omits this flag when null. Keep false distinct from absent.
        del flag["anyOf"]
        flag["type"] = "boolean"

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
                if name == "ToolSearchGroup" and field == "platform_groups":
                    # The Service uses an empty collection for absence and omits it on readback.
                    prop.pop("x-rust-non-null", None)
                    prop["x-rust-default-empty-array"] = True
                elif field not in schema.get("required", []) and not nullable:
                    prop["x-rust-non-null"] = True
        if name in {"DisplaySize", "ViewportSize"}:
            # These anyOf arms have identical keys. Odd CSS viewport dimensions
            # cannot deserialize as desktop display dimensions (even pixels).
            for field in ("height", "width"):
                prop = schema["properties"][field]
                if "$ref" in prop:
                    prop = dict(schemas[prop["$ref"].rsplit("/", 1)[-1]])
                    schema["properties"][field] = prop
                prop["x-rust-bounded-integer"] = True
                prop["x-rust-minimum"] = math.ceil(prop["minimum"])
                prop["x-rust-maximum"] = math.floor(prop["maximum"])
                if "multipleOf" in prop:
                    prop["x-rust-multiple"] = int(prop["multipleOf"])
        if name == "AudioInputPolicy":
            maximum = schema["properties"]["max_audio_bytes"]
            maximum["x-rust-type"] = "std::num::NonZeroU64"
            maximum["x-rust-non-null"] = True
        if name == "HarnessModelCharacteristics" and "audio_input" in schema.get("properties", {}):
            schema["properties"]["audio_input"]["x-rust-non-null"] = True
        if name in {"PriceComponent", "PriceTier"}:
            schema["properties"]["price"]["description"] = (
                "Use a decimal string (for example `0.000000123456789`) to preserve exact digits. "
                "A JSON number uses binary floating-point in Rust."
            )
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
    for item in document.get("paths", {}).values():
        for operation in item.values():
            if not isinstance(operation, dict) or "operationId" not in operation:
                continue
            device = device_header(document, operation)
            if device:
                operation["x-rust-device-header"] = device
            if any("csrf" in alternative for alternative in operation.get("security", document.get("security", []))):
                operation["x-rust-csrf-header"] = document["components"]["securitySchemes"]["csrf"]["name"]
            for parameter in operation.get("parameters", []):
                if parameter["in"] == "header" and parameter["name"].lower() == "x-workspace-id":
                    parameter["x-rust-workspace-header"] = True
    visit(document)
    if "RunStatus" in schemas:
        schemas["RunStatus"]["x-rust-unknown-enum"] = True
    return document


# These sites distinguish submitted options, echoed input and the accepted Run snapshot.
# Check the actual wire references before unification erases those distinctions.
RUN_OPTION_HTTP_REFS = {
    **{
        f"{name}/properties/options/$ref": "RunOptionsInput-Input"
        for name in ("EntryUpdate", "Fork", "Message", "NewThread", "RealtimeSessionCreate", "ScheduleInvocation-Input")
    },
    "EntryView/properties/options/$ref": "RunOptionsInput-Output",
    "ScheduleInvocation-Output/properties/options/$ref": "RunOptionsInput-Output",
    "RunView/properties/options/$ref": "RunOptions",
    "RunOptions/properties/configuration/anyOf/0/$ref": "RunConfiguration",
    "RunOptionsInput-Input/properties/configuration/anyOf/0/$ref": "RunConfigurationInput-Input",
    "RunOptionsInput-Output/properties/configuration/anyOf/0/$ref": "RunConfigurationInput-Output",
}
RUN_OPTION_SESSION_REFS = {
    "EntryView/properties/options/$ref": "RunOptionsInput",
    "RunView/properties/options/$ref": "RunOptions",
    "RunOptions/properties/configuration/anyOf/0/$ref": "RunConfiguration",
    "RunOptionsInput/properties/configuration/anyOf/0/$ref": "RunConfigurationInput",
}


def validate_run_option_refs(document: dict, root: str, sites: dict[str, str]) -> None:
    expected = {f"/{root}/{site}": f"#/{root}/{target}" for site, target in sites.items()}
    targets = set(expected.values())

    def references(value: object, path: str = "") -> Iterator[tuple[str, str]]:
        if isinstance(value, dict):
            reference = value.get("$ref")
            if isinstance(reference, str):
                location = f"{path}/$ref"
                if location in expected or reference in targets:
                    yield location, reference
            for key, child in value.items():
                if isinstance(child, (dict, list)):
                    part = key.replace("~", "~0").replace("/", "~1")
                    yield from references(child, f"{path}/{part}")
        elif isinstance(value, list):
            for index, child in enumerate(value):
                if isinstance(child, (dict, list)):
                    yield from references(child, f"{path}/{index}")

    actual = dict(references(document))
    for location in sorted(expected.keys() | actual.keys()):
        if expected.get(location) != actual.get(location):
            raise ValueError(
                f"Unexpected Run options reference at {location}: "
                f"expected {expected.get(location)!r}, got {actual.get(location)!r}"
            )


def with_session_models(document: dict, stream: dict) -> dict:
    """Share HTTP output models; import display-only types from their owning export."""
    validate_run_option_refs(stream, "$defs", RUN_OPTION_SESSION_REFS)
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


# The wire types are losslessly represented by one Rust model. Choose the output
# schema for input-only collection constraints and the input schema when the input
# admits another wire representation (decimal numbers or nullable media overrides).
def array_of(item: dict, **constraints: object) -> dict:
    return {"type": "array", "items": item, **constraints}


_STRING = {"type": "string"}
_NULL = {"type": "null"}
_STRING_LIST = array_of(_STRING)
_UNIQUE_STRING_LIST = array_of(_STRING, uniqueItems=True)
_PRICE_INPUT = {"anyOf": [{"type": "number", "minimum": 0}, _STRING]}
_DECIMAL_FIELDS = {("PriceComponent", "price"), ("PriceTier", "price"), ("UsageLimits", "cost_limit")}
_ACTION = {"$ref": "#/components/schemas/EnvironmentAction"}

# Selected direction, exact normalized input shape, exact normalized output shape.
DIRECTIONAL_FIELDS = {
    ("DynamicSubagents", "allowed_models"): (
        "output",
        array_of({**_STRING, "pattern": r"^[a-z0-9][a-z0-9.-]{0,127}$"}, default=[], maxItems=128, uniqueItems=True),
        _STRING_LIST,
    ),
    ("EnvironmentPermissionSet", "operations"): (
        "output",
        array_of(_ACTION, default=[], uniqueItems=True),
        array_of(_ACTION),
    ),
    ("HarnessModelCharacteristics", "capabilities"): (
        "output",
        array_of({"$ref": "#/components/schemas/ModelCapability"}, uniqueItems=True),
        _STRING_LIST,
    ),
    **{
        ("MediaProfileOverride", f"supported_{media}_media_types"): (
            "input",
            {"anyOf": [_UNIQUE_STRING_LIST, _NULL]},
            {"anyOf": [_STRING_LIST, _NULL]},
        )
        for media in ("audio", "document", "image", "video")
    },
    ("PriceComponent", "price"): ("input", _PRICE_INPUT, _STRING),
    ("PriceTier", "price"): ("input", _PRICE_INPUT, _STRING),
    ("RunConfigurationInput", "allowed_hosts"): (
        "output",
        {"anyOf": [_UNIQUE_STRING_LIST, _NULL]},
        {"anyOf": [_STRING_LIST, _NULL]},
    ),
    ("UrlInputSupport", "video"): (
        "output",
        array_of({"$ref": "#/components/schemas/VideoUrlType"}, uniqueItems=True),
        _STRING_LIST,
    ),
    ("UsageLimits", "cost_limit"): (
        "input",
        {"anyOf": [{"type": "number"}, _STRING, _NULL]},
        {"anyOf": [_STRING, _NULL]},
    ),
}


def walk(value: object):
    if isinstance(value, dict):
        yield value
        for child in value.values():
            yield from walk(child)
    elif isinstance(value, list):
        for child in value:
            yield from walk(child)


def validate_discriminators(document: dict) -> None:
    schemas = document["components"]["schemas"]
    for schema in walk(document):
        if "discriminator" not in schema or "oneOf" not in schema:
            continue
        discriminator = schema["discriminator"]
        mapping = discriminator["mapping"]
        prop = discriminator["propertyName"]
        branches = [branch.get("$ref") for branch in schema["oneOf"]]
        if set(mapping.values()) != set(branches) or len(mapping) != len(branches):
            raise ValueError(f"Discriminator {prop} has a mapping/oneOf mismatch: {mapping}, {branches}")
        for tag, ref in mapping.items():
            prefix, _, name = ref.rpartition("/")
            if prefix != "#/components/schemas" or name not in schemas:
                raise ValueError(f"Discriminator target does not exist: {ref}")
            field = schemas[name].get("properties", {}).get(prop, {})
            if field.get("const") != tag and field.get("enum") != [tag]:
                raise ValueError(f"Discriminator target {name}.{prop} must equal {tag!r}")


def wire_shape(value: object, ignored: tuple[str, ...] = ()) -> object:
    if isinstance(value, dict):
        return {
            key: wire_shape(child, ignored)
            for key, child in value.items()
            if not key.startswith("x-rust-") and key not in ignored
        }
    if isinstance(value, list):
        return [wire_shape(child, ignored) for child in value]
    return value


def directional_field_shape(schema: dict, *, decimal: bool) -> dict:
    shape = wire_shape(schema, ("title", "description"))
    assert isinstance(shape, dict)
    if decimal:
        # Older exports include a decimal string pattern. Compare every other keyword exactly.
        for branch in shape.get("anyOf", [shape]):
            if branch.get("type") == "string" and isinstance(branch.get("pattern"), str):
                del branch["pattern"]
    if "anyOf" in shape:
        # Compare the nullable arm independently of its position without reordering non-null arms.
        shape["anyOf"].sort(key=lambda branch: branch.get("type") == "null")
    return shape


def validate_merged_names(document: dict) -> None:
    def reject_directional(name: str) -> None:
        if name.endswith(("-Input", "-Output")):
            raise ValueError(f"Unmerged directional schema: {name}")

    for name in document["components"]["schemas"]:
        reject_directional(name)
    for schema in walk(document):
        reject_directional(schema.get("$ref", ""))
        for ref in schema.get("discriminator", {}).get("mapping", {}).values():
            reject_directional(ref)


# Request options can inherit a policy; accepted run options freeze a concrete policy.
# The public SDK uses the request-capable types for both, retaining the established names.
RUN_INPUT_MODELS = {"RunConfigurationInput": "RunConfiguration", "RunOptionsInput": "RunOptions"}


def merge_models(document: dict) -> dict:
    """Merge request/response views of the same type in generator inputs only."""
    schemas = document["components"]["schemas"]
    pairs = {name[:-6] for name in schemas if name.endswith("-Input") and name[:-6] + "-Output" in schemas}
    if "RunOptions" in schemas or RUN_INPUT_MODELS.keys() & pairs:
        validate_run_option_refs(document, "components/schemas", RUN_OPTION_HTTP_REFS)
    mapping = {
        f"{name}-{direction}": RUN_INPUT_MODELS.get(name, name) for name in pairs for direction in ("Input", "Output")
    }

    def rename(reference: str) -> str:
        prefix, _, name = reference.rpartition("/")
        return f"{prefix}/{mapping[name]}" if name in mapping else reference

    for schema in walk(document):
        if "$ref" in schema:
            schema["$ref"] = rename(schema["$ref"])
        discriminator = schema.get("discriminator", {})
        if "mapping" in discriminator:
            discriminator["mapping"] = {tag: rename(ref) for tag, ref in discriminator["mapping"].items()}

    observed: set[tuple[str, str]] = set()
    merged_names = set()
    for name in sorted(pairs):
        request, response = schemas.pop(name + "-Input"), schemas.pop(name + "-Output")
        # The named browser binding accepts an ID or an object and returns the object.
        if name == "BrowserBindingInput":
            binding = {"$ref": "#/components/schemas/BrowserBinding"}
            object_id = {"type": "string", "pattern": r"^[a-z][a-z0-9]{1,7}_[0-9a-f]{20,32}$", "maxLength": 41}
            if wire_shape(request) != {"anyOf": [object_id, binding]} or wire_shape(response) != binding:
                raise ValueError("Unexpected browser binding input/output shapes")
        else:
            left = request.get("properties", {})
            right = response.get("properties", {})
            if left.keys() != right.keys() or any(
                wire_shape(request.get(key)) != wire_shape(response.get(key))
                for key in request.keys() | response.keys()
                if key not in {"title", "properties"}
            ):
                raise ValueError(f"Cannot merge non-equivalent model pair: {name}")
            for field in left:
                if wire_shape(left[field]) == wire_shape(right[field]):
                    continue
                key = (name, field)
                observed.add(key)
                allowed = DIRECTIONAL_FIELDS.get(key)
                if allowed is None:
                    raise ValueError(f"Unexpected input/output divergence: {name}.{field}")
                direction, request_shape, response_shape = allowed
                decimal = key in _DECIMAL_FIELDS
                if (
                    directional_field_shape(left[field], decimal=decimal) != request_shape
                    or directional_field_shape(right[field], decimal=decimal) != response_shape
                ):
                    raise ValueError(f"Unexpected allowlisted input/output shapes: {name}.{field}")
                if direction == "output":
                    left[field] = right[field]
        target = RUN_INPUT_MODELS.get(name, name)
        if target in schemas:
            if name not in RUN_INPUT_MODELS:
                raise ValueError(f"Conflicting schema: {target}")
            accepted = wire_shape(schemas[target], ("title", "description"))
            submitted = wire_shape(request, ("title", "description"))
            assert isinstance(accepted, dict) and isinstance(submitted, dict)
            if name == "RunConfigurationInput":
                policy = {"$ref": "#/components/schemas/PrivateNetworkAccess"}
                if submitted["properties"].get("private_network_access") != {"anyOf": [policy, _NULL]} or accepted[
                    "properties"
                ].get("private_network_access") != {**policy, "default": "deny"}:
                    raise ValueError("Unexpected submitted/accepted private network access shapes")
                del submitted["properties"]["private_network_access"]
                del accepted["properties"]["private_network_access"]
            if submitted != accepted:
                raise ValueError(f"Cannot unify submitted and accepted options: {target}")
        request["title"] = target
        schemas[target] = request
        merged_names.add(target)

    validate_merged_names(document)
    if observed != DIRECTIONAL_FIELDS.keys():
        stale = ", ".join(f"{name}.{field}" for name, field in sorted(DIRECTIONAL_FIELDS.keys() - observed))
        raise ValueError(f"Stale input/output divergence allowlist: {stale}")
    validate_discriminators(document)
    patch_models = {
        item["patch"]["requestBody"]["content"]["application/json"]["schema"]["$ref"].rsplit("/", 1)[-1]
        for item in document["paths"].values()
        if "patch" in item
    }
    for name in merged_names | patch_models | {name for name in schemas if name.endswith(("Update", "Patch"))}:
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
        "--type-mappings=integer+uint32=u32,integer+uint64=u64",
        "--global-property=apiDocs=false,modelDocs=false,apiTests=false,modelTests=false",
    )
    shutil.copytree(raw / "src", output)
    (output / "lib.rs").rename(output / "mod.rs")
    if "RunEnvironment" in document["components"]["schemas"]:
        model = (output / "models/run_environment.rs").read_text()
        if set(re.findall(r'Some\("([^"]+)"\)\s*=>', model)) != {"fresh", "existing", "none"}:
            raise ValueError("RunEnvironment did not generate the wire discriminator values")
    for path in output.rglob("*.rs"):
        path.write_text(
            path.read_text()
            .replace("crate::models::", "crate::generated::models::")
            .replace("use crate::models;", "use crate::generated::models;")
            .replace("crate::apis::", "crate::generated::apis::")
            .replace("use crate::apis;", "use crate::generated::apis;")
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
    validate_discriminators(document)
    raw_document = document
    document = project_operations(document, overlay)
    with tempfile.TemporaryDirectory(prefix="a13n-codegen-") as temp:
        streams = {
            path.name: json.loads(path.read_text()) for path in sorted((ROOT / "contract").glob("*-stream.schema.json"))
        }
        output = generate(
            merge_models(with_session_models(document, streams["session-stream.schema.json"])), Path(temp)
        )
        nodes, tests = generate_resources(document, output)
        generate_model_exports(document, output)
        generate_wire_tests(raw_document, streams, tests, output)
        generate_public(document, overlay, tests, output)
        cli = Path(temp) / "cli/generated.rs"
        generate_cli(raw_document, nodes, tests, cli)
        run("rustfmt", "--edition", "2024", str(cli))
        module = output / "mod.rs"
        module.write_text(
            module.read_text() + '\n#[cfg(feature = "raw")]\npub mod resources;\npub(crate) mod public_api;\n'
        )
        run(
            "rustfmt",
            "--edition",
            "2024",
            str(module),
            str(output / "etags.rs"),
            str(output / "public_models.rs"),
            str(output / "wire_tests.rs"),
        )
        install(output, TARGET)
        shutil.copy2(cli, ROOT / "a13n-service-cli/src/generated.rs")
        shutil.copy2(cli.with_name("schemas.json"), ROOT / "a13n-service-cli/src/schemas.json")


if __name__ == "__main__":
    main()

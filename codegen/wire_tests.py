"""Compile Rust test cases from the unmodified Service contracts, not generator input."""

import json
import re
from pathlib import Path
from typing import Any

from resource_tests import rust_json
from resources import identifier, pascal

# These flat query unions deliberately use the native query-string codec rather
# than JSON enums. These realtime unions are exercised via the WebSocket API.
QUERY_UNIONS = {"min_duration_seconds", "max_duration_seconds", "min_cost_usd", "max_cost_usd"}
REALTIME_UNIONS = {"MessageInput", "LimitReason"}


def sites(value: Any, path: tuple[str, ...] = ()):
    if isinstance(value, dict):
        if "oneOf" in value and "discriminator" in value:
            yield path, value, "oneOf"
        if sum(branch.get("type") != "null" for branch in value.get("anyOf", [])) > 1:
            yield path, value, "anyOf"
        for key, child in value.items():
            yield from sites(child, (*path, key))
    elif isinstance(value, list):
        for index, child in enumerate(value):
            yield from sites(child, (*path, str(index)))


def resolve(schema: dict, definitions: dict) -> dict:
    if "$ref" in schema:
        return definitions[schema["$ref"].rsplit("/", 1)[-1]]
    return schema


def witness(schema: dict, definitions: dict, depth: int = 0, nonempty: bool = False) -> Any:
    """Choose simple wire values; keep recursive containers finite."""
    if depth > 18:
        raise ValueError(f"Recursive required fixture: {schema}")
    if "$ref" in schema:
        return witness(resolve(schema, definitions), definitions, depth + 1, nonempty)
    if "const" in schema:
        return schema["const"]
    if "enum" in schema:
        return schema["enum"][0]
    for union in ("oneOf", "anyOf"):
        if union in schema:
            branches = schema[union]
            branch = next((arm for arm in branches if arm.get("type") == "null"), branches[0])
            return witness(branch, definitions, depth + 1, nonempty)
    kind = schema.get("type")
    if kind == "object" or "properties" in schema:
        return {
            key: witness(prop, definitions, depth + 1, nonempty and key == "items")
            for key, prop in schema.get("properties", {}).items()
            if key in schema.get("required", []) or "const" in prop
        }
    if kind == "array":
        count = max(schema.get("minItems", 0), int(nonempty))
        return [witness(schema.get("items", {}), definitions, depth + 1) for _ in range(count)]
    if kind == "integer":
        return max(1, int(schema.get("minimum", 1)))
    if kind == "number":
        return max(1.25, schema.get("minimum", 1.25))
    if kind == "boolean":
        return True
    if kind == "null":
        return None
    if kind == "string":
        formats = {
            "date-time": "2026-09-26T00:00:00Z",
            "date": "2026-09-26",
            "uuid": "00000000-0000-4000-8000-000000000001",
            "uri": "https://example.invalid/fixture",
            "ipv4": "192.0.2.1",
            "binary": "dGVzdA==",
        }
        if schema.get("format") in formats:
            return formats[schema["format"]]
        candidates = (
            "value",
            "text",
            "builtin.example",
            "mds_fixture",
            "owner/repo",
            "a" * 64,
            "upl_00000000000000000000000000000000",
            "id_00000000000000000000",
            "0-1",
            "0",
            "1.0.0",
            "PT1S",
            "/file",
        )
        for value in candidates:
            if len(value) >= schema.get("minLength", 0) and re.search(schema.get("pattern", ""), value):
                return value
        raise ValueError(f"No example matches string schema: {schema}")
    return {}


def branch_witness(schema: dict, others: list[dict], definitions: dict) -> Any:
    value = witness(schema, definitions, nonempty=True)
    if isinstance(value, dict):
        properties = resolve(schema, definitions).get("properties", {})
        competing = {key for other in others for key in resolve(other, definitions).get("properties", {})}
        for key, number in value.items():
            prop = resolve(properties.get(key, {}), definitions)
            if prop.get("type") != "integer" or "multipleOf" in prop or not isinstance(number, int):
                continue
            narrower = [
                resolve(other_property, definitions)["multipleOf"]
                for other in others
                if (other_property := resolve(other, definitions).get("properties", {}).get(key))
                and "multipleOf" in resolve(other_property, definitions)
            ]
            if narrower and all(number % step == 0 for step in narrower) and number < prop.get("maximum", number + 1):
                value[key] = number + 1
                break
        # Exercise an actual distinguishing field when a branch otherwise has no
        # required marker. Do not fill every optional field of a recursive model.
        for key in sorted(properties.keys() - competing - value.keys()):
            field = properties[key]
            if field.get("writeOnly") or field.get("format") == "binary":
                continue
            value[key] = witness(field, definitions)
            break
    return value


def enum_models(output: Path) -> dict[str, tuple[str, str]]:
    result = {}
    for file in (output / "models").glob("*.rs"):
        code = file.read_text()
        for index, match in enumerate(re.finditer(r"^pub (?:enum|struct) (\w+)", code, re.M)):
            name = match[1] if index == 0 else f"{file.stem}::{match[1]}"
            result[name] = (file.stem, code)
    return result


def schema_name(name: str, definitions: dict) -> str:
    if name.endswith(("-Input", "-Output")):
        base = name.rsplit("-", 1)[0]
        if base + "-Input" in definitions and base + "-Output" in definitions:
            return base
    return pascal(name)


def union_model(path: tuple[str, ...], variants: dict, definitions: dict, operations: dict) -> str:
    if path[0] == "paths":
        _, route, verb, source, *_ = path
        operation = operations[route, verb]
        if source == "parameters":
            raise ValueError(f"Query union {path} must be covered by its wire codec")
        if source == "responses":
            return operation["op"]["result"].removeprefix("models::")
        param = next((arg for arg in operation["args"] if arg.startswith("body:&models::")), None)
        if param is None:
            raise ValueError(f"No request-body model for {path}")
        return param.removeprefix("body:&models::")
    start = 2 if path[0] == "components" else 1
    name = schema_name(path[start], definitions)
    if len(path) == start + 1:
        return name
    module, code = variants[name]
    if path[start + 1] != "properties":
        raise ValueError(f"Unhandled schema union site {path}")
    field = identifier(path[start + 2])
    match = re.search(rf"^    pub {field}: (.+),$", code, re.M)
    if match is None:
        raise ValueError(f"No Rust field for {path}")
    model = re.search(r"models::(\w+)", match[1])
    return model[1] if model else f"{module}::{match[1]}"


def select_variant(model: str, code: str, index: int, key: str, tag: str | None, value: Any) -> str:
    # A few string-valued schema unions are represented as a flattened Rust enum.
    name = model.rsplit("::", 1)[-1]
    body = code.split(f"pub enum {name} {{", 1)[1].split("\n}", 1)[0]
    if tag is not None:
        match = re.search(
            rf"Some\({re.escape(json.dumps(tag))}\)\s*=>\s*serde_json::from_value\(value\)\s*\.map\(Self::(\w+)\)", code
        )
        if match is None:
            raise ValueError(f"Missing generated dispatch for {model} tag {tag}")
        return f"{match[1]}(_)"
    numbered = f"AnyOf{index}"
    if f"    {numbered}(" in body:
        return f"{numbered}(_)"
    if key != "anyOf" or not isinstance(value, str):
        raise ValueError(f"Unmapped union arm {model} {index}")
    return pascal(value)


def realtime_overlay_tests(schema: dict, definitions: dict, site: int) -> list[str]:
    """Use the discriminator mapping: a schema branch can own more than one tag."""
    discriminator = schema["discriminator"]
    prop = discriminator["propertyName"]
    mapping = discriminator["mapping"]
    if set(mapping.values()) != {branch["$ref"] for branch in schema["oneOf"]}:
        raise ValueError("Realtime OverlayItem discriminator and oneOf disagree")
    lines = [f"#[test] fn wire_{site}() {{", "use a13n::OverlayItem;"]
    for tag, ref in mapping.items():
        payload = witness({"$ref": ref}, definitions)
        payload[prop] = tag
        model = ref.rsplit("/", 1)[-1]
        variant = model.removeprefix("Overlay")
        pattern = f"OverlayItem::{variant}(_)"
        if variant == "Shape":
            pattern = f"OverlayItem::Shape(shape) if shape.kind == a13n::OverlayShapeKind::{pascal(tag)}"
        lines += [
            "{",
            f"let wire: serde_json::Value = {rust_json(payload)};",
            "let parsed: OverlayItem = serde_json::from_value(wire.clone()).unwrap();",
            f"assert!(matches!(&parsed, {pattern}));",
            "assert_eq!(serde_json::to_value(parsed).unwrap(), wire);",
            f"let standalone: a13n::{model} = serde_json::from_value(wire.clone()).unwrap();",
            "assert_eq!(serde_json::to_value(standalone).unwrap(), wire);",
            "let mut absent = wire.clone();",
            f"absent.as_object_mut().unwrap().remove({json.dumps(prop)});",
            "assert!(serde_json::from_value::<OverlayItem>(absent.clone()).is_err());",
            f"assert!(serde_json::from_value::<a13n::{model}>(absent).is_err());",
            "let mut unknown = wire.clone();",
            f'unknown[{json.dumps(prop)}] = serde_json::json!("no-such-wire-tag");',
            "assert!(serde_json::from_value::<OverlayItem>(unknown).is_err());",
            "let mut wrong = wire;",
            f"wrong[{json.dumps(prop)}] = serde_json::json!({json.dumps('label' if tag == 'point' else 'point')});",
            f"assert!(serde_json::from_value::<a13n::{model}>(wrong).is_err());",
            "}",
        ]
    return [*lines, "}"]


def generate_wire_tests(raw: dict, streams: dict, tests: list[dict], output: Path) -> None:
    models = enum_models(output)
    operations = {(test["op"]["path"], test["op"]["verb"]): test for test in tests}
    lines = ["// Generated from raw OpenAPI and stream schemas. Included by tests/integration/wire_unions.rs."]
    inventory = []
    for source, document in {"openapi.json": raw, **streams}.items():
        definitions = document["components"]["schemas"] if source == "openapi.json" else document["$defs"]
        for path, schema, key in sites(document):
            site = [source, *path]
            inventory.append(json.dumps(site))
            if source == "realtime-stream.schema.json" and path == (
                "$defs",
                "DesktopOverlaySnapshot",
                "properties",
                "items",
                "items",
            ):
                lines.extend(realtime_overlay_tests(schema, definitions, len(inventory)))
                continue
            if source == "realtime-stream.schema.json":
                if path[1] not in REALTIME_UNIONS:
                    raise ValueError(f"Unhandled realtime wire union: {path}")
                continue  # The WebSocket tests use both source arms directly.
            if path[0] == "paths" and path[3] == "parameters":
                parameter = document["paths"][path[1]][path[2]]["parameters"][int(path[4])]
                if parameter["name"] not in QUERY_UNIONS:
                    raise ValueError(f"Unhandled query union: {parameter['name']}")
                continue  # The typed URL builders share the numeric/string query codec.
            model = union_model(path, models, definitions, operations)
            branches = [branch for branch in schema[key] if branch.get("type") != "null"]
            lines.append(f"#[test] fn wire_{len(inventory)}() {{")
            lines.append(f"const SITE: &str = {json.dumps(' '.join(site))};")
            for index, branch in enumerate(branches):
                tag = None
                if key == "oneOf":
                    discriminator = schema["discriminator"]
                    tag = next(tag for tag, ref in discriminator["mapping"].items() if ref == branch["$ref"])
                    payload = witness(branch, definitions)
                    payload[discriminator["propertyName"]] = tag
                elif model in {"Price", "CostLimit"} and branch.get("type") == "string":
                    # Exercise decimal-string precision even when the export has no pattern.
                    payload = "0.000000123456789"
                else:
                    others = branches[:index] + branches[index + 1 :]
                    payload = branch_witness(branch, others, definitions)
                if model == "RunMemoryMount":
                    variant_check = ""
                else:
                    variant = select_variant(model, models[model][1], index, key, tag, payload)
                    variant_check = (
                        f'assert!(matches!(&parsed, models::{model}::{variant}), "{{SITE}} arm {index}: {{parsed:?}}");'
                    )
                lines += [
                    "{",
                    f"let wire: serde_json::Value = {rust_json(payload)};",
                    f'let parsed: models::{model} = serde_json::from_value(wire.clone()).unwrap_or_else(|error| panic!("{{SITE}} arm {index}: {{error}}; {{wire}}"));',
                    variant_check,
                    "assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);",
                ]
                if tag is not None:
                    prop = json.dumps(schema["discriminator"]["propertyName"])
                    lines += [
                        "let mut invalid = wire.clone();",
                        f'invalid[{prop}] = serde_json::json!("no-such-wire-tag");',
                        f'assert!(serde_json::from_value::<models::{model}>(invalid).is_err(), "{{SITE}} unknown tag");',
                        "let mut missing = wire;",
                        f"missing.as_object_mut().unwrap().remove({prop});",
                        f'assert!(serde_json::from_value::<models::{model}>(missing).is_err(), "{{SITE}} missing tag");',
                    ]
                    required = [
                        name for name in resolve(branch, definitions).get("required", []) if json.dumps(name) != prop
                    ]
                    if required:
                        key_to_remove = json.dumps(required[0])
                        lines.insert(len(lines) - 3, "let mut absent = wire.clone();")
                        lines.insert(len(lines) - 3, f"absent.as_object_mut().unwrap().remove({key_to_remove});")
                        lines.insert(
                            len(lines) - 3,
                            f'assert!(serde_json::from_value::<models::{model}>(absent).is_err(), "{{SITE}} missing branch field");',
                        )
                lines.append("}")
            lines.append("}")
    lines.append("const SITES: &[&[&str]] = &[" + ",".join("&" + site for site in inventory) + "];")
    (output / "wire_tests.rs").write_text("\n".join(lines) + "\n")

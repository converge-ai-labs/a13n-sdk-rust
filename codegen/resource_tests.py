"""Emit callable dispatch tests alongside the resource graph for automatic sync."""

import json
import math
from pathlib import Path


def sample(schema: dict, schemas: dict, depth: int = 0):
    if depth > 20:
        return None
    if "$ref" in schema:
        return sample(schemas[schema["$ref"].split("/")[-1]], schemas, depth + 1)
    if "const" in schema:
        return schema["const"]
    if "enum" in schema:
        return schema["enum"][0]
    for union in ["oneOf", "anyOf"]:
        if union in schema:
            branches = schema[union]
            return sample(next((s for s in branches if s.get("type") != "null"), branches[0]), schemas, depth + 1)
    kind = schema.get("type")
    if kind == "object" or "properties" in schema:
        return {
            key: sample(prop, schemas, depth + 1)
            for key, prop in schema.get("properties", {}).items()
            if key in schema.get("required", []) or "const" in prop
        }
    if kind == "array":
        return [sample(schema.get("items", {}), schemas, depth + 1) for _ in range(schema.get("minItems", 0))]
    if kind == "integer":
        minimum = schema.get("minimum", 1)
        multiple = int(schema.get("multipleOf", 1))
        return math.ceil(minimum / multiple) * multiple
    if kind == "number":
        return 1
    if kind == "boolean":
        return True
    if kind == "null":
        return None
    if kind == "string":
        return {
            "date-time": "2026-09-26T00:00:00Z",
            "date": "2026-09-26",
            "uuid": "00000000-0000-4000-8000-000000000001",
        }.get(schema.get("format", ""), "test")
    return {}


def rust_json(value) -> str:
    return (
        "serde_json::from_str(" + json.dumps(json.dumps(value, ensure_ascii=False), ensure_ascii=False) + ").unwrap()"
    )


def generate_tests(document: dict, nodes: dict, tests: list, output: Path) -> None:
    # Import lazily: the graph module calls this after its own definitions exist.
    from resources import enum_name, enum_values, identifier, pascal, snake

    schemas = document["components"]["schemas"]
    source = [
        "// Generated dispatch coverage. Included by tests/coverage.rs.",
        "use a13n::{raw::resources::*, UploadFile};",
        "use common::{Reply, server, client};",
    ]
    for test in tests:
        op = test["op"]
        chain = "a13n::raw::resources(&client)"
        current = ""
        expected = op["path"]
        for segment in test["owner"].split("/") if test["owner"] else []:
            if segment.startswith("{"):
                param = next(p for p in op["parameters"] if p["name"] == segment[1:-1])
                schema = param["schema"]
                if enum_values(schema):
                    value = (
                        enum_name(op["path"], param, nodes[test["owner"]]["name"])
                        + "::"
                        + pascal(enum_values(schema)[0])
                    )
                    wire = enum_values(schema)[0]
                elif schema.get("type") == "integer":
                    value, wire = "1", "1"
                else:
                    value, wire = '"id/part"', "id%2Fpart"
                chain += f".at({value})"
                expected = expected.replace(segment, wire)
            else:
                chain += f".{identifier(snake(segment))}()"
            current = f"{current}/{segment}".lstrip("/")
        args = []
        for arg in test["args"]:
            name, typ = arg.split(":", 1)
            if name == "options":
                fields = []
                for declaration in test["fields"]:
                    field, field_type = declaration.removeprefix("pub ").rstrip(",").split(":", 1)
                    if field == "content_type":
                        value = json.dumps(next(iter(op["requestBody"]["content"]))) + ".into()"
                    elif field_type == "String":
                        value = '"test".into()'
                    else:
                        parameter = next((p for p in op["parameters"] if identifier(snake(p["name"])) == field), None)
                        if parameter and enum_values(parameter["schema"]):
                            value = rust_json(enum_values(parameter["schema"])[0])
                        else:
                            value = "Default::default()"
                    fields.append(f"{field}:{value}")
                args.append(typ + "{" + ",".join(fields) + "}")
            elif name == "device_credential":
                args.append('&a13n::Secret::new("device-token")')
            elif name == "file":
                args.append(
                    'UploadFile{name:"sample.bin".into(),content_type:"application/octet-stream".into(),body:vec![1,2,3].into()}'
                )
            elif typ == "reqwest::Body":
                args.append("vec![1,2,3].into()")
            else:
                args.append(
                    "&" + rust_json(sample(op["requestBody"]["content"]["application/json"]["schema"], schemas))
                )
        invoke = f"{chain}.{test['method']}({','.join(args)}).await.unwrap()"
        cases = []
        for code, response in op["responses"].items():
            if not code.startswith("2"):
                continue
            media = response.get("content", {})
            if "application/json" in media:
                reply = f"Reply::json({code},{rust_json(sample(media['application/json']['schema'], schemas))})"
            elif media:
                reply = f"Reply::bytes({code},{json.dumps(next(iter(media)))},vec![1,2,3])"
            else:
                reply = f'Reply::bytes({code},"application/octet-stream",Vec::new())'
            result = "response"
            scoped = any(p["in"] == "header" and p["name"] == "X-Workspace-ID" for p in op["parameters"])
            if op["device_header"]:
                clients = [("a13n::Client::public(&server.url).unwrap()", "None", "None")]
            else:
                clients = [
                    ("client(&server)", "None", 'Some("bearer test-token")'),
                    (
                        'a13n::Client::builder(&server.url).session(Default::default(), || Some("matrix-csrf".into())).workspace("matrix-workspace").build().unwrap()',
                        'Some("matrix-workspace")' if scoped else "None",
                        "None",
                    ),
                ]
            for make_client, workspace, authorization in clients:
                device = 'Some("bearer device-token")' if op["device_header"] else "None"
                cases.append(
                    "{"
                    + f'let mut server=server(|_|{reply}).await;let client={make_client};let response={invoke};assert_eq!({result}.status.as_u16(),{code});assert_eq!({result}.headers["x-request-id"],"req_test");let request=server.requests.recv().await.unwrap();assert_eq!(request.method,{json.dumps(op["verb"].upper())});assert_eq!(request.target.split(\'?\').next().unwrap(),{json.dumps("/prefix" + expected)});'
                    + f'assert_eq!(request.header("x-workspace-id"),{workspace});assert_eq!(request.header("authorization"),{authorization});assert_eq!(request.header("x-a13n-device-credential"),{device});'
                    + (
                        'assert!(request.header("x-csrf-token").is_none());assert!(request.header("cookie").is_none());'
                        if op["device_header"]
                        else ""
                    )
                    + "}"
                )
        source.append(f"#[tokio::test] async fn {snake(op['operationId'])}() {{" + "".join(cases) + "}")
    (output / "resource_tests.rs").write_text("\n".join(source) + "\n")

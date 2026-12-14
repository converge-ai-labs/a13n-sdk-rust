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


def dispatch_shapes(op: dict) -> set[str]:
    """Transport branches covered by one representative operation (not one case per route)."""
    from resources import enum_values, if_match_mode

    parameters = op["parameters"]
    headers = {p["name"] for p in parameters if p["in"] == "header"}
    body = op.get("requestBody", {}).get("content", {})
    shapes = {f"method:{op['verb']}", "workspace:scoped" if "X-Workspace-ID" in headers else "workspace:unscoped"}
    for parameter in parameters:
        schema = parameter["schema"]
        if parameter["in"] == "path":
            kind = "enum" if enum_values(schema) else schema.get("type", "string")
            shapes.add(f"path:{kind}")
        if (
            parameter["in"] == "query"
            and (schema.get("type") == "string" or any(v.get("type") == "string" for v in schema.get("anyOf", [])))
            and not enum_values(schema)
        ):
            shapes.add("query:string")
    if body:
        kind = "json" if "application/json" in body else "multipart" if "multipart/form-data" in body else "binary"
        shapes.add(f"body:{kind}")
    for code, response in op["responses"].items():
        if code.startswith("2") or code == "303":
            shapes.add(f"status:{code}")
            media = response.get("content", {})
            if "application/json" in media:
                shapes.add("response:json")
            elif "text/event-stream" in media:
                shapes.add("response:stream")
            elif media:
                shapes.add("response:binary")
    if op["device_header"]:
        shapes.add(f"device:{op['operationId']}")
    if "If-Match" in headers:
        shapes.add(f"if-match:{if_match_mode(op)}")
    if "Idempotency-Key" in headers:
        shapes.add("idempotency-key")
    return shapes


def representative_tests(tests: list) -> list:
    covered: set[str] = set()
    selected = []
    for test in sorted(tests, key=lambda test: test["op"]["operationId"]):
        shapes = dispatch_shapes(test["op"])
        if shapes - covered:
            selected.append(test)
            covered.update(shapes)
    return selected


def generate_tests(document: dict, nodes: dict, tests: list, output: Path) -> None:
    # Import lazily: the graph module calls this after its own definitions exist.
    from resources import enum_name, enum_values, identifier, pascal, snake

    schemas = document["components"]["schemas"]
    source = [
        "// Generated representative dispatch coverage. Included by tests/integration/coverage.rs.",
        "use a13n::raw::resources::*;",
        "use crate::common::{Reply, server, client};",
    ]
    retry_boundary = False
    for test in representative_tests(tests):
        op = test["op"]
        shapes = dispatch_shapes(op)
        chain = "a13n::raw::resources(&client)"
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
        args = []
        query_checks = []
        header_checks = []
        body_check = ""
        for arg in test["args"]:
            arg_name, typ = arg.split(":", 1)
            if arg_name == "options":
                fields = []
                for declaration in test["fields"]:
                    field, field_type = declaration.removeprefix("pub ").rstrip(",").split(":", 1)
                    param = next((p for p in op["parameters"] if identifier(snake(p["name"])) == field), None)
                    if field == "content_type":
                        mime = json.dumps(next(iter(op["requestBody"]["content"])))
                        value = mime + ".into()"
                        header_checks.append(f'assert_eq!(request.header("content-type"),Some({mime}));')
                    elif (
                        param
                        and field_type in {"String", "Option<String>"}
                        and (param["in"] == "query" or param["name"] in {"If-Match", "Idempotency-Key"})
                    ):
                        name = json.dumps(param["name"])
                        value = '"matrix-stamp".into()'
                        if field_type == "Option<String>":
                            value = f"Some({value})"
                        if param["in"] == "query":
                            query_checks.append(
                                f'assert!(url.query_pairs().any(|(key,value)| key=={name} && value=="matrix-stamp"));'
                            )
                        else:
                            header_checks.append(f'assert_eq!(request.header({name}),Some("matrix-stamp"));')
                    elif field_type == "String":
                        value = '"test".into()'
                    elif param and enum_values(param["schema"]):
                        value = rust_json(enum_values(param["schema"])[0])
                    else:
                        value = "Default::default()"
                    fields.append(f"{field}:{value}")
                args.append(typ + "{" + ",".join(fields) + "}")
            elif arg_name == "device_credential":
                args.append('&a13n::Secret::new("device-token")')
            elif arg_name == "file":
                args.append(
                    'a13n::UploadFile{name:"sample.bin".into(),content_type:"application/octet-stream".into(),body:vec![1,2,3].into()}'
                )
                body_check = (
                    'assert!(request.header("content-type").unwrap().starts_with("multipart/form-data; boundary="));'
                    "assert!(request.body.windows(3).any(|chunk| chunk==[1,2,3]));"
                )
            elif typ == "reqwest::Body":
                args.append("vec![1,2,3].into()")
                body_check = "assert_eq!(request.body,[1,2,3]);"
            else:
                body = rust_json(sample(op["requestBody"]["content"]["application/json"]["schema"], schemas))
                args.append("&" + body)
                expected_body = body.replace("::from_str", "::from_str::<serde_json::Value>", 1)
                body_check = f"assert_eq!(request.json(),{expected_body});"
        invoke = f"{chain}.{test['method']}({','.join(args)}).await"
        cases = []
        for code, response in op["responses"].items():
            if not code.startswith("2") and code != "303":
                continue
            media = response.get("content", {})
            if "application/json" in media:
                reply = f"Reply::json({code},{rust_json(sample(media['application/json']['schema'], schemas))})"
            elif media:
                reply = f"Reply::bytes({code},{json.dumps(next(iter(media)))},vec![1,2,3])"
            else:
                reply = f'Reply::bytes({code},"application/octet-stream",Vec::new())'
            if code == "303":
                reply = (
                    "{let mut reply="
                    + reply
                    + ';reply.headers.push_str("Location: https://example.test/\\r\\n");reply}'
                )
            cases.append(reply)
        if len(cases) == 1:
            open_cases, close_cases = f"let reply={cases[0]};", ""
        else:
            open_cases, close_cases = f"for reply in [{','.join(cases)}] {{", "}"
        if op["device_header"]:
            open_client, close_client = "", ""
            fixture_setup = (
                "let client=a13n::Client::public(&fixture.url).unwrap();let workspace=None;let authorization=None;"
                'let device=Some(concat!("bearer ","device-token"));'
            )
            header_checks.extend(
                ['assert!(request.header("x-csrf-token").is_none());', 'assert!(request.header("cookie").is_none());']
            )
        else:
            open_client, close_client = "for session in [false,true] {let reply=reply.clone();", "}"
            workspace = 'if session {Some("matrix-workspace")} else {None}' if "workspace:scoped" in shapes else "None"
            fixture_setup = (
                'let client=if session {a13n::Client::builder(&fixture.url).session(Default::default(), || Some("matrix-csrf".into())).workspace("matrix-workspace").build().unwrap()} else {client(&fixture)};'
                f'let workspace={workspace};let authorization=if session {{None}} else {{Some(concat!("bearer ","test-token"))}};let device=None;'
            )
        binary_response = op["result"] is None
        response = "mut response" if binary_response else "response"
        response_check = ""
        if binary_response:
            response_check = (
                "let mut body=Vec::new();while let Some(chunk)=response.chunk().await.unwrap() {body.extend_from_slice(&chunk);}"
                "assert_eq!(body,[1,2,3]);"
            )
        if "status:303" in shapes:
            response_check += 'if status==303 {assert_eq!(response.headers["location"],"https://example.test/");}'
        if query_checks:
            query_checks.insert(
                0, 'let url=reqwest::Url::parse(&format!("http://localhost{}",request.target)).unwrap();'
            )
        source.append(
            f"#[tokio::test] async fn {snake(op['operationId'])}() {{"
            f"{open_cases}{open_client}"
            "let status=reply.status;let mut fixture=server(move |_|reply.clone()).await;"
            f"{fixture_setup}let {response}={invoke}.unwrap();"
            'assert_eq!(response.status.as_u16(),status);assert_eq!(response.headers["x-request-id"],"req_test");'
            f"{response_check}let request=fixture.requests.recv().await.unwrap();"
            f"assert_eq!(request.method,{json.dumps(op['verb'].upper())});"
            f"assert_eq!(request.target.split('?').next().unwrap(),{json.dumps('/prefix' + expected)});"
            'assert_eq!(request.header("x-workspace-id"),workspace);assert_eq!(request.header("authorization"),authorization);'
            'assert_eq!(request.header("x-a13n-device-credential"),device);'
            + "".join(query_checks)
            + "".join(header_checks)
            + body_check
            + close_client
            + close_cases
            + "}"
        )
        if not retry_boundary and "idempotency-key" in shapes:
            # The raw graph sends caller keys without retrying failed writes. The authored
            # workflow tests verify retry policy in the higher-level SDK API.
            source.append(
                "#[tokio::test] async fn raw_keyed_write_is_not_retried() {"
                "let mut fixture=server(|_|Reply::json(503,serde_json::json!({}))).await;"
                f"let client=client(&fixture);let response={invoke};"
                "assert!(matches!(response, Err(a13n::Error::Api(error)) if error.status==503));"
                "let request=fixture.requests.recv().await.unwrap();"
                'assert_eq!(request.header("idempotency-key"),Some("matrix-stamp"));'
                "assert!(fixture.requests.try_recv().is_err());}"
            )
            retry_boundary = True
    (output / "resource_tests.rs").write_text("\n".join(source) + "\n")

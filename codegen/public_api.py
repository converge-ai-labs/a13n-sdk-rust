"""Project the wire signatures onto the SDK's owned resource graph."""

import json
import re
from pathlib import Path

from resources import identifier, if_match_mode, pascal, rustdoc, snake, success_statuses

METHODS = {"get", "put", "post", "delete", "options", "head", "patch", "trace"}


def validate_overlay(document: dict, overlay: dict) -> None:
    operations = {
        operation["operationId"]: (path, method, item, operation)
        for path, item in document["paths"].items()
        for method, operation in item.items()
        if method in METHODS
    }
    policies = overlay["operations"]
    excluded = overlay["excluded"]
    covered = policies.keys() | excluded.keys()
    if operations.keys() != covered or policies.keys() & excluded.keys():
        raise ValueError(f"Overlay drift: missing {operations.keys() - covered}, extra {covered - operations.keys()}")
    slots: set[tuple[tuple[str, ...], str]] = set()
    roots: set[str] = set()
    top_methods: set[str] = set()
    for name, (path, method, item, operation) in operations.items():
        policy = excluded[name] if name in excluded else policies[name]
        if (policy["path"], policy["method"]) != (path, method.upper()):
            raise ValueError(f"Overlay route drift: {name}")
        if name in excluded:
            continue
        node = tuple(policy["node"])
        slot = (node, policy["sdk_method"])
        if slot in slots:
            raise ValueError(f"Overlay method collision: {slot}")
        slots.add(slot)
        if node:
            roots.add(node[0])
        else:
            top_methods.add(policy["sdk_method"])
        params = item.get("parameters", []) + operation.get("parameters", [])
        headers = {p["name"].lower() for p in params if p["in"] == "header"}
        if (
            [segment for segment in node if segment.startswith("{")] != re.findall(r"\{[^}]+\}", path)
            or success_statuses(operation) != sorted(policy["success_statuses"])
            or if_match_mode(operation) != policy["if_match"]
            or retry_policy(method, operation, "idempotency-key" in headers) != policy["retry"]
            or policy["idempotency_key"] != ("idempotency-key" in headers)
            or policy["workspace_scoped"] != ("x-workspace-id" in headers)
        ):
            raise ValueError(f"Overlay wire policy drift: {name}")
    if roots != set(overlay["top_level_resources"]) or top_methods != set(overlay["top_level_methods"]):
        raise ValueError("Overlay top-level taxonomy drift")


def retry_policy(method: str, operation: dict, keyed: bool) -> str:
    if operation.get("x-a13n-retry") == "none":
        return "none"
    if method == "get":
        return "safe_read"
    if method == "post" and operation.get("x-a13n-safe-repeat") is True:
        return "idempotent_keyed_post" if keyed else "safe_repeat_post"
    return "none"


def retry_after_header(operation: dict, document: dict) -> bool:
    response = operation["responses"].get("429", {})
    if "$ref" in response:
        response = document["components"]["responses"][response["$ref"].rsplit("/", 1)[-1]]
    return any(name.lower() == "retry-after" for name in response.get("headers", {}))


def node_type(node: tuple[str, ...]) -> str:
    if not node:
        return "Client"
    return "".join("Handle" if n.startswith("{") else pascal(n) for n in node)


def generate_public(document: dict, overlay: dict, raw_tests: list[dict], output: Path) -> None:
    policies = overlay["operations"]
    schemas = document["components"]["schemas"]
    nodes: dict[tuple[str, ...], dict[str, str]] = {(): {}}
    pending: list[str] = []
    for test in raw_tests:
        op = test["op"]
        operation = op["operationId"]
        policy = policies[operation]
        node = tuple(policy["node"])
        name = policy["sdk_method"]
        assert isinstance(name, str), (operation, name)
        for i, segment in enumerate(node):
            parent, child = node[:i], node[: i + 1]
            target = node_type(child)
            source = "Binding::root(self.clone())" if not parent else "self.0.clone()"
            if segment.startswith("{"):
                parameter = op["signature"][snake(segment[1:-1])]
                ty = "impl Into<String>" if parameter == "&str" else parameter
                value = "id.into()" if parameter == "&str" else "id.to_string()"
                method = "handle"
                definition = f"pub fn handle(&self,id:{ty})->{target} {{{target}(self.0.select({value}))}}"
            else:
                method = identifier(snake(segment))
                definition = f"pub fn {method}(&self)->{target} {{{target}({source})}}"
            children = nodes.setdefault(parent, {})
            if method in children and children[method] != definition:
                raise ValueError(f"SDK child collision: {child}")
            children[method] = definition
            nodes.setdefault(child, {})
        builder = pascal(operation) + "Request"
        public_name = {
            "resume_run": "resume_request",
            "session_stream": "stream_request",
            "thread_stream": "stream_request",
        }.get(operation, name)
        source = "self.clone(), Vec::new()" if not node else "self.0.client.clone(), self.0.ids.clone()"
        statuses = success_statuses(op)
        retry = pascal(policy["retry"])
        mode = {"required": "Required", "conditional": "Optional", "none": "None"}[if_match_mode(op)]
        retry_after = str(retry_after_header(op, document)).lower()
        required = [
            p["name"]
            for p in op["parameters"]
            if p.get("required") and p["in"] != "path" and p["name"] not in {"Idempotency-Key", "X-Workspace-ID"}
        ]
        if any(field.startswith("pub content_type:") for field in test["fields"]) and "Content-Type" not in required:
            required.append("Content-Type")
        request = (
            f"Request::new({source}, Operation {{ name:{json.dumps(operation)}, method: reqwest::Method::{policy['method']},"
            f" path:{json.dumps(policy['path'])}, statuses:&{statuses}, retry:Retry::{retry}, if_match:Match::{mode},"
            f" workspace:{str(policy['workspace_scoped']).lower()}, retry_after:{retry_after}, required:&{json.dumps(required)} }})"
        )
        args = []
        for argument in test["args"]:
            if argument.startswith("options:"):
                continue
            if argument.startswith("device_credential:"):
                args.append("device_credential:impl Into<crate::Secret>")
                request += f".device_credential({json.dumps(op['device_header'])},device_credential.into())"
            elif argument.startswith("body:&"):
                args.append(argument.replace("body:&", "body:"))
                request += ".json(&body)"
            elif argument.startswith("file:"):
                args.append("file:UploadFile")
                request += ".multipart(file)"
            else:
                args.append(argument)
                request += ".binary(body)"
        detailed = {"get_run": "RunView", "get_inbox_entry": "EntryView"}.get(operation)
        if detailed:
            request += '.with_query("view", "detailed")'
        output_type = f"models::{detailed}" if detailed else op["result"] or "BinaryResponse"
        raw = "send_binary" if op["result"] is None else "send_json"
        private = operation in {"session_stream", "thread_stream"}
        abi = "pub(crate)" if private else "pub"
        description = op.get("summary", "Perform this Service operation.") + "."
        if mode == "Required":
            description += " Set `.if_match(etag)` before sending."
        if public_name in nodes[node]:
            raise ValueError(f"Rust method or child collision: {node}.{public_name}")
        nodes[node][public_name] = rustdoc(description) + (
            f"{abi} fn {identifier(public_name)}(&self{',' if args else ''}{','.join(args)})->{builder} "
            f"{{{builder}({request})}}"
        )
        send_body = f"self.0.{raw}().await"
        receipt_methods = []
        if output_type == "models::Submitted":
            output_type = "crate::InboxEntryHandle"
            thread = "Some(thread.as_str())" if "{thread_id}" in node else "None"
            entry = "Some(entry.as_str())" if "{entry_id}" in node else "None"
            target = "let thread=self.0.id(0).to_owned();" if thread != "None" else ""
            target += "let entry=self.0.id(1).to_owned();" if entry != "None" else ""
            public_receipt = operation in {"create_thread", "submit_message", "fork_run"}
            receipt_body = (
                target
                + "self.0.send_json_checked(move |value| "
                + f"crate::InboxEntryHandle::valid_receipt(value,{thread},{entry})).await"
            )
            receipt_methods.append(
                "/// Submit once and return the validated Service receipt with HTTP metadata.\n"
                + ("pub " if public_receipt else "")
                + "async fn send_receipt(self)->Result<RawResponse<models::Submitted>,Error> "
                + f"{{ {receipt_body} }}"
            )
            send_body = (
                "let client=self.0.client().clone();let response=self.send_receipt().await?;"
                + "let value=crate::InboxEntryHandle::bind(&client,response.value);"
                + "Ok(RawResponse::new(response.status,response.headers,value))"
            )
        if operation == "resume_run":
            receipt_methods.append(
                "/// Resume once and return the validated successor Run with HTTP metadata.\n"
                "pub async fn send_receipt(self)->Result<RawResponse<models::RunView>,Error> {"
                "let predecessor=self.0.id(0).to_owned();"
                "self.0.send_json_checked(move |run:&models::RunView|"
                "!run.id.is_empty() && run.id != predecessor && !run.thread_id.is_empty()).await }"
            )
            send_body = "self.send_receipt().await"
        methods = [
            f"pub async fn send_raw(self)->Result<RawResponse<{output_type}>,Error> {{ {send_body} }}",
            *receipt_methods,
        ]
        if operation not in {"session_stream", "thread_stream"}:
            methods.append("pub fn timeout(mut self,timeout:Duration)->Self { self.0.timeout=Some(timeout);self }")
        for param in op["parameters"]:
            field = snake(param["name"])
            location = param["in"]
            if location == "path" or field == "x_workspace_id" or (detailed and field == "view"):
                continue
            typ = op["signature"][field]
            if typ.startswith("Option<"):
                typ = typ[7:-1]
            api_typ, expr = ("impl Into<String>", "value.into()") if typ == "&str" else (typ, "value")
            target = "header" if location == "header" else "query"
            methods.append(
                f"pub fn {identifier(field)}(mut self,value:{api_typ})->Self "
                f"{{self.0.{target}({json.dumps(param['name'])},{expr});self}}"
            )
        if any(field.startswith("pub content_type:") for field in test["fields"]) and not any(
            p["name"].lower() == "content-type" for p in op["parameters"]
        ):
            methods.append(
                'pub fn content_type(mut self,value:impl Into<String>)->Self { self.0.header("Content-Type",value.into());self }'
            )
        if policy["pagination"] in {"cursor", "hybrid"}:
            response = next(
                r["content"]["application/json"]["schema"]
                for status, r in op["responses"].items()
                if status.startswith("2") and r.get("content")
            )
            variants = response.get("anyOf", [response])
            pages = [schemas[v["$ref"].split("/")[-1]] for v in variants]
            item_variants: list[tuple[int, str, str]] = []
            for i, page in enumerate(pages):
                props = page["properties"]
                if "items" not in props:
                    continue
                page_name = variants[i]["$ref"].split("/")[-1]
                page_file = re.sub(r"(?<!^)(?=[A-Z])", "_", page_name).lower()
                model = (output / "models" / f"{page_file}.rs").read_text()
                field = re.search(r"pub items: Vec<models::(\w+)>", model)
                assert field is not None, (operation, page_name)
                item = field[1]
                cursor = (
                    "page.next_cursor.clone()" + ("" if "next_cursor" in page.get("required", []) else ".flatten()")
                    if "next_cursor" in props
                    else "None"
                )
                item_variants.append((i, item, cursor))
            item_names = list(dict.fromkeys(item for _, item, _ in item_variants))
            if len(item_names) > 1:
                item_type = pascal(operation) + "Item"
                pending.append(
                    f"#[derive(Clone,Debug)] #[non_exhaustive] pub enum {item_type} {{"
                    + ",".join(f"{pascal(t)}(models::{pascal(t)})" for t in item_names)
                    + "}"
                )
            else:
                item_type = "models::" + pascal(item_names[0])
            if len(variants) == 1:
                item_projection = "page.items"
                cursor_projection = item_variants[0][2]
            else:
                items, cursors = [], []
                for i, item, cursor in item_variants:
                    values = (
                        "page.items"
                        if len(item_names) == 1
                        else f"page.items.into_iter().map({item_type}::{pascal(item)}).collect()"
                    )
                    items.append(f"{output_type}::AnyOf{i}(page)=>{values}")
                    binding = "_" if cursor == "None" else "page"
                    cursors.append(f"{output_type}::AnyOf{i}({binding})=>{cursor}")
                if len(item_variants) < len(variants):
                    items.append("_=>Vec::new()")
                    cursors.append("_=>None")
                item_projection = "match page {" + ",".join(items) + "}"
                cursor_projection = "match page {" + ",".join(cursors) + "}"
            cursor_fn = f"|page: &{output_type}| {cursor_projection}"
            methods += [
                "/// Read one cursor page per poll, preserving the page and its continuation.\n"
                f"pub fn pages(self)->impl Stream<Item=Result<{output_type},Error>> + Send + 'static "
                f"{{ paginate_pages(self.0, {cursor_fn}) }}",
                f"pub fn all(self)->impl Stream<Item=Result<{item_type},Error>> + Send + 'static "
                f"{{ paginate(self.0, |page: {output_type}| {item_projection}, {cursor_fn}) }}",
            ]
            all_name = "list_all" if name in {"list", "get"} else f"{name}_all"
            nodes[node][all_name] = (
                "/// Lazily read all cursor pages, including empty pages with a continuation.\n"
                f"pub fn {all_name}(&self)->impl Stream<Item=Result<{item_type},Error>> + Send + 'static {{self.{identifier(public_name)}().all()}}"
            )
        pending.append(
            f'#[must_use = "a request must be awaited or sent"] {abi} struct {builder}(pub(crate) Request);'
            + f"impl {builder} {{"
            + "\n".join(methods)
            + "}"
            + f"impl IntoFuture for {builder} {{type Output=Result<{output_type},Error>;type IntoFuture=BoxFuture<'static,Self::Output>;"
            + "fn into_future(self)->Self::IntoFuture {Box::pin(async move {Ok(self.send_raw().await?.value)})}}"
        )
    names = [node_type(node) for node in nodes]
    if len(names) != len(set(names)):
        raise ValueError("SDK resource type collision")
    lines = [
        "// Generated by codegen/public_api.py. Do not edit.",
        "use crate::{Client, Error, BinaryResponse, UploadFile, generated::models, request::*};",
        "use futures_util::{Stream, future::BoxFuture};",
        "use std::{future::IntoFuture, time::Duration};",
        *pending,
    ]
    for node, methods in nodes.items():
        ty = node_type(node)
        if node:
            lines.append(f"#[derive(Clone)] pub struct {ty}(pub(crate) Binding);")
        lines.append(f"impl {ty} {{" + "\n".join(methods.values()) + "}")
    (output / "public_api.rs").write_text("\n".join(lines) + "\n")


def generate_model_exports(document: dict, output: Path) -> None:
    mod = (output / "models/mod.rs").read_text()
    lines = [
        line.replace("pub use self::", "pub use crate::generated::models::")
        for line in mod.splitlines()
        if line.startswith("pub use self::")
    ]
    # Expose the variant namespaces of struct-scoped enums, without exposing the wire module itself.
    lines += [
        line.replace("pub mod ", "pub use crate::generated::models::")
        for line in mod.splitlines()
        if line.startswith("pub mod ") and line != "pub mod submitted;"
    ]
    (output / "public_models.rs").write_text("\n".join(lines) + "\n")
    etags = []
    for name, schema in document["components"]["schemas"].items():
        fields = schema.get("properties", {})
        key = "key" if name == "Model" else "id"
        if fields.get("version", {}).get("type") == "integer" and key in fields and name != "AppPlugins":
            etags.append(
                f'impl crate::generated::models::{pascal(name)} {{ /// Compute the Service strong entity tag.\n pub fn etag(&self)->String {{format!("\\"{{}}:{{}}\\"",self.{key},self.version)}} }}'
            )
    (output / "etags.rs").write_text("\n".join(etags) + "\n")

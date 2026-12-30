"""Exercise a copied CLI binary against an explicitly configured disposable Service.

This optional acceptance suite creates and updates fixture resources. It uses only
CLI subprocesses, not the SDK or direct HTTP calls. Supply A13N_SERVICE_URL,
A13N_API_KEY and agent IDs from the disposable runner (optional A13N_CA_BUNDLE). Build the CLI first or pass --binary. No registry is contacted.
"""

import argparse
import json
import os
import shutil
import subprocess
import tempfile
import time
import uuid
from collections.abc import Callable
from decimal import Decimal
from pathlib import Path
from selectors import EVENT_READ, DefaultSelector
from typing import Any
from urllib.parse import parse_qs, urlsplit

ROOT = Path(__file__).resolve().parents[1]


def required(name: str) -> str:
    value = os.environ.get(name)
    if not value:
        raise SystemExit(f"The disposable fixture must provide {name}")
    return value


def session_snapshot_ready(frames: list[dict[str, Any]], thread: str, run: str) -> bool:
    """Initial Items follow a current Run, not the last already sealed Run."""
    if not frames:
        return False
    assert frames[0]["type"] == "thread" and frames[0]["data"]["thread"]["id"] == thread
    state = frames[0]["data"]
    if state["current_run"] is None:
        assert state["last_run"] is not None and state["last_run"]["id"] == run
        return True
    assert state["current_run"]["id"] == run
    return any(
        frame["type"] == "items" and frame["data"]["thread_id"] == thread and frame["data"]["run_id"] == run
        for frame in frames[1:]
    )


def exercise_budgets(call: Callable[..., dict[str, Any]]) -> None:
    def budgets(*args: str, **kwargs: Any) -> dict[str, Any]:
        return call("budgets", *args, **kwargs)

    created = budgets(
        "create",
        body={
            "scope": "workspace",
            "period": "month",
            "metric": "usd",
            "mode": "notify",
            "limit_amount": "25.50",
            "warning_percent": 80,
        },
        include_meta=True,
    )
    budget_id = created["data"]["id"]
    deleted = False
    try:
        assert created["status"] == 201 and created["etag"]
        assert Decimal(created["data"]["limit_amount"]) == Decimal("25.50")
        page = budgets("list", "--scope", "workspace", "--limit", "10")
        assert any(item["id"] == budget_id for item in page["items"])
        current = budgets("get", budget_id, include_meta=True)
        assert current["etag"] == created["etag"] and current["data"]["warning_percent"] == 80
        updated = budgets(
            "update",
            budget_id,
            "--if-match",
            current["etag"],
            body={"limit_amount": 50, "warning_percent": None},
            include_meta=True,
        )
        assert updated["etag"] and updated["etag"] != current["etag"]
        assert Decimal(updated["data"]["limit_amount"]) == Decimal(50)
        assert updated["data"]["warning_percent"] is None
        reset = budgets("reset", budget_id, "--if-match", updated["etag"], include_meta=True)
        assert reset["etag"] and reset["etag"] != updated["etag"]
        assert reset["data"]["last_reset_at"] is not None
        budgets("delete", budget_id, "--if-match", updated["etag"], expected_error=412)
        removed = budgets("delete", budget_id, "--if-match", reset["etag"], include_meta=True)
        deleted = True
        assert removed["status"] == 204
        budgets("get", budget_id, expected_error=404)
    finally:
        if not deleted:
            current = budgets("get", budget_id, include_meta=True)
            budgets("delete", budget_id, "--if-match", current["etag"])


def offline(source: Path) -> None:
    """Exercise the copied executable against a bounded local TCP origin only."""
    import socket
    import threading

    captured: list[tuple[str, str, Any]] = []
    native_item = {
        "changes": [
            {
                "op": "update",
                "id": "i",
                "fields": {"state": "waiting", "ended_at": None},
                "set": {"memory_sources": [{"kind": "record", "memory": "notes", "status": "recalled"}]},
            }
        ]
    }
    native_event = {
        "type": "TOOL_CALL_RESULT",
        "subagentRunId": "child",
        "content": [
            {"type": "text", "text": "child"},
            {
                "type": "binary",
                "mimeType": "video/mp4",
                "url": "https://media.example/clip.mp4",
                "source": {"kind": "file", "path": "clip.mp4"},
            },
        ],
        "future": None,
    }
    scratch = ROOT / "tmp"
    scratch.mkdir(exist_ok=True)
    with (
        tempfile.TemporaryDirectory(prefix="a13n-cli-offline-", dir=scratch) as name,
        socket.create_server(("127.0.0.1", 0)) as listener,
    ):
        listener.settimeout(10)
        directory = Path(name)
        binary = directory / source.name
        shutil.copy2(source, binary)
        assert binary.read_bytes() == source.read_bytes()
        base = f"http://127.0.0.1:{listener.getsockname()[1]}"
        failures: list[Exception] = []
        schema_result = subprocess.run(
            [str(binary), "models", "create", "--schema"],
            capture_output=True,
            check=True,
            timeout=8,
        )
        schemas = json.loads(schema_result.stdout)["components"]["schemas"]

        def sample(schema: dict[str, Any]) -> Any:
            if "$ref" in schema:
                return sample(schemas[schema["$ref"].rsplit("/", 1)[1]])
            if "const" in schema:
                return schema["const"]
            if "enum" in schema:
                return schema["enum"][0]
            for union in ("anyOf", "oneOf"):
                if union in schema:
                    return sample(next(part for part in schema[union] if part.get("type") != "null"))
            kind = schema.get("type")
            if kind == "object":
                return {key: sample(schema["properties"][key]) for key in schema.get("required", [])}
            if kind == "array":
                return []
            if kind in ("integer", "number"):
                return 1
            if kind == "boolean":
                return True
            if kind == "null":
                return None
            return "2026-10-06T00:00:00Z" if schema.get("format") == "date-time" else "native"

        window = sample(schemas["RunItems"])
        window["complete"] = True
        window["run"]["id"] = "r"
        window["items"] = []
        for ordinal in range(6, 10):
            item = sample(schemas["Item"])
            item.update({"id": f"i{ordinal}", "ordinal": ordinal})
            window["items"].append(item)

        frozen_mounts = [
            {"name": "legacy", "memory_id": "m", "access": "read", "recall": False},
            {
                "name": "shared",
                "memory_id": "m",
                "access": "write",
                "roots": ["global/", "sessions/s/"],
                "space_id": "space",
            },
        ]
        png = bytes([137, 80, 78, 71, 13, 10, 26, 10, 0, 255, 128])

        request_count = 75

        def serve() -> None:
            agent = sample(schemas["Agent"])
            agent.update({"id": "patch-target", "description": "preserve me"})
            budget = sample(schemas["Budget"])
            budget.update(id="bgt_fixture", workspace_id="path-default", version=0, last_reset_at=None)
            budget_deleted = False
            try:
                for _ in range(request_count):
                    connection, _ = listener.accept()
                    with connection:
                        connection.settimeout(5)
                        data = b""
                        while b"\r\n\r\n" not in data:
                            part = connection.recv(4096)
                            assert part, "Incomplete offline request"
                            data += part
                        headers, body = data.split(b"\r\n\r\n", 1)
                        length = next(
                            (
                                int(line.split(b":", 1)[1])
                                for line in headers.split(b"\r\n")
                                if line.lower().startswith(b"content-length:")
                            ),
                            0,
                        )
                        while len(body) < length:
                            part = connection.recv(4096)
                            assert part, "Incomplete offline body"
                            body += part
                        method, path, _ = headers.split(b"\r\n", 1)[0].decode().split()
                        captured.append((method, path, json.loads(body) if body else None))
                        status = 409
                        content_type = "application/json"
                        response_headers = ""
                        response: Any = {
                            "error": {
                                "code": "conflict",
                                "message": "capture",
                                "details": {"reason": "run_configuration_immutable"},
                                "request_id": None,
                            }
                        }
                        if path == "/api/v1/budgets/bgt_blocked":
                            response["error"]["details"] = {
                                "kind": "budget",
                                "reason": "budget_exceeded",
                                "resets_at": "2027-01-01T00:00:00Z",
                                "internal": "do not export arbitrary details",
                            }
                        elif path.startswith("/api/v1/budgets"):
                            assert b"x-workspace-id:" not in headers.lower()
                            assert b"authorization: bearer " in headers.lower()
                            target = urlsplit(path)
                            if target.path == "/api/v1/budgets" and method == "POST":
                                payload = captured[-1][2]
                                assert payload["limit_amount"] == "25.50"
                                budget.update(payload, version=1)
                                status, response = 201, budget
                            elif target.path == "/api/v1/budgets" and method == "GET":
                                assert parse_qs(target.query) == {"scope": ["workspace"], "limit": ["10"]}
                                status, response = 200, {"items": [budget], "next_cursor": None}
                            else:
                                assert target.path in {
                                    "/api/v1/budgets/bgt_fixture",
                                    "/api/v1/budgets/bgt_fixture/reset",
                                }
                                required_tag = f'if-match: "bgt_fixture:{budget["version"]}"'.encode()
                                if method == "GET" and not budget_deleted:
                                    status, response = 200, budget
                                elif method == "GET":
                                    status, response["error"]["code"] = 404, "not_found"
                                elif method == "DELETE" and required_tag not in headers.lower():
                                    assert b'if-match: "bgt_fixture:2"' in headers.lower()
                                    status, response["error"]["code"] = 412, "precondition_failed"
                                else:
                                    assert required_tag in headers.lower()
                                    if method == "PATCH":
                                        assert captured[-1][2] == {"limit_amount": 50, "warning_percent": None}
                                        budget.update(limit_amount="50", warning_percent=None, version=2)
                                        status, response = 200, budget
                                    elif method == "POST":
                                        assert target.path.endswith("/reset") and not body
                                        budget.update(last_reset_at="2026-12-16T00:00:00Z", version=3)
                                        status, response = 200, budget
                                    else:
                                        assert method == "DELETE" and not body
                                        budget_deleted = True
                                        status, response = 204, b""
                            if response is budget:
                                response_headers = f'ETag: "bgt_fixture:{budget["version"]}"\r\n'
                        if path in {"/api/v1/provider-types/model", "/api/v1/model-catalog?limit=1"}:
                            assert b"x-workspace-id:" not in headers.lower()
                            assert b"authorization: bearer " in headers.lower()
                            status = 200
                            kind = "ProviderTypePage" if "provider-types" in path else "ModelCatalogPage"
                            response = sample(schemas[kind])
                        if path == "/api/v1/traces?skill_available=fixture":
                            assert b"x-workspace-id:" not in headers.lower()
                            status, response = 200, sample(schemas["SpanPage"])
                        if method == "PATCH" and path == "/api/v1/agents/patch-target":
                            update = captured[-1][2]
                            assert b'if-match: "patch-target:1"' in headers.lower()
                            if update.get("name") == "":
                                status, response = (
                                    400,
                                    {
                                        "error": {
                                            "code": "invalid_argument",
                                            "message": "Request validation failed",
                                            "details": {
                                                "fields": [{"field": "body.name", "reason": "string_too_short"}]
                                            },
                                            "request_id": None,
                                        }
                                    },
                                )
                            else:
                                agent.update(update)
                                if "description" in update and update["description"] is None:
                                    agent["description"] = ""
                                status, response = 200, agent
                        if method == "POST" and path == "/api/v1/schedules/s/archive":
                            assert b'if-match: "s:1"' in headers.lower()
                            response = sample(schemas["Schedule"])
                            response.update(
                                {
                                    "id": "s",
                                    "state": "archived",
                                    "schedule": {"type": "cron", "expression": "0 0 * * *", "timezone": "UTC"},
                                }
                            )
                            response["invocation"].update(
                                {"agent_revision_id": None, "payload": {"content": [{"type": "text", "text": "Run"}]}}
                            )
                            status = 200
                        if method == "POST" and path == "/api/v1/assets/a/retire":
                            assert b'if-match: "a:1"' in headers.lower()
                            response = sample(schemas["Asset"])
                            response.update({"id": "a", "retired_at": "2026-10-06T00:00:00Z"})
                            status = 200
                        if path.startswith("/api/v1/runs/summary?sealed_after="):
                            status, response = 200, {"total": 1, "groups": [], "omitted_groups": 0}
                        if path == "/api/v1/threads/t/browsers":
                            status, response = 200, {"items": []}
                        if path == "/api/v1/connections?archive_view=archived":
                            archived = sample(schemas["Connection"])
                            archived.update(
                                {"id": "c", "type": "mcp", "config": {"url": "http://model:8080/mcp"}, "archived": True}
                            )
                            status, response = 200, {"items": [archived], "next_cursor": None}
                        if path == "/api/v1/models/native/pricing":
                            status, response = 200, {"status": "missing", "effective_pricing": None, "source": None}
                        if path.startswith("/api/v1/cloudflare-deployments?"):
                            assert parse_qs(urlsplit(path).query)["limit"] == ["1"]
                            status, response = (
                                200,
                                {
                                    "available": True,
                                    "items": [],
                                    "next_cursor": "next" if "cursor=first" in path else None,
                                },
                            )
                        if method == "POST" and path == "/api/v1/agents/patch-target/revisions":
                            status, response = (
                                422,
                                {
                                    "error": {
                                        "code": "invalid_skill_policy",
                                        "message": "Invalid skill policy",
                                        "details": {},
                                        "request_id": None,
                                    }
                                },
                            )
                        if path == "/api/v1/usage/context?record_id=record":
                            status, response = 200, None
                        if path == "/api/v1/environments/e/desktop-control":
                            status, response = (
                                200,
                                {
                                    "id": "e",
                                    "version": 1,
                                    "generation": 1,
                                    "episode": 0,
                                    "control": "automation",
                                    "controller_id": None,
                                    "controller_thread_id": None,
                                    "expires_at": None,
                                    "failure": None,
                                },
                            )
                        if path.startswith("/api/v1/model-providers/"):
                            status = 200
                            response = {"provider_id": "p", "state": "disconnected"}
                            if path.endswith("/authorize"):
                                response = {
                                    "attempt_id": "attempt",
                                    "method": "manual_callback",
                                    "authorization_url": "https://provider.example/authorize",
                                    "expires_at": "2026-10-01T12:00:00Z",
                                }
                            elif path.endswith("/models"):
                                response = [{"slug": "native", "display_name": "Native"}]
                            elif method == "DELETE":
                                response = {"local_tokens_cleared": True, "revocation_confirmed": None}
                        if path.startswith("/api/v1/runs/r/items?"):
                            query = parse_qs(urlsplit(path).query)
                            status = 200
                            response = json.loads(json.dumps(window))
                            if "before" in query or "after" in query:
                                response["items"] = response["items"][:2]
                            if "before" in query and "after" in query:
                                status = 400
                                response = {"error": {"code": "invalid_argument", "message": "exclude before/after"}}
                        if path == "/api/v1/runs/r/contents/c":
                            status = 200
                            response = {
                                "id": "c",
                                "media_type": "application/json",
                                "value": {"z": False, "a": [None, 0]},
                                "truncated": False,
                            }
                        if path == "/api/v1/sessions/s/message-authors?entry_id=e&entry_id=other":
                            status = 200
                            response = {
                                "items": [
                                    {
                                        "entry_id": "e",
                                        "principal_id": "p",
                                        "principal": None,
                                        "submitted_at": "2026-10-13T00:00:00Z",
                                    }
                                ]
                            }
                        if path == "/api/v1/memory-spaces":
                            status, response = 201, sample(schemas["MemorySpace"])
                            response.update({"id": "space", "enabled": False, "always_load": []})
                        if path == "/api/v1/memory-spaces/space/organizations":
                            status, response = 202, {"pending": True, "processed_seq": 0, "history_gap": False}
                        if path == "/api/v1/sessions/s":
                            status, response = 200, sample(schemas["SessionView"])
                            response["memory"] = {"enabled": False, "spaces": []}
                            response["labels"] = {}
                            if method == "PATCH":
                                assert b'if-match: "session:2"' in headers.lower()
                        if path == "/api/v1/runs/r":
                            status, response = 200, sample(schemas["RunView"])
                            response["memory_mounts"] = frozen_mounts
                        if path == "/api/v1/runs/r/agent":
                            status, response = 200, sample(schemas["RunAgent"])
                        if path == "/api/v1/runs/r/attempts/attempt":
                            status, response = 200, sample(schemas["AttemptView"])
                        if path == "/api/v1/usage/records/record/metrics":
                            status, response = (
                                200,
                                {
                                    "time_to_first_chunk_seconds": None,
                                    "request_duration_seconds": 0.0,
                                    "output_tokens_per_second": None,
                                },
                            )
                        if path == "/api/v1/environments/env%20%2F/computer/check":
                            status, response = (
                                200,
                                {
                                    "status": "not_ready",
                                    "display_count": 0,
                                    "observe_ready": False,
                                    "input_ready": False,
                                    "operations": [],
                                },
                            )
                        if path == "/api/v1/runs/r/images/image%20%2F":
                            status, content_type, response = 200, "image/png", png
                        if path == "/api/v1/threads/t/environments/work":
                            assert b'if-match: "thread:2"' in headers.lower()
                            status, response = 200, sample(schemas["MountView"])
                            response["permission_ceiling"] = {"operations": []}
                        if path.endswith("/stream"):
                            status = 200
                            content_type = "text/event-stream"
                            response = (
                                "event: delta\nid: 100-1\ndata: "
                                + json.dumps(
                                    {
                                        "run_id": "root",
                                        "attempt": 1,
                                        "sequence": 1,
                                        "event": native_event,
                                        "item": native_item,
                                    }
                                )
                                + "\n\n"
                            )
                        if path == "/api/v1/sessions/s/stream":
                            assert b"last-event-id:" not in headers.lower()
                            state = {
                                "thread": sample(schemas["ThreadView"]),
                                "current_run": None,
                                "last_run": None,
                                "entries": [],
                            }
                            frames = [
                                ("thread", state),
                                (
                                    "items",
                                    {
                                        "thread_id": "t",
                                        "run_id": "r",
                                        "first": 6,
                                        "items": [],
                                        "complete": True,
                                    },
                                ),
                                (
                                    "delta",
                                    {
                                        "thread_id": "t",
                                        "run_id": "r",
                                        "attempt": 1,
                                        "sequence": 2,
                                        "event": native_event,
                                        "item": native_item,
                                    },
                                ),
                                ("gap", {"thread_id": "t", "run_id": "r"}),
                            ]
                            response = "event: future\ndata: not-json\n\n" + "".join(
                                f"event: {kind}\ndata: {json.dumps(value)}\n\n" for kind, value in frames
                            )
                        if path == "/api/v1/sessions/sealed/stream":
                            state = {
                                "thread": sample(schemas["ThreadView"]),
                                "current_run": None,
                                "last_run": sample(schemas["RunView"]),
                                "entries": [],
                            }
                            state["thread"]["id"] = "t"
                            state["last_run"].update({"id": "r", "status": "completed"})
                            response = f"event: thread\ndata: {json.dumps(state)}\n\n"
                        encoded = (
                            response
                            if isinstance(response, bytes)
                            else response.encode()
                            if isinstance(response, str)
                            else json.dumps(response).encode()
                        )
                        connection.sendall(
                            f"HTTP/1.1 {status} Test\r\nContent-Type: {content_type}\r\nCache-Control: no-store\r\nContent-Length: {len(encoded)}\r\n{response_headers}Connection: close\r\n\r\n".encode()
                            + encoded
                        )
            except Exception as error:
                failures.append(error)

        server = threading.Thread(target=serve)
        server.start()
        environment = {key: value for key, value in os.environ.items() if not key.startswith("A13N_")}
        environment.update({"HOME": str(directory), "USERPROFILE": str(directory), "XDG_CONFIG_HOME": str(directory)})

        def execute(*arguments: str, stdin: bytes | None = None, code: int = 0, jsonl: bool = False) -> Any:
            result = subprocess.run(
                [str(binary), "--base-url", base, "--timeout", "5", *arguments],
                cwd=directory,
                env=environment,
                input=stdin,
                capture_output=True,
                timeout=8,
            )
            assert result.returncode == code, (
                f"Copied CLI offline outcome mismatch for {arguments[:3]}: expected {code}, got {result.returncode}; "
                f"stderr={result.stderr.decode(errors='replace')}; fixture errors={failures}"
            )
            if code and "--error-format=json" in arguments:
                return json.loads(result.stderr)["error"]
            if jsonl:
                return [json.loads(line) for line in result.stdout.splitlines()]
            return json.loads(result.stdout) if result.stdout else None

        environment["A13N_API_KEY"] = "offline-workspace-key"
        execute("--workspace", "path-default", "provider-types", "list", "model")
        execute("--workspace", "path-default", "model-catalog", "list", "--limit", "1")
        execute("traces", "list", "--skill-available", "fixture")

        for operation in ("list", "create", "get", "update", "delete", "reset"):
            exposed = execute("budgets", operation, "--schema")
            if operation in {"create", "update"}:
                components = exposed["components"]["schemas"]
                model = components["BudgetCreate" if operation == "create" else "BudgetUpdate"]
                assert {arm["type"] for arm in model["properties"]["limit_amount"]["anyOf"]} == {"number", "string"}
            else:
                assert exposed["requestBody"] is None

        def offline_call(
            *arguments: str, body: Any = None, include_meta: bool = False, expected_error: int | None = None
        ) -> dict[str, Any]:
            args = list(arguments)
            if include_meta:
                args.insert(0, "--include-meta")
            if expected_error is not None:
                args.insert(0, "--error-format=json")
            if body is not None:
                args.extend(["--body", "@-"])
            result = execute(
                *args,
                stdin=json.dumps(body).encode() if body is not None else None,
                code=4 if expected_error == 412 else 2 if expected_error is not None else 0,
            )
            if expected_error is not None:
                assert result["status"] == expected_error
            return result

        exercise_budgets(offline_call)
        conflict = execute("--error-format=json", "budgets", "get", "bgt_blocked", code=4)
        assert conflict["details"] == {
            "kind": "budget",
            "reason": "budget_exceeded",
            "resets_at": "2027-01-01T00:00:00Z",
        }

        for branch in [
            {"mode": "native"},
            {"mode": "native", "strategy": None},
            {"mode": "native", "strategy": "regex"},
        ]:
            body = {
                "name": "CLI ToolSearch",
                "config": {"model": "model_fixture", "tool_search": {"config": branch, "groups": {}}},
            }
            before = len(captured)
            result = subprocess.run(
                [str(binary), "--base-url", base, "--error-format", "json", "agents", "create", "--body", "@-"],
                cwd=directory,
                env=environment,
                input=json.dumps(body).encode(),
                capture_output=True,
                timeout=8,
            )
            assert result.returncode == 2 and not result.stdout
            assert json.loads(result.stderr)["error"]["kind"] == "input"
            assert len(captured) == before, "Invalid ToolSearch input reached HTTP"

        configurations = [
            {},
            {"configuration": None},
            {"configuration": {}},
            {"configuration": {"allowed_hosts": None}},
            {"configuration": {"allowed_hosts": []}},
            {
                "configuration": {
                    "extensions": {
                        "example.native": {"enabled": False, "zero": 0, "empty": [], "nested": {"value": None}}
                    }
                }
            },
        ]
        native_payload = {
            "content": [
                {"type": "text", "text": ""},
                {"type": "url", "url": "https://media.example/image.png"},
                {"type": "asset", "asset_id": "asset_native"},
            ]
        }
        file = directory / "options.json"
        for options in configurations:
            file.write_text(json.dumps(options), encoding="utf-8")
            execute(
                "agents",
                "start",
                "a",
                "--input",
                json.dumps(native_payload),
                "--options",
                f"@{file}",
                "--idempotency-key",
                "offline-key",
                code=4,
            )
            execute(
                "agents",
                "send",
                "a",
                "--thread",
                "t",
                "--input",
                "@-",
                "--options",
                json.dumps(options),
                "--idempotency-key",
                "offline-key",
                stdin=json.dumps(native_payload).encode(),
                code=4,
            )
            execute(
                "threads",
                "create",
                "--body",
                json.dumps({"agent_id": "a", "input": native_payload, "options": options}),
                "--idempotency-key",
                "offline-key",
                code=4,
            )
            assert all(
                request[2]["options"] == options and request[2]["input"] == native_payload for request in captured[-3:]
            ), "Copied CLI lost native configuration/payload"
        execute("model-providers", "authorization", "get", "--provider", "p")
        execute("model-providers", "authorize", "p", "--body", '{"new_registration":false}')
        execute(
            "model-providers",
            "authorization",
            "callback",
            "p",
            "--body",
            '{"attempt_id":"attempt","callback_url":"https://callback.example/?code=offline"}',
        )
        disconnected = execute("model-providers", "authorization", "delete", "--provider", "p")
        assert disconnected["revocation_confirmed"] is None
        assert execute("model-providers", "models", "get", "--provider", "p")[0]["slug"] == "native"
        characteristics = {"image_input": {"split_large_images": False, "max_image_bytes": 0}, "video_input": {}}
        execute(
            "models",
            "create",
            "--body",
            json.dumps(
                {
                    "name": "native",
                    "provider_id": "p",
                    "config": {
                        "model_api": "provider:model",
                        "model_name": "native",
                        "characteristics": characteristics,
                    },
                }
            ),
            code=4,
        )
        assert captured[-1][2]["config"]["characteristics"] == characteristics
        frame = execute("threads", "events", "--thread", "t")
        assert frame["event"] == native_event and frame["item"] == native_item
        session_frames = execute("sessions", "events", "s", jsonl=True)
        assert [frame["type"] for frame in session_frames] == ["thread", "items", "delta", "gap"]
        assert session_frames[2]["data"]["event"] == native_event and session_frames[2]["data"]["item"] == native_item
        assert all("cursor" not in frame for frame in session_frames)
        raw = directory / "session.sse"
        execute("sessions", "stream", "get", "--session", "s", "--output", str(raw))
        assert raw.read_text().startswith("event: future\ndata: not-json\n\n") and "event: gap" in raw.read_text()
        sealed_frames = execute("sessions", "events", "sealed", jsonl=True)
        assert len(sealed_frames) == 1 and session_snapshot_ready(sealed_frames, "t", "r")
        active_frames = json.loads(json.dumps(sealed_frames))
        active_frames[0]["data"]["current_run"] = active_frames[0]["data"]["last_run"]
        assert not session_snapshot_ready(active_frames, "t", "r")
        assert session_snapshot_ready([*active_frames, session_frames[1]], "t", "r")
        # A sealed-only fresh snapshot uses explicit historical Run Items readback.
        recent = execute("runs", "items", "get", "--run", "r", "--limit", "2")
        assert recent == window and len(recent["items"]) == 4 and recent["items"][0]["ordinal"] == 6
        for flag, value in (("--before", "8"), ("--after", "0")):
            history = execute("runs", "items", "get", "--run", "r", flag, value, "--limit", "2")
            assert history["complete"] and len(history["items"]) == 2
            assert set(history) == {"run", "items", "complete"}
            assert captured[-1][1] == f"/api/v1/runs/r/items?{flag[2:]}={value}&limit=2"
        execute("runs", "items", "get", "--run", "r", "--before", "1", "--after", "0", code=2)
        content = execute("runs", "contents", "get", "c", "--run", "r")
        assert content["value"] == {"z": False, "a": [None, 0]} and not content["truncated"]
        authors = execute(
            "sessions", "message-authors", "list", "--session", "s", "--entry-id", "e", "--entry-id", "other"
        )
        assert authors["items"][0]["entry_id"] == "e"
        assert captured[-1][1] == "/api/v1/sessions/s/message-authors?entry_id=e&entry_id=other"
        ordered_history = [
            {
                "parts": [{"args": {"z": 0, "a": {"second": 2, "first": 1}}, "part_kind": "tool-call"}],
                "kind": "response",
            }
        ]
        execute(
            "threads",
            "create",
            "--body",
            json.dumps(
                {
                    "agent_id": "a",
                    "input": native_payload,
                    "message_history": ordered_history,
                    "options": {
                        "overrides": {"lazy_environment": False, "skill_sync": {"mode": "isolated", "cache_count": 0}}
                    },
                }
            ),
            "--idempotency-key",
            "ordered",
            code=4,
        )
        assert json.dumps(captured[-1][2]["message_history"]) == json.dumps(ordered_history)
        assert captured[-1][2]["options"]["overrides"] == {
            "lazy_environment": False,
            "skill_sync": {"mode": "isolated", "cache_count": 0},
        }
        native_selection = {
            "overrides": {
                "builtin_skills": [],
                "toolsets": {},
            }
        }
        execute(
            "agents",
            "start",
            "a",
            "--text",
            "selected",
            "--options",
            json.dumps(native_selection),
            "--idempotency-key",
            "selected",
            code=4,
        )
        assert captured[-1][2]["options"] == native_selection
        execute(
            "threads",
            "create",
            "--body",
            "@-",
            "--idempotency-key",
            "selected-thread",
            stdin=json.dumps({"agent_id": "a", "input": native_payload, "options": native_selection}).encode(),
            code=4,
        )
        assert captured[-1][2]["options"]["overrides"] == native_selection["overrides"], "Thread override changed"
        space_body = {
            "name": "shared",
            "enabled": False,
            "always_load": [],
            "organization": {"enabled": False, "cooldown_seconds": 0, "trigger": {"type": "any_change"}},
        }
        assert not execute("memory-spaces", "create", "--body", json.dumps(space_body))["enabled"]
        assert captured[-1][2] == space_body
        assert execute("memory-spaces", "organizations", "create", "--space", "space")["pending"]
        session_body = {"memory": {"enabled": False, "spaces": []}}
        execute("sessions", "update", "s", "--if-match", '"session:2"', "--body", json.dumps(session_body))
        assert captured[-1][2] == session_body and "labels" not in captured[-1][2]
        execute("labels", "session", "s")
        execute("labels", "session", "s", "--if-match", '"session:2"', "--set", "{}")
        assert captured[-1][2] == {"labels": {}}
        assert execute("runs", "get", "r")["memory_mounts"] == frozen_mounts
        execute("runs", "agent", "get", "--run", "r")
        execute("runs", "attempts", "get", "attempt", "--run", "r")
        metrics = execute("usage", "records", "metrics", "get", "--record", "record")
        assert metrics == {
            "time_to_first_chunk_seconds": None,
            "request_duration_seconds": 0.0,
            "output_tokens_per_second": None,
        }
        assert execute("environments", "computer", "check", "env /")["status"] == "not_ready"
        image = directory / "retained.png"
        execute("runs", "images", "get", "image /", "--run", "r", "--output", str(image))
        assert image.read_bytes() == png
        execute(
            "threads",
            "environments",
            "update",
            "work",
            "--thread",
            "t",
            "--if-match",
            '"thread:2"',
            "--body",
            '{"permission_ceiling":{"operations":[]}}',
        )
        assert captured[-1][2] == {"permission_ceiling": {"operations": []}}
        assert execute("usage", "context", "get", "--record-id", "record") is None
        assert execute("environments", "desktop-control", "get", "--environment", "e")["control"] == "automation"
        patch = ("agents", "update", "patch-target", "--if-match", '"patch-target:1"', "--body")
        assert execute(*patch, '{"name":"updated"}')["description"] == "preserve me"
        assert captured[-1][2] == {"name": "updated"}
        assert execute(*patch, '{"description":null}')["description"] == ""
        assert captured[-1][2] == {"description": None}
        before = len(captured)
        local_error = execute("--error-format=json", *patch, '{"name":null}', code=2)
        assert local_error["kind"] == "input" and len(captured) == before
        invalid = execute("--error-format=json", *patch, '{"name":""}', code=2)
        assert invalid["code"] == "invalid_argument" and invalid["status"] == 400
        assert invalid["details"]["fields"] == [{"field": "body.name", "reason": "string_too_short"}]
        invalid_policy = execute(
            "--error-format=json",
            "agents",
            "revisions",
            "create",
            "--agent",
            "patch-target",
            "--if-match",
            '"patch-target:1"',
            "--body",
            '{"config":{"model":"native"}}',
            code=2,
        )
        assert invalid_policy["status"] == 422 and invalid_policy["code"] == "invalid_skill_policy"
        assert execute("schedules", "archive", "s", "--if-match", '"s:1"')["state"] == "archived"
        assert execute("assets", "retire", "a", "--if-match", '"a:1"')["retired_at"] is not None
        assert execute("runs", "summary", "get", "--sealed-after", "2026-10-05T00:00:00Z")["total"] == 1
        assert execute("threads", "browsers", "list", "--thread", "t")["items"] == []
        archived_connections = execute("connections", "list", "--archive-view", "archived")["items"]
        assert [(item["id"], item["archived"]) for item in archived_connections] == [("c", True)]
        assert execute("models", "pricing", "get", "--key", "native")["status"] == "missing"
        deployments = execute("cloudflare-deployments", "list", "--all", "--limit", "1", "--cursor", "first")
        assert deployments["pages"] == [
            {"available": True, "items": [], "next_cursor": "next"},
            {"available": True, "items": [], "next_cursor": None},
        ]
        assert "cursor=first" in captured[-2][1] and "cursor=next" in captured[-1][1]
        server.join(timeout=12)
        assert not server.is_alive() and not failures and len(captured) == request_count, (
            "Copied CLI offline server did not complete"
        )
    print(
        "Copied CLI local TCP: configuration omission/null/empty/native JSON, typed input file/stdin, media policy, five OAuth/discovery commands, native child ItemPatch/memory provenance, ordered imported history, explicit Run content/Session authors, skill/lazy overrides, ordinal windows, whole tail > limit, native Session frames/raw bytes and bounded historical windows passed",
        flush=True,
    )
    print(
        "Copied CLI Service 1.0.0 contract fixtures: Budgets schemas and lifecycle, PATCH presence, structured validation failures, archive and retire, Run summary, browser bindings, Connection archive view, Model pricing, and Cloudflare pagination passed",
        flush=True,
    )


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--binary",
        type=Path,
        default=ROOT
        / "a13n-service-cli/target/debug"
        / ("a13n-service-cli.exe" if os.name == "nt" else "a13n-service-cli"),
    )
    parser.add_argument(
        "--offline", action="store_true", help="Copied-binary local TCP checks; no Service or provider calls"
    )
    args = parser.parse_args()
    source: Path = args.binary.resolve()
    if not source.is_file():
        raise SystemExit("Build the CLI with make cli-build or supply --binary")
    if args.offline:
        offline(source)
        return
    service = required("A13N_SERVICE_URL")
    token = required("A13N_API_KEY")
    workspace = required("A13N_WORKSPACE")
    agent = required("A13N_AGENT")
    tool_agent = required("A13N_CLIENT_TOOL_AGENT")
    async_agent = required("A13N_ASYNC_TOOL_AGENT")
    scratch = ROOT / "tmp"
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="a13n-cli-consumer-", dir=scratch) as name:
        directory = Path(name)
        binary = directory / source.name
        shutil.copy2(source, binary)
        assert binary.read_bytes() == source.read_bytes()
        environment = {key: value for key, value in os.environ.items() if not key.startswith("A13N_")}
        environment.update(
            {
                "HOME": str(directory),
                "USERPROFILE": str(directory),
                "XDG_CONFIG_HOME": str(directory),
                "A13N_SERVICE_URL": service,
                "A13N_API_KEY": token,
            }
        )
        if ca := os.environ.get("A13N_CA_BUNDLE"):
            environment["A13N_CA_BUNDLE"] = str(Path(ca).resolve())

        def call(
            *arguments: str, body: Any = None, include_meta: bool = False, expected_error: int | None = None
        ) -> dict[str, Any]:
            command = [str(binary), "--timeout", "80"]
            if expected_error is not None:
                command.append("--error-format=json")
            if include_meta:
                command.append("--include-meta")
            command.extend(arguments)
            if body is not None:
                command.extend(["--body", "@-"])
            result = subprocess.run(
                command,
                input=json.dumps(body).encode() if body is not None else None,
                cwd=directory,
                env=environment,
                capture_output=True,
                timeout=90,
            )
            assert token.encode() not in result.stdout + result.stderr, "CLI exposed its fixture credential"
            if expected_error is not None:
                assert result.returncode == (4 if expected_error == 412 else 2)
                error = json.loads(result.stderr)["error"]
                assert error["status"] == expected_error
                return error
            if result.returncode:
                raise AssertionError(f"CLI failed on {' '.join(arguments[:2])}: exit {result.returncode}")
            return json.loads(result.stdout)

        exercise_budgets(call)

        def start(agent_id: str, text: str, *, wait: bool = True) -> dict[str, Any]:
            message = json.dumps({"content": [{"type": "text", "text": text}]})
            args = ("agents", "start", agent_id, "--input", message, "--idempotency-key", str(uuid.uuid4()))
            return call(*args, "--wait", include_meta=True)["outcome"]["data"] if wait else call(*args)

        assert call("--workspace", workspace, "provider-types", "list", "model", include_meta=True)["status"] == 200
        assert (
            call("--workspace", workspace, "model-catalog", "list", "--limit", "1", include_meta=True)["status"] == 200
        )
        hello = start(agent, "say hello")
        assert hello["status"] == "completed" and hello["output"] == "Hello from a13n scripted model."
        record = call("agents", "get", agent, include_meta=True)
        set_description = call(
            "agents",
            "update",
            agent,
            "--if-match",
            record["etag"],
            body={"description": "CLI acceptance"},
            include_meta=True,
        )
        preserved = call(
            "agents",
            "update",
            agent,
            "--if-match",
            set_description["etag"],
            body={"name": record["data"]["name"]},
            include_meta=True,
        )
        assert preserved["data"]["description"] == "CLI acceptance"
        cleared = call(
            "agents",
            "update",
            agent,
            "--if-match",
            preserved["etag"],
            body={"description": None},
            include_meta=True,
        )
        assert cleared["data"]["description"] == ""
        invalid = call("agents", "update", agent, "--if-match", cleared["etag"], body={"name": ""}, expected_error=400)
        assert invalid["code"] == "invalid_argument"
        assert any(issue["field"] == "body.name" and issue["reason"] for issue in invalid["details"]["fields"])

        schedule = call(
            "schedules",
            "create",
            "--idempotency-key",
            str(uuid.uuid4()),
            include_meta=True,
            body={
                "name": "CLI archive acceptance",
                "state": "paused",
                "schedule": {"type": "cron", "expression": "0 0 * * *", "timezone": "UTC"},
                "invocation": {
                    "agent_id": agent,
                    "agent_revision_id": None,
                    "payload": {"content": [{"type": "text", "text": "scheduled acceptance"}]},
                },
            },
        )
        archived = call("schedules", "archive", schedule["data"]["id"], "--if-match", schedule["etag"])
        assert archived["state"] == "archived"
        file = directory / "acceptance.txt"
        file.write_text("CLI retire acceptance")
        upload = call(
            "uploads",
            "create",
            "--file",
            str(file),
            "--content-type",
            "text/plain",
            "--idempotency-key",
            str(uuid.uuid4()),
        )
        asset = call("assets", "create", body={"name": file.name, "upload_id": upload["upload_id"]}, include_meta=True)
        retired = call("assets", "retire", asset["data"]["id"], "--if-match", asset["etag"])
        assert retired["retired_at"] is not None
        assert call("runs", "summary", "get", "--sealed-after", hello["created_at"])["total"] > 0
        assert call("threads", "browsers", "list", "--thread", hello["thread_id"])["items"] == []
        connection = call(
            "connections",
            "create",
            body={"type": "mcp", "name": "CLI archive acceptance", "config": {"url": "http://model:8080/mcp"}},
            include_meta=True,
        )
        connection_id = connection["data"]["id"]
        archived_connection = call(
            "connections", "update", connection_id, "--if-match", connection["etag"], body={"archived": True}
        )
        assert archived_connection["archived"] is True
        archived_connections = call("connections", "list", "--archive-view", "archived")["items"]
        assert all(item["archived"] for item in archived_connections)
        assert any(item["id"] == connection_id for item in archived_connections)
        model = call("models", "list")["items"][0]
        assert call("models", "pricing", "get", "--key", model["key"])["status"] in {"priced", "missing", "off"}
        assert start(agent, "[json]")["output"] == {"ok": True, "answer": 42}
        assert start(agent, "[fail]")["status"] == "failed"

        held = start(agent, "[hold]", wait=False)
        held_thread = held["thread"]["id"]
        held_entry = call("threads", "inbox", "wait", held["entry"]["id"], "--thread", held_thread)
        held_run = held_entry["assigned_run_id"]
        with (
            subprocess.Popen(
                [str(binary), "--timeout", "35", "threads", "events", "--thread", held_thread],
                cwd=directory,
                env=environment,
                stdout=subprocess.PIPE,
                stderr=subprocess.DEVNULL,
            ) as process,
            DefaultSelector() as selector,
        ):
            try:
                assert process.stdout is not None
                selector.register(process.stdout, EVENT_READ)
                deadline = time.monotonic() + 30
                buffer = b""
                saw_patch = False
                while not saw_patch and selector.select(max(0, deadline - time.monotonic())):
                    chunk = os.read(process.stdout.fileno(), 65_536)
                    if not chunk:
                        break
                    *lines, buffer = (buffer + chunk).split(b"\n")
                    for line in lines:
                        assert token.encode() not in line
                        frame = json.loads(line)
                        if frame.get("run_id") == held_run and frame.get("item"):
                            assert frame["item"]["changes"]
                            assert all(change["op"] in {"create", "update"} for change in frame["item"]["changes"])
                            saw_patch = True
                assert saw_patch, "Held Run did not publish an ItemPatch"
            finally:
                if process.poll() is None:
                    process.terminate()
        call("runs", "cancel", held_run)
        assert call("runs", "wait", held_run)["status"] == "cancelled"

        waiting = start(tool_agent, "[tool]")
        assert waiting["status"] == "waiting"
        waiting_thread = waiting["thread_id"]
        items = call("runs", "items", "get", "--run", waiting["id"])["items"]
        assert any(item["state"] == "waiting" for item in items)
        blocked = call(
            "threads",
            "inbox",
            "create",
            "--thread",
            waiting_thread,
            "--idempotency-key",
            str(uuid.uuid4()),
            body={
                "agent_id": tool_agent,
                "input": {"content": [{"type": "text", "text": "queued"}]},
                "delivery": "next_run",
            },
        )["entry"]["id"]
        result = call("threads", "inbox", "wait", blocked, "--thread", waiting_thread)
        assert result["blocked_by_run_id"] == waiting["id"] and result["status"] == "pending"
        thread = call("threads", "get", waiting_thread, include_meta=True)
        call("threads", "inbox", "delete", blocked, "--thread", waiting_thread, "--if-match", thread["etag"])
        (pending,) = waiting["pending"]["calls"]
        assert pending["tool_name"] == "local_review"
        successor = call(
            "runs",
            "resume",
            waiting["id"],
            "--idempotency-key",
            str(uuid.uuid4()),
            body={
                "calls": {pending["tool_call_id"]: {"status": "returned", "value": "accepted"}},
                "approvals": {},
            },
        )
        assert successor["id"] != waiting["id"]
        result = call("runs", "wait", successor["id"])
        assert result["status"] == "completed" and "Reviewed:" in result["output"]

        async_entry = start(async_agent, "[async_tool]", wait=False)
        thread = async_entry["thread"]["id"]
        deadline = time.monotonic() + 30
        while time.monotonic() < deadline:
            tools = call("threads", "tool-executions", "list", "--thread", thread)["items"]
            execution = next((item for item in tools if item["tool_name"] == "async_review"), None)
            if execution is not None:
                break
            time.sleep(0.1)
        else:
            raise AssertionError("The async fixture did not publish async_review")
        identifier = execution["execution_id"]
        call(
            "threads",
            "tool-executions",
            "respond",
            identifier,
            "--thread",
            thread,
            body={"status": "succeeded", "value": {"accepted": True}},
        )
        call("threads", "tool-executions", "result", "get", "--thread", thread, "--execution", identifier)
        call("threads", "tool-executions", "observation", "get", "--thread", thread, "--execution", identifier)
    print("Independent CLI binary verified the pinned Service workflow fixtures", flush=True)


if __name__ == "__main__":
    main()

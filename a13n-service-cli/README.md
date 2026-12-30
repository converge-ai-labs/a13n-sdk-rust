# a13n-service-cli

Use `a13n-service-cli` to invoke an Agent and manage resources on a13n Service. This checkout targets Service 1.7.0.

## Build and connect

For a published CLI, download the archive for your platform from [GitHub Releases](https://github.com/converge-ai-labs/a13n-sdk-rust/releases), verify it against `SHA256SUMS`, and put the extracted executable on your `PATH`. To build this checkout, run these commands from the repository root:

```bash
rustup toolchain install 1.97.0
cargo +1.97.0 build --manifest-path a13n-service-cli/Cargo.toml --locked --release
export PATH="$PWD/a13n-service-cli/target/release:$PATH"
a13n-service-cli --help
```

You need an existing Service URL, a workspace API key authorized for an existing Agent, and the **Agent ID** returned by the Service. The API key selects its own workspace; do not set `A13N_WORKSPACE` for ordinary key calls. Never save the token in a profile or committed file:

```bash
export A13N_SERVICE_URL='https://your-service.example'
export A13N_API_KEY='your-workspace-api-key'
AGENT_ID='your-existing-agent-id'
```

If the Service uses a private CA, configure [trusted TLS roots](docs/connection-and-profiles.md) first; the CLI has no insecure verification switch.

## Ask an Agent

Choose a unique idempotency key for this logical request. `--wait` observes the submission through its exact Run and prints both acceptance and the final status:

```bash
a13n-service-cli --include-meta agents start "$AGENT_ID" \
  --text 'Summarize this project' --idempotency-key 'a-unique-request-key' \
  --wait > interaction.json
cat interaction.json
```

The JSON contains `.submitted.data.thread.id` and `.outcome.data.status`. Completion, waiting, failure and cancellation are distinct statuses; do not assume a successful command exit means the Agent completed successfully. A failed/withdrawn queued Entry instead produces a structured error. For a follow-up, supply the returned Thread ID and another request key:

```bash
# Requires jq; see docs/README.md for a script without hidden state changes.
THREAD=$(jq -er '.submitted.data.thread.id' interaction.json)
a13n-service-cli agents send "$AGENT_ID" --thread "$THREAD" \
  --text 'Explain the trade-off' --idempotency-key 'another-unique-request-key' \
  --wait
```

See [CLI workflows](docs/README.md) for queued submissions, readback, streaming, conditional updates and transfers. The [Rust SDK](../README.md) offers result-only and finite frame iteration in application code.

## Learn by task

- [Connect and configure a profile](docs/connection-and-profiles.md) with an API key, private CA if necessary, and nonsecret saved settings.
- [Start, continue and wait](docs/agent-workflows.md) for one Agent submission, or explicitly follow its queued Entry and successor Run.
- [Watch Thread events and read committed Items](docs/events-and-readback.md); events are Thread-wide and Ctrl-C only stops local observation.
- [Transfer files and update with ETags](docs/files-and-cas.md), keeping uploads, Assets and Memory files distinct.
- [Script safely and interpret failures](docs/scripting-and-errors.md), including offline help/schema/dry-run, response envelopes and retry boundaries.

All pinned Service operations are available through generated commands on the same SDK transport; no separate CLI HTTP implementation or runtime contract download is needed. `--help` at any command depth, `--schema`, labelled `--example`, and shell completion work offline. JSON is the default output; `--include-meta` includes actual HTTP status, ETag, request ID and redirect Location. The CLI never silently retries mutations, follows successor Runs, grants approval or ignores ETag conflicts. `--timeout` and Ctrl-C stop local work, not remote execution.

## Development and release

From the repository root: `make generate` refreshes SDK and CLI-owned generated files from the pinned local contract; `make cli-check-all` checks, tests and builds the CLI. `make check-all` includes packaging and installed-SDK acceptance. `uv run --locked python scripts/accept-cli.py --offline` exercises a copied executable against local TCP fixtures, including typed input/configuration presence, OAuth/discovery dispatch and native child/media JSONL; it does not contact a Service or external provider. Without `--offline`, the script uses the pinned disposable Service fixture (`A13N_SERVICE_URL`, `A13N_API_KEY`, its seeded Agent IDs, and `A13N_CA_BUNDLE` when enabled) to check text, structured output, failure, cancellation, blocked Entries, waiting Items, ItemPatch frames, blocking tool resume, and async tool responses. Local fixtures do not prove live Service/provider compatibility. Contract sync proposals stage both SDK bindings and generated CLI outputs, never the CLI's handwritten runtime.

The current catalogue includes Memory Spaces and Session memory selection, Run search/executed Agent/Attempt readback, usage timing, exact Environment permission ceilings, explicit Computer readiness probes and binary retained screenshot reads. `--options` keeps `builtin_skills` independent from `toolsets`; omitted/null/empty selections retain their wire values. See [files and CAS](docs/files-and-cas.md#select-memory-spaces-for-a-session) and [readback](docs/events-and-readback.md#read-execution-configuration-attempts-metrics-and-screenshots). Cloud desktop execution, provider readiness and screenshot acquisition have deterministic offline coverage and require separate real infrastructure for live acceptance.

The CLI is not packaged inside the `a13n` SDK crate and is not published to crates.io. `release/a13n-service-cli-v<version>` publishes immutable Linux, macOS and Windows x86_64/ARM64 archives and checksums. Licensed under Apache-2.0.

## Inspect and edit budgets

Run `a13n-service-cli budgets list --scope workspace`, or `budgets create --schema` for the body contract. Set `limit_amount` to a JSON number or a decimal string. With a workspace admin key, use `--include-meta` when you create or fetch a budget, then pass the returned `etag` to `budgets update`, `budgets reset`, or `budgets delete` as `--if-match`. A stale tag returns HTTP `412` and exit code `4`. In an update body, use `"warning_percent": null` to clear the warning threshold. `reset_day` accepts an integer from `1` to `28` for monthly budgets and must be null for daily budgets. Omit it to preserve the reset day when the period stays the same. When you change the period, omission applies the new default: day `1` for monthly budgets or null for daily budgets.

## Manage Secret Stores and egress credentials

Run `a13n-service-cli secret-stores list-types` to discover available store types and workspace profiles. Use `secret-stores create --schema` to inspect the request shape and `secret-stores test STORE_ID` to probe a registered store. For store updates and deletion, retrieve the ETag with `secret-stores get STORE_ID --include-meta` and pass it to the mutation as `--if-match`.

`egress-credentials create` and `egress-credentials value replace` take exactly one of `value` or `secret_ref`. Use `--body @request.json` or `--body @-` to keep secret values out of command-line arguments. Run `egress-credentials refresh CREDENTIAL_ID` to re-read an external credential and notify existing Sessions. Add `--dry-run` to inspect a route without sending the request or showing the body.

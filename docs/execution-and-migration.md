# Migrate to the SDK for Service 0.20.0

Bind resources directly on the client with `client.agents().handle(id)` and `client.runs().handle(id)`. For Agent conversations, use `run` for a terminal Run, `stream` for local preview, or `submit` to keep a durable inbox identity. Resume blocking calls through the Run handle; use the successor handle to observe the next Run.

Replace per-request workspace headers with `with_workspace` on a login-session client. Move raw metadata reads to `.send_raw()` and caller keys to `.idempotency_key(...)`. Set environment credentials with `A13N_SERVICE_URL` and `A13N_API_KEY`. The wire feature is reserved for the companion CLI; applications should use the generated owned resources and data models.

Use `RunHandle::cancel()` for cancellation and `InboxEntryHandle::wait()` to wait for an accepted Entry. Message and Entry JSON use `input`, whose value remains a `MessagePayload`. The CLI uses `agents start/send --input` for structured input and `runs cancel` for cancellation.

Session and Thread deltas carry a nullable `ItemPatch`; apply it to a snapshot with `apply_item_patch`. Session `items` frames replace the suffix from `first` and contain no continuation.

For conditional edits, pass the resource ETag as `If-Match`. Omit a field to keep its value; clear a field that accepts `null` with `Patch::Null`. A cleared Agent description is returned as an empty string. Non-nullable optional PATCH fields use `Option<T>`; `None` omits them. Schedules and Assets now use `.archive()` and `.retire()` respectively, each returning the updated record.

`runs().list()` returns `RunPage` with `RunListItem` records. `RunCompact` represents the compact detail view of one Run. Use `runs().summarize()` for aggregate `RunSummary` counts. Read a Thread's desired browser bindings with `threads().handle(id).browsers().get()`. Filter Connections with `connections().list().archive_view("archived")`; read a model's current pricing policy with `models().handle(key).pricing()`.

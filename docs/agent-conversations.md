# Run an Agent and continue the conversation

`run(input)` submits the message and returns when the Run is completed, waiting, failed, or cancelled. Read `run.status` and `run.failure`; a terminal failure is Run data. `run.text()` returns `Some` only for a string. Use `run.output_as::<YourType>()` for structured output.

A request starts a new Thread by default. Set `.thread(id)` to continue an existing Thread or `.fork(run_id)` to start from a previous Run. `Delivery::Steer` is Service's default; set `Delivery::NextRun` to request a separate next Run.

For repeated turns, create `let chat = client.agents().handle(agent_id).chat(None);`. Its `run`, `stream`, and `submit` methods reuse the Thread selected by the first accepted submission. Use `chat(Some(thread_id))` to start from an existing Thread. The data returned by `get` and `run` stays serializable without transport state.

`submit(input)` returns an inbox entry handle before incorporation. Save `entry.id()` and `entry.thread_id()` to recover in another process with `client.threads().handle(thread_id).inbox().handle(entry_id).wait().await?`. The SDK binds a Run only after `consumed`; a failed or withdrawn entry produces `Error::InboxEntry`, even when it was provisionally assigned. If an Entry reports `blocked_by_run_id`, `run`, `stream`, and `entry.wait()` return `Error::InboxEntry` with that Entry. Resolve the blocking Run before waiting again. An incompatible `Steer` submission returns HTTP 409 with `ApiError.reason` set to `steer_incompatible`.

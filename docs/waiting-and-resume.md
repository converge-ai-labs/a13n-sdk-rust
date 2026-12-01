# Resume waiting Runs and answer tools

A waiting Run is sealed. Inspect `run.pending_approvals()` and `run.pending_calls()`, then pass a map from call ID to `Answer` to `client.runs().handle(&run.id).resume(answers).await?`. The successor has its own ID; wait for it with `successor.result().await?`.

Construct answers with `Answer::approve()`, `Answer::deny(reason)`, `Answer::returned(value)`, or `Answer::failed(message)`. `agent.run_tools(input, config)` explicitly opts into application-defined tool/approval handlers. The SDK follows successors up to `ToolLoopConfig::max_rounds`; handler failures become failed answers.

Three interaction types use independent methods:

| Interaction                      | Handle and action                                                                                       |
| -------------------------------- | ------------------------------------------------------------------------------------------------------- |
| Blocking approval or client tool | `runs().handle(run_id).resume(answers)`                                                                 |
| Asynchronous external tool       | `threads().handle(thread_id).tool_executions().handle(execution_id).succeed(value)` or `.fail(message)` |
| MCP elicitation                  | `runs().handle(run_id).mcp_inputs().handle(request_id).accept(content)`, `.decline()`, or `.cancel()`   |

List active external tools with `threads().handle(thread_id).tool_executions().list().active(true)`. Read back execution state or output on the same handle with `.get()` or `.result()`.

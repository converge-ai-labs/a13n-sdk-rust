use crate::{CliError, config::Effective, input, output, required};
use a13n::{
    Client,
    raw::{
        self, Response, models,
        resources::{EntryGetOptions, InboxCreateOptions, RunGetOptions, ThreadsCreateOptions},
    },
    streaming::{SessionStreamOptions, StreamOptions, ThreadFrame},
};
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use serde_json::json;
use std::time::Duration;
use tokio::io::AsyncWriteExt;

pub fn commands(mut api: Command) -> Command {
    api = api.mut_subcommand("agents", |agents| {
        agents
        .subcommand(Command::new("start")
            .about("Submit the first message to an Agent in a new Thread")
            .arg(Arg::new("id").required(true).help("Agent ID"))
            .arg(Arg::new("text").long("text").required_unless_present("input").conflicts_with("input"))
            .arg(Arg::new("input").long("input").help("Typed MessagePayload JSON, @file or @- (instead of --text)"))
            .arg(Arg::new("options").long("options").help("Complete RunOptions JSON, @file or @-; configuration is a snapshot, not a merge"))
            .arg(Arg::new("idempotency_key").long("idempotency-key").required(true))
            .arg(Arg::new("wait").long("wait").action(ArgAction::SetTrue)))
        .subcommand(Command::new("send")
            .about("Continue a Thread using the specified Agent; Threads have no permanent Agent")
            .arg(Arg::new("id").required(true).help("Agent ID"))
            .arg(Arg::new("thread_id").long("thread").required(true))
            .arg(Arg::new("text").long("text").required_unless_present("input").conflicts_with("input"))
            .arg(Arg::new("input").long("input").help("Typed MessagePayload JSON, @file or @- (instead of --text)"))
            .arg(Arg::new("options").long("options").help("Complete RunOptions JSON, @file or @-; configuration is a snapshot, not a merge"))
            .arg(Arg::new("idempotency_key").long("idempotency-key").required(true))
            .arg(Arg::new("wait").long("wait").action(ArgAction::SetTrue)))
    });
    api = api.mut_subcommand("runs", |runs| runs.subcommand(Command::new("wait")
        .about("Wait for exactly this Run to reach completed, waiting, failed or cancelled; never follows successors")
        .arg(Arg::new("id").required(true))
        .arg(Arg::new("interval_ms").long("interval-ms").default_value("500").value_parser(value_parser!(u64).range(1..))))
        .subcommand(Command::new("result")
            .about("Read authoritative committed items of one Run")
            .arg(Arg::new("id").required(true))));
    api = api.mut_subcommand("sessions", |sessions| sessions.subcommand(
        Command::new("events")
            .about("Observe native Session frames as JSONL; every connection starts from a fresh snapshot")
            .arg(Arg::new("id").required(true).help("Session ID"))
    ));
    api.mut_subcommand("threads", |threads| {
        threads.subcommand(Command::new("events")
            .about("Observe Thread frames as JSONL; changed/gap/reset are readback hints, not reconstructed state")
            .arg(Arg::new("thread_id").long("thread").required(true))
            .arg(Arg::new("after").long("after").help("Last applied Redis cursor; a seek hint when run/position are supplied"))
            .arg(Arg::new("run").long("run").requires("position").help("Run owning applied display coverage (requires --position)"))
            .arg(Arg::new("position").long("position").requires("run").help("Applied attempt-sequence display position (requires --run)"))
            .arg(Arg::new("max_reconnects").long("max-reconnects").default_value("0").value_parser(value_parser!(usize))))
            .mut_subcommand("inbox", |inbox| inbox.subcommand(Command::new("wait")
                .about("Wait for exactly this Entry until consumed, failed, withdrawn or blocked by a Run")
                .arg(Arg::new("id").required(true)).arg(Arg::new("thread_id").long("thread").required(true))
                .arg(Arg::new("interval_ms").long("interval-ms").default_value("500").value_parser(value_parser!(u64).range(1..)))))
    })
}
pub async fn run(
    matches: &ArgMatches,
    client: &Client,
    config: &Effective,
) -> Result<(), CliError> {
    let resources = raw::resources(client);
    match matches.subcommand() {
        Some(("agents", agents)) => {
            let (action, leaf) = agents
                .subcommand()
                .ok_or_else(|| CliError::input("missing Agent command"))?;
            let agent = required(leaf, "id")?.to_owned();
            let key = required(leaf, "idempotency_key")?;
            let input = if let Some(raw) = leaf.get_one::<String>("input") {
                let value = input::body(raw).await?;
                input::validate_model("MessagePayload", &value)?;
                serde_json::from_value::<models::MessagePayload>(value)
                    .map_err(|_| CliError::input("input does not match MessagePayload schema"))?
            } else {
                raw::text_input(required(leaf, "text")?)
            };
            let options = if let Some(raw) = leaf.get_one::<String>("options") {
                let value = input::body(raw).await?;
                input::validate_model("RunOptionsInput-Input", &value)?;
                Some(Box::new(
                    serde_json::from_value::<models::RunOptions>(value)
                        .map_err(|_| CliError::input("options do not match RunOptions schema"))?,
                ))
            } else {
                None
            };
            let thread = if action == "send" {
                Some(required(leaf, "thread_id")?)
            } else {
                None
            };
            let receipt =
                raw::mutation(client, "agent submission", key.to_owned(), async |client| {
                    let receipt = match thread {
                        Some(thread) => {
                            let mut body = models::Message::new(agent, input);
                            body.options = options;
                            raw::resources(client)
                                .threads()
                                .at(thread)
                                .inbox()
                                .create(
                                    &body,
                                    InboxCreateOptions {
                                        idempotency_key: key.into(),
                                        ..Default::default()
                                    },
                                )
                                .await?
                        }
                        None => {
                            let mut body = models::NewThread::new(agent, input);
                            body.options = options;
                            raw::resources(client)
                                .threads()
                                .create(
                                    &body,
                                    ThreadsCreateOptions {
                                        idempotency_key: key.into(),
                                        ..Default::default()
                                    },
                                )
                                .await?
                        }
                    };
                    if receipt.data.thread.id.is_empty()
                        || receipt.data.entry.id.is_empty()
                        || receipt.data.entry.thread_id != receipt.data.thread.id
                        || thread.is_some_and(|id| id != receipt.data.thread.id)
                    {
                        return Err(a13n::Error::UnexpectedResponse(a13n::ProtocolError {
                            kind: a13n::ProtocolKind::InvalidReceipt,
                            status: Some(receipt.status.as_u16()),
                            request_id: receipt.request_id().map(str::to_owned),
                        }));
                    }
                    Ok(receipt)
                })
                .await?;
            if leaf.get_flag("wait") {
                let entry = wait_entry(
                    client,
                    &receipt.data.thread.id,
                    &receipt.data.entry.id,
                    Duration::from_millis(100),
                )
                .await?
                .data;
                if entry
                    .blocked_by_run_id
                    .as_ref()
                    .is_some_and(Option::is_some)
                {
                    return Err(a13n::Error::InboxEntry {
                        entry: Box::new(entry),
                        run: None,
                    }
                    .into());
                }
                if entry.status != models::EntryStatus::Consumed {
                    return Err(CliError::protocol(format!(
                        "Entry {} settled as {} without incorporation",
                        entry.id, entry.status
                    )));
                }
                let run_id = entry
                    .assigned_run_id
                    .ok_or_else(|| CliError::protocol("consumed Entry has no Run"))?;
                let outcome = wait_run(client, &run_id, Duration::from_millis(100)).await?;
                if outcome.data.thread_id != entry.thread_id {
                    return Err(CliError::protocol("mismatched incorporated Run"));
                }
                let receipt = output::envelope(receipt, config)?;
                let run = output::envelope(outcome, config)?;
                output::print(&json!({"submitted":receipt,"outcome":run}), config).await
            } else {
                output::response(receipt, config).await
            }
        }
        Some(("runs", runs)) => match runs.subcommand() {
            Some(("wait", leaf)) => {
                let interval =
                    Duration::from_millis(*leaf.get_one::<u64>("interval_ms").unwrap_or(&500));
                let outcome = wait_run(client, required(leaf, "id")?, interval).await?;
                output::response(outcome, config).await
            }
            Some(("result", leaf)) => {
                let result = resources
                    .runs()
                    .at(required(leaf, "id")?)
                    .items()
                    .get(Default::default())
                    .await?;
                output::response(result, config).await
            }
            _ => Err(CliError::input("unknown Run command")),
        },
        Some(("sessions", sessions)) => {
            let (_, leaf) = sessions
                .subcommand()
                .ok_or_else(|| CliError::input("missing Session helper"))?;
            let mut stream = raw::session_stream(
                client,
                required(leaf, "id")?,
                SessionStreamOptions::default(),
            )
            .await?;
            let mut stdout = tokio::io::stdout();
            while let Some(frame) = stream.next().await? {
                let line = serde_json::to_string(&frame)
                    .map_err(|_| CliError::input("cannot encode Session frame"))?;
                stdout
                    .write_all(format!("{line}\n").as_bytes())
                    .await
                    .map_err(|_| CliError::input("cannot write Session stream"))?;
                stdout
                    .flush()
                    .await
                    .map_err(|_| CliError::input("cannot flush Session stream"))?;
            }
            Ok(())
        }
        Some(("threads", threads)) => match threads.subcommand() {
            Some(("inbox", inbox)) => {
                let (_, leaf) = inbox
                    .subcommand()
                    .ok_or_else(|| CliError::input("missing wait command"))?;
                let interval =
                    Duration::from_millis(*leaf.get_one::<u64>("interval_ms").unwrap_or(&500));
                let result = wait_entry(
                    client,
                    required(leaf, "thread_id")?,
                    required(leaf, "id")?,
                    interval,
                )
                .await?;
                output::response(result, config).await
            }
            Some(("events", leaf)) => {
                let mut stream = raw::thread_stream(
                    client,
                    required(leaf, "thread_id")?,
                    StreamOptions {
                        after: leaf.get_one::<String>("after").cloned(),
                        run: leaf.get_one::<String>("run").cloned(),
                        position: leaf.get_one::<String>("position").cloned(),
                        max_reconnects: *leaf.get_one::<usize>("max_reconnects").unwrap_or(&0),
                        ..Default::default()
                    },
                )
                .await?;
                let mut stdout = tokio::io::stdout();
                while let Some(frame) = stream.next().await? {
                    let applied = stream.applied_cursor();
                    let applied_position = stream.applied_position();
                    let event = match frame {
                        ThreadFrame::Delta { cursor, data } => {
                            json!({"type":"delta","cursor":cursor,"applied_cursor":applied,"applied_position":applied_position,"run_id":data.run_id,"attempt":data.attempt,"sequence":data.sequence,"event":data.event,"item":data.item})
                        }
                        ThreadFrame::Boundary { cursor, data } => {
                            json!({"type":"boundary","cursor":cursor,"applied_cursor":applied,"applied_position":applied_position,"run_id":data.run_id,"attempt":data.attempt,"sequence":data.sequence})
                        }
                        ThreadFrame::Changed(data) => {
                            json!({"type":"changed","version":data.version,"readback":"thread"})
                        }
                        ThreadFrame::Gap(data) => {
                            json!({"type":"gap","run_id":data.run_id,"position":data.position,"readback":"run_items"})
                        }
                        ThreadFrame::Reset(data) => {
                            json!({"type":"reset","run_id":data.run_id,"readback":"run_items"})
                        }
                    };
                    stdout
                        .write_all(format!("{event}\n").as_bytes())
                        .await
                        .map_err(|_| CliError::input("cannot write event stream"))?;
                    stdout
                        .flush()
                        .await
                        .map_err(|_| CliError::input("cannot flush event stream"))?;
                }
                Ok(())
            }
            _ => Err(CliError::input("unknown Thread helper")),
        },
        _ => Err(CliError::input("unknown helper")),
    }
}

async fn wait_entry(
    client: &Client,
    thread: &str,
    id: &str,
    interval: Duration,
) -> Result<Response<models::EntryView>, CliError> {
    let resource = raw::resources(client).threads().at(thread).inbox().at(id);
    loop {
        let response = resource
            .get(EntryGetOptions {
                view: Some("detailed".into()),
                ..Default::default()
            })
            .await?;
        let models::ResponseGetInboxEntry::AnyOf0(data) = response.data else {
            return Err(CliError::protocol("expected detailed Entry"));
        };
        if data.id != id || data.thread_id != thread {
            return Err(CliError::protocol("mismatched Entry"));
        }
        if data.blocked_by_run_id.as_ref().is_some_and(Option::is_some)
            || matches!(
                data.status,
                models::EntryStatus::Consumed
                    | models::EntryStatus::Failed
                    | models::EntryStatus::Withdrawn
            )
        {
            return Ok(Response {
                data,
                status: response.status,
                headers: response.headers,
            });
        }
        tokio::time::sleep(interval).await;
    }
}
pub(crate) async fn get_run(
    client: &Client,
    id: &str,
) -> Result<Response<models::RunView>, CliError> {
    let response = raw::resources(client)
        .runs()
        .at(id)
        .get(RunGetOptions {
            view: Some("detailed".into()),
            ..Default::default()
        })
        .await?;
    let models::ResponseGetRun::AnyOf0(data) = response.data else {
        return Err(CliError::protocol("expected detailed Run"));
    };
    if data.id != id {
        return Err(CliError::protocol("mismatched Run"));
    }
    Ok(Response {
        data,
        status: response.status,
        headers: response.headers,
    })
}
async fn wait_run(
    client: &Client,
    id: &str,
    interval: Duration,
) -> Result<Response<models::RunView>, CliError> {
    loop {
        let response = get_run(client, id).await?;
        if matches!(
            response.data.status,
            models::RunStatus::Completed
                | models::RunStatus::Waiting
                | models::RunStatus::Failed
                | models::RunStatus::Cancelled
        ) {
            return Ok(response);
        }
        tokio::time::sleep(interval).await;
    }
}

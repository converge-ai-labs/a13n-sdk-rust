//! Owned conversation handles and explicit incorporation/readback.
use crate::{
    Answer, Client, Delivery, Error, InboxEntryHandle, Input, ProtocolError, ProtocolKind,
    RawResponse, RunOptions,
    generated::{models, public_api::*},
    preview::Preview,
    streaming::{StreamOptions, ThreadFrame, ThreadStream},
    workflow::answers_wire,
};
use futures_util::{Stream, future::BoxFuture, stream};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{collections::HashMap, future::IntoFuture, sync::Arc, time::Duration};
use tokio::{
    sync::Mutex,
    time::{Instant, timeout_at},
};

const OBSERVATION_TIMEOUT: Duration = Duration::from_secs(120);
const POLL_INTERVAL: Duration = Duration::from_millis(100);
const PREVIEW_IDLE_CHECK: Duration = Duration::from_millis(500);
const PREVIEW_DRAIN: Duration = Duration::from_secs(1);
fn is_terminal(status: &models::RunStatus) -> bool {
    matches!(
        status,
        models::RunStatus::Completed
            | models::RunStatus::Waiting
            | models::RunStatus::Failed
            | models::RunStatus::Cancelled
    )
}

impl models::RunView {
    /// Return the final output only when it is a string.
    pub fn text(&self) -> Option<&str> {
        self.output.as_deref().and_then(Value::as_str)
    }
    /// Decode the Run's structured output as an application type.
    pub fn output_as<T: DeserializeOwned>(&self) -> Result<T, serde_json::Error> {
        T::deserialize(self.output.as_deref().unwrap_or(&Value::Null))
    }
    pub fn pending_approvals(&self) -> &[models::PendingCall] {
        match self.pending.as_deref() {
            Some(models::Pending1::AnyOf0(p)) => &p.approvals,
            Some(models::Pending1::AnyOf1(p)) => &p.approvals,
            None => &[],
        }
    }
    pub fn pending_calls(&self) -> &[models::PendingCall] {
        match self.pending.as_deref() {
            Some(models::Pending1::AnyOf0(p)) => &p.calls,
            Some(models::Pending1::AnyOf1(p)) => &p.calls,
            None => &[],
        }
    }
}

impl ThreadsHandleInboxHandle {
    pub fn id(&self) -> &str {
        &self.0.ids[1]
    }
    pub fn thread_id(&self) -> &str {
        &self.0.ids[0]
    }
    pub(crate) fn valid_receipt(
        receipt: &models::Submitted,
        thread: Option<&str>,
        entry: Option<&str>,
    ) -> bool {
        !receipt.thread.id.is_empty()
            && !receipt.entry.id.is_empty()
            && receipt.thread.id == receipt.entry.thread_id
            && thread.is_none_or(|id| id == receipt.thread.id)
            && entry.is_none_or(|id| id == receipt.entry.id)
    }
    pub(crate) fn bind(client: &Client, receipt: models::Submitted) -> Self {
        client
            .threads()
            .handle(receipt.thread.id)
            .inbox()
            .handle(receipt.entry.id)
    }
    async fn incorporated(&self, deadline: Instant) -> Result<RunsHandle, Error> {
        timeout_at(deadline, async {
            loop {
                let entry = self.get().await?;
                if entry.id != self.id() || entry.thread_id != self.thread_id() {
                    return Err(ProtocolError::local(ProtocolKind::InvalidReceipt));
                }
                if entry
                    .blocked_by_run_id
                    .as_ref()
                    .is_some_and(Option::is_some)
                {
                    return Err(Error::InboxEntry {
                        entry: Box::new(entry),
                        run: None,
                    });
                }
                match entry.status {
                    models::EntryStatus::Consumed => {
                        let run_id = entry
                            .assigned_run_id
                            .filter(|id| !id.is_empty())
                            .ok_or_else(|| ProtocolError::local(ProtocolKind::InvalidReceipt))?;
                        return Ok(self.0.client.runs().handle(run_id));
                    }
                    models::EntryStatus::Failed | models::EntryStatus::Withdrawn => {
                        let run = if let Some(id) = &entry.assigned_run_id {
                            self.0
                                .client
                                .runs()
                                .handle(id)
                                .get()
                                .timeout(
                                    Duration::from_secs(1)
                                        .min(deadline.saturating_duration_since(Instant::now())),
                                )
                                .await
                                .ok()
                                .map(Box::new)
                        } else {
                            None
                        };
                        return Err(Error::InboxEntry {
                            entry: Box::new(entry),
                            run,
                        });
                    }
                    _ => tokio::time::sleep(POLL_INTERVAL).await,
                }
            }
        })
        .await
        .map_err(|_| Error::Timeout)?
    }
    /// Wait for incorporation and the authoritative Run. A blocked, failed, or withdrawn entry returns its disposition.
    pub async fn wait(&self) -> Result<models::RunView, Error> {
        let deadline = Instant::now() + OBSERVATION_TIMEOUT;
        Ok(self
            .incorporated(deadline)
            .await?
            .result_until(deadline, Some(self.thread_id()))
            .await?
            .value)
    }
}

impl RunsHandle {
    pub fn id(&self) -> &str {
        &self.0.ids[0]
    }
    async fn result_until(
        &self,
        deadline: Instant,
        thread: Option<&str>,
    ) -> Result<RawResponse<models::RunView>, Error> {
        timeout_at(deadline, async {
            loop {
                let response = self.get().send_raw().await?;
                let run = &response.value;
                if run.id != self.id() || thread.is_some_and(|id| id != run.thread_id) {
                    return Err(ProtocolError::local(ProtocolKind::InvalidReceipt));
                }
                if is_terminal(&run.status) {
                    return Ok(response);
                }
                tokio::time::sleep(POLL_INTERVAL).await;
            }
        })
        .await
        .map_err(|_| Error::Timeout)?
    }
    /// Poll this particular Run. Resuming returns a distinct successor handle.
    pub async fn result(&self) -> Result<models::RunView, Error> {
        Ok(self
            .result_until(Instant::now() + OBSERVATION_TIMEOUT, None)
            .await?
            .value)
    }
    pub fn resume(&self, answers: HashMap<String, Answer>) -> ResumeRequest {
        ResumeRequest {
            run: self.clone(),
            body: answers_wire(answers),
            key: None,
            timeout: None,
        }
    }
}

#[must_use = "a request must be awaited or sent"]
pub struct ResumeRequest {
    run: RunsHandle,
    body: models::Resume,
    key: Option<String>,
    timeout: Option<Duration>,
}
impl ResumeRequest {
    pub fn input(mut self, input: impl Into<Input>) -> Self {
        self.body.input = Some(Some(Box::new(input.into().into_wire())));
        self
    }
    pub fn idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }
    pub async fn send_raw(self) -> Result<RawResponse<RunsHandle>, Error> {
        let mut request = self.run.resume_request(self.body);
        if let Some(key) = self.key {
            request = request.idempotency_key(key);
        }
        if let Some(timeout) = self.timeout {
            request = request.timeout(timeout);
        }
        let receipt = request.send_raw().await?;
        Ok(RawResponse::new(
            receipt.status,
            receipt.headers,
            self.run.0.client.runs().handle(receipt.value.id),
        ))
    }
}
impl IntoFuture for ResumeRequest {
    type Output = Result<RunsHandle, Error>;
    type IntoFuture = BoxFuture<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move { Ok(self.send_raw().await?.value) })
    }
}

#[derive(Clone)]
pub struct Chat {
    agent: AgentsHandle,
    thread: Arc<Mutex<Option<String>>>,
}
impl Chat {
    pub async fn thread_id(&self) -> Option<String> {
        self.thread.lock().await.clone()
    }
    pub fn run(&self, input: impl Into<Input>) -> ConversationRequest<RunMode> {
        self.agent.run(input).chat(self.thread.clone())
    }
    pub fn submit(&self, input: impl Into<Input>) -> ConversationRequest<SubmitMode> {
        self.agent.submit(input).chat(self.thread.clone())
    }
    pub fn stream(&self, input: impl Into<Input>) -> ConversationRequest<StreamMode> {
        self.agent.stream(input).chat(self.thread.clone())
    }
}
impl AgentsHandle {
    pub fn id(&self) -> &str {
        &self.0.ids[0]
    }
    /// Submit and observe the Run to completion, waiting, failure, or cancellation.
    pub fn run(&self, input: impl Into<Input>) -> ConversationRequest<RunMode> {
        ConversationRequest::new(self.clone(), input.into())
    }
    /// Submit and return an inbox handle without waiting for incorporation.
    pub fn submit(&self, input: impl Into<Input>) -> ConversationRequest<SubmitMode> {
        ConversationRequest::new(self.clone(), input.into())
    }
    /// Submit and open a replayable local Run preview.
    pub fn stream(&self, input: impl Into<Input>) -> ConversationRequest<StreamMode> {
        ConversationRequest::new(self.clone(), input.into())
    }
    pub fn chat(&self, thread: Option<&str>) -> Chat {
        Chat {
            agent: self.clone(),
            thread: Arc::new(Mutex::new(thread.map(str::to_owned))),
        }
    }

    /// Resolve pending approvals and client-side tools explicitly, following successor Runs.
    pub async fn run_tools(
        &self,
        input: impl Into<Input>,
        config: ToolLoopConfig,
    ) -> Result<models::RunView, Error> {
        let mut run = self.run(input).await?;
        for _ in 0..config.max_rounds {
            if run.status != models::RunStatus::Waiting {
                break;
            }
            let mut answers = HashMap::new();
            for call in run.pending_approvals() {
                let Some(handler) = &config.on_approval else {
                    return Ok(run);
                };
                answers.insert(call.tool_call_id.clone(), handler(call.clone()).await);
            }
            for call in run.pending_calls() {
                let Some(handler) = config.tools.get(&call.tool_name) else {
                    return Ok(run);
                };
                let answer = match handler(call.clone()).await {
                    Ok(value) => Answer::returned(value),
                    Err(error) => Answer::failed(error.to_string()),
                };
                answers.insert(call.tool_call_id.clone(), answer);
            }
            if answers.is_empty() {
                break;
            }
            if let Some(callback) = &config.on_step {
                callback(&run);
            }
            run = self
                .0
                .client
                .runs()
                .handle(&run.id)
                .resume(answers)
                .await?
                .result()
                .await?;
        }
        Ok(run)
    }
}

pub type ToolHandler = Box<
    dyn Fn(
            models::PendingCall,
        ) -> BoxFuture<'static, Result<Value, Box<dyn std::error::Error + Send + Sync>>>
        + Send
        + Sync,
>;
pub type ApprovalHandler =
    Box<dyn Fn(models::PendingCall) -> BoxFuture<'static, Answer> + Send + Sync>;
pub type StepHandler = Box<dyn Fn(&models::RunView) + Send + Sync>;
pub struct ToolLoopConfig {
    pub tools: HashMap<String, ToolHandler>,
    pub on_approval: Option<ApprovalHandler>,
    pub on_step: Option<StepHandler>,
    pub max_rounds: usize,
}
impl Default for ToolLoopConfig {
    fn default() -> Self {
        Self {
            tools: HashMap::new(),
            on_approval: None,
            on_step: None,
            max_rounds: 10,
        }
    }
}

pub struct RunMode;
pub struct StreamMode;
pub struct SubmitMode;
enum Target {
    Thread(String),
    Fork(String),
}
#[must_use = "a request must be awaited or sent"]
pub struct ConversationRequest<M> {
    agent: AgentsHandle,
    input: Input,
    target: Option<Target>,
    delivery: Option<Delivery>,
    key: Option<String>,
    timeout: Option<Duration>,
    options: Option<RunOptions>,
    chat: Option<Arc<Mutex<Option<String>>>>,
    mode: std::marker::PhantomData<M>,
}
impl<M> ConversationRequest<M> {
    fn new(agent: AgentsHandle, input: Input) -> Self {
        Self {
            agent,
            input,
            target: None,
            delivery: None,
            key: None,
            timeout: None,
            options: None,
            chat: None,
            mode: std::marker::PhantomData,
        }
    }
    fn chat(mut self, chat: Arc<Mutex<Option<String>>>) -> Self {
        self.chat = Some(chat);
        self
    }
    pub fn thread(mut self, id: impl Into<String>) -> Self {
        self.target = Some(Target::Thread(id.into()));
        self
    }
    pub fn fork(mut self, run_id: impl Into<String>) -> Self {
        self.target = Some(Target::Fork(run_id.into()));
        self
    }
    pub fn delivery(mut self, delivery: Delivery) -> Self {
        self.delivery = Some(delivery);
        self
    }
    pub fn idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }
    pub fn options(mut self, options: RunOptions) -> Self {
        self.options = Some(options);
        self
    }
    async fn submit_until(
        self,
        deadline: Option<Instant>,
    ) -> Result<RawResponse<InboxEntryHandle>, Error> {
        let mut chat = match &self.chat {
            Some(chat) => Some(chat.lock().await),
            None => None,
        };
        let target = self
            .target
            .or_else(|| chat.as_deref().and_then(Clone::clone).map(Target::Thread));
        let client = &self.agent.0.client;
        let agent = self.agent.id().to_owned();
        let input = self.input.into_wire();
        let options = self.options.map(Box::new);
        let remaining = deadline.map(|end| end.saturating_duration_since(Instant::now()));
        macro_rules! dispatch {
            ($builder:expr) => {{
                let mut builder = $builder;
                if let Some(key) = self.key {
                    builder = builder.idempotency_key(key);
                }
                if let Some(duration) = remaining {
                    builder = builder.timeout(duration);
                }
                builder.send_raw().await?
            }};
        }
        let response = match target {
            Some(Target::Thread(id)) => {
                let mut body = models::Message::new(agent, input);
                body.options = options;
                body.delivery = self.delivery;
                dispatch!(client.threads().handle(id).inbox().create(body))
            }
            Some(Target::Fork(id)) => {
                let mut body = models::Fork::new(agent, input);
                body.options = options;
                body.delivery = self.delivery;
                dispatch!(client.runs().handle(id).fork(body))
            }
            None => {
                let mut body = models::NewThread::new(agent, input);
                body.options = options;
                body.delivery = self.delivery;
                dispatch!(client.threads().create(body))
            }
        };
        if let Some(chat) = chat.as_deref_mut() {
            *chat = Some(response.value.thread_id().to_owned());
        }
        Ok(response)
    }
    fn deadline(&self) -> Instant {
        Instant::now() + self.timeout.unwrap_or(OBSERVATION_TIMEOUT)
    }
}
impl ConversationRequest<RunMode> {
    /// Return the HTTP evidence for the final Run readback.
    pub async fn send_raw(self) -> Result<RawResponse<models::RunView>, Error> {
        let deadline = self.deadline();
        let submitted = self.submit_until(Some(deadline)).await?.value;
        let run = submitted.incorporated(deadline).await?;
        let settled = run
            .result_until(deadline, Some(submitted.thread_id()))
            .await?;
        Ok(settled)
    }
}
impl ConversationRequest<SubmitMode> {
    pub async fn send_raw(self) -> Result<RawResponse<InboxEntryHandle>, Error> {
        let deadline = self.timeout.map(|timeout| Instant::now() + timeout);
        self.submit_until(deadline).await
    }
}
impl ConversationRequest<StreamMode> {
    pub async fn send_raw(self) -> Result<RawResponse<RunStream>, Error> {
        let deadline = self.deadline();
        let response = self.submit_until(Some(deadline)).await?;
        let run = response.value.incorporated(deadline).await?;
        let thread_id = response.value.thread_id().to_owned();
        let stream = ThreadStream::new(
            response.value.0.client.clone(),
            thread_id.clone(),
            StreamOptions::default(),
        )?;
        Ok(RawResponse::new(
            response.status,
            response.headers,
            RunStream {
                run,
                thread_id,
                stream,
                preview: Preview::default(),
                deadline,
                terminal_position: None,
                drain_deadline: None,
                preview_complete: false,
                fragments: crate::events::Fragments::default(),
            },
        ))
    }
}
macro_rules! into_future {
    ($mode:ident, $result:ty) => {
        impl IntoFuture for ConversationRequest<$mode> {
            type Output = Result<$result, Error>;
            type IntoFuture = BoxFuture<'static, Self::Output>;
            fn into_future(self) -> Self::IntoFuture {
                Box::pin(async move { Ok(self.send_raw().await?.value) })
            }
        }
    };
}
into_future!(SubmitMode, InboxEntryHandle);
into_future!(RunMode, models::RunView);
into_future!(StreamMode, RunStream);

pub struct RunStream {
    run: RunsHandle,
    thread_id: String,
    stream: ThreadStream,
    preview: Preview,
    deadline: Instant,
    terminal_position: Option<(i64, i64)>,
    drain_deadline: Option<Instant>,
    preview_complete: bool,
    fragments: crate::events::Fragments,
}
impl RunStream {
    pub fn run(&self) -> &RunsHandle {
        &self.run
    }
    pub async fn next_event(&mut self) -> Result<Option<ThreadFrame>, Error> {
        if self.preview_complete {
            return Ok(None);
        }
        let read = async {
            loop {
                let frame = if let Some(deadline) = self.drain_deadline {
                    timeout_at(deadline, self.stream.next())
                        .await
                        .map_err(|_| {
                            self.preview
                                .interrupt(crate::PreviewInterruptedKind::MissingTerminalBoundary)
                        })?
                } else {
                    // A Thread stream follows the current Run only. Sealing can
                    // clear that pointer before the final boundary reaches this reader.
                    let settled = async {
                        tokio::time::sleep(PREVIEW_IDLE_CHECK).await;
                        if self
                            .run
                            .result_until(self.deadline, Some(&self.thread_id))
                            .await
                            .is_err()
                        {
                            // Preview can still succeed if independent readback fails.
                            std::future::pending::<()>().await;
                        }
                    };
                    tokio::select! {
                        biased;
                        frame = self.stream.next() => frame,
                        () = settled => {
                            self.drain_deadline = Some(Instant::now() + PREVIEW_DRAIN);
                            continue;
                        }
                    }
                }?;
                let Some(frame) = frame else {
                    return Err(ProtocolError::local(ProtocolKind::IncompleteFrame));
                };
                let id = match &frame {
                    ThreadFrame::Delta { data, .. } => &data.run_id,
                    ThreadFrame::Boundary { data, .. } => &data.run_id,
                    ThreadFrame::Gap(data) => &data.run_id,
                    ThreadFrame::Reset(data) => &data.run_id,
                    ThreadFrame::Changed(_) => continue,
                };
                if id != self.run.id() {
                    continue;
                }
                match &frame {
                    ThreadFrame::Delta { data, .. }
                        if data.event.get("subagentRunId").is_none_or(Value::is_null)
                            && data.event.get("type").and_then(Value::as_str).is_some_and(
                                |kind| matches!(kind, "RUN_FINISHED" | "RUN_ERROR"),
                            ) =>
                    {
                        self.terminal_position = Some((data.attempt, data.sequence));
                    }
                    ThreadFrame::Boundary { data, .. }
                        if self.terminal_position.is_some_and(|(attempt, sequence)| {
                            (attempt == data.attempt) && data.sequence >= sequence
                        }) =>
                    {
                        self.preview_complete = true;
                    }
                    ThreadFrame::Reset(_) | ThreadFrame::Gap(_) => self.terminal_position = None,
                    _ => {}
                }
                return Ok(Some(frame));
            }
        };
        timeout_at(self.deadline, read)
            .await
            .map_err(|_| Error::Timeout)?
    }
    /// Read a typed AG-UI event, reassembling fragmented custom events.
    pub async fn next_ag_ui_event(&mut self) -> Result<Option<crate::AgUiEvent>, Error> {
        while let Some(frame) = self.next_event().await? {
            match frame {
                ThreadFrame::Delta { data, .. } => {
                    if let Some(event) = self.fragments.push(data.event)? {
                        return crate::AgUiEvent::decode(&event).map(Some);
                    }
                }
                ThreadFrame::Gap(_) | ThreadFrame::Reset(_) => {
                    self.fragments.clear();
                    return Err(ProtocolError::local(ProtocolKind::IncompleteFrame));
                }
                _ => {}
            }
        }
        Ok(None)
    }
    pub fn text_stream(&mut self) -> impl Stream<Item = Result<String, Error>> + '_ {
        stream::try_unfold(self, |state| async {
            while let Some(frame) = state.next_event().await? {
                if let Some(text) = state.preview.project(&frame)? {
                    return Ok(Some((text, state)));
                }
            }
            Ok(None)
        })
    }
    pub async fn result(mut self) -> Result<models::RunView, Error> {
        self.stream.close();
        // Observation can still be recovered if the preview has timed out.
        Ok(self
            .run
            .result_until(Instant::now() + OBSERVATION_TIMEOUT, Some(&self.thread_id))
            .await?
            .value)
    }
}

impl ThreadsHandleToolExecutionsHandle {
    pub fn succeed(&self, value: Value) -> RespondToToolExecutionRequest {
        self.respond(models::Response::Succeeded(Box::new(
            models::SuccessfulResponse::new(
                models::successful_response::Status::Succeeded,
                Some(value),
            ),
        )))
    }
    pub fn fail(&self, error: impl Into<String>) -> RespondToToolExecutionRequest {
        self.respond(models::Response::Failed(Box::new(
            models::FailedResponse::new(error.into(), models::failed_response::Status::Failed),
        )))
    }
}
impl RunsHandleMcpInputsHandle {
    pub fn accept(&self, content: HashMap<String, Value>) -> RespondToMcpInputRequest {
        self.respond(models::McpInputResponse {
            action: models::mcp_input_response::Action::Accept,
            content: Some(Some(content)),
        })
    }
    pub fn decline(&self) -> RespondToMcpInputRequest {
        self.respond(models::McpInputResponse::new(
            models::mcp_input_response::Action::Decline,
        ))
    }
    pub fn cancel(&self) -> RespondToMcpInputRequest {
        self.respond(models::McpInputResponse::new(
            models::mcp_input_response::Action::Cancel,
        ))
    }
}

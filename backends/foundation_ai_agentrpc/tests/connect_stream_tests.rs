#![cfg(unix)]
#![recursion_limit = "256"]
//! T7 — `ChatStream` over Connect on real loopback TCP, proven unbuffered.
//!
//! WHY: a long answer must reach the client token by token, never assembled
//! server-side first.
//!
//! HOW: a gated model emits token `k + 1` only after the *client* has received
//! token `k`. A server (or client) that buffers the stream before forwarding
//! never opens the gate, the gate times out, and the turn fails.
//!
//! The gate never blocks a thread: the model yields `Stream::Delayed` until it
//! may continue. And the unbuffered proof runs Connect over h2c: the HTTP/1.1
//! server blocks its valtron worker in `poll(2)` for a whole call, and a client
//! task parked on that same worker (client and server share the pool in a
//! test) then stalls until the call ends — a known starvation bug (LEARNINGS
//! 01 T7, backlog), not buffering. HTTP/1.1 streaming is still round-tripped
//! below with an ungated producer.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use foundation_ai::agentic::testing::{mock_text, zero_usage, MockModelProvider};
use foundation_ai::errors::GenerationResult;
use foundation_ai::types::{
    Messages, Model, ModelId, ModelInteraction, ModelOutput, ModelParams, ModelProviderDescriptor,
    ModelSpec, ModelState, ModelStreamBox, TextBasedFormatter, ToolFormatter, UsageReport,
};
use foundation_ai_agentrpc::core::config::{ModelDisconnectPolicy, TurnLimits};
use foundation_ai_agentrpc::core::model::{
    AgentRpcFuture, ModelCapabilities, ModelCatalog, ModelRequest,
};
use foundation_ai_agentrpc::host::native::{
    NativeHost, NativeHostConfig, NativeSecurity, RunningServer,
};
use foundation_ai_agentrpc::proto::v1::__buffa::oneof::turn_event::Event;
use foundation_ai_agentrpc::proto::v1::agent_service::AgentServiceClient;
use foundation_ai_agentrpc::proto::v1::DestroyInstanceRequest;
use foundation_ai_agentrpc::proto::v1::{ChatRequest, CreateInstanceRequest};
use foundation_ai_agentrpc::{AgentRpcServer, ModelHandle};
use foundation_ai_agentrpc::{Device, ModelKind};
use foundation_connectrpc::{
    CancelSignal, ClientOptions, Code, H1Transport, H2Transport, Request, RpcCtx, Transport,
};
use foundation_core::valtron::{valtron_test, Stream, WakeCallback, WakeResult, WakeableStream};
use foundation_netio::http::NativeHttpClient;

const TOKENS: [&str; 5] = ["alpha ", "bravo ", "charlie ", "delta ", "echo"];
const GATE_TIMEOUT: Duration = Duration::from_secs(10);

/// Counts the tokens the client has received.
#[derive(Default)]
struct Gate {
    seen: AtomicUsize,
    generations: AtomicUsize,
    generation_dropped: CancelSignal,
    generation_finished: CancelSignal,
    prompts: Mutex<Vec<Vec<Messages>>>,
    parked: Option<ParkedGate>,
    delay: Option<(Duration, CancelSignal)>,
}

#[derive(Default)]
struct ParkedGate {
    registered: CancelSignal,
    wake: Mutex<Option<WakeCallback>>,
}

impl Gate {
    fn client_saw_one(&self) {
        self.seen.fetch_add(1, Ordering::SeqCst);
        if let Some(parked) = &self.parked {
            let wake = parked.wake.lock().expect("gate wake lock").take();
            if let Some(wake) = wake {
                wake();
            }
        }
    }

    fn client_has_seen(&self, n: usize) -> bool {
        self.seen.load(Ordering::SeqCst) >= n
    }
}

#[derive(Clone)]
struct GatedModel {
    gate: Arc<Gate>,
}

impl Model for GatedModel {
    fn spec(&self) -> ModelSpec {
        ModelSpec {
            name: "gated".into(),
            id: ModelId::Name("gated".into(), None),
            devices: None,
            model_location: None,
            lora_location: None,
        }
    }

    fn tool_formatter(&self) -> Box<dyn ToolFormatter> {
        Box::new(TextBasedFormatter)
    }

    fn descriptor(&self) -> Option<ModelProviderDescriptor> {
        None
    }

    fn costing(&self) -> GenerationResult<UsageReport> {
        Ok(zero_usage())
    }

    fn generate(
        &self,
        _interaction: ModelInteraction,
        _specs: Option<ModelParams>,
    ) -> GenerationResult<Vec<Messages>> {
        Ok(vec![mock_text(&TOKENS.concat())])
    }

    fn stream(
        &self,
        interaction: ModelInteraction,
        _specs: Option<ModelParams>,
    ) -> GenerationResult<ModelStreamBox> {
        self.gate
            .prompts
            .lock()
            .expect("model prompt lock")
            .push(interaction.messages);
        Ok(Box::new(GatedStream {
            gate: Arc::clone(&self.gate),
            first_generation: self.gate.generations.fetch_add(1, Ordering::SeqCst) == 0,
            next: 0,
            started: false,
            done: false,
            waiting_since: None,
        }))
    }
}

struct GatedStream {
    gate: Arc<Gate>,
    first_generation: bool,
    next: usize,
    started: bool,
    done: bool,
    waiting_since: Option<Instant>,
}

impl WakeableStream for GatedStream {
    fn wake(&mut self, wake: WakeCallback) -> WakeResult {
        let Some(parked) = &self.gate.parked else {
            return WakeResult::NotSupported;
        };
        {
            let mut stored = parked.wake.lock().expect("gate wake lock");
            if self.gate.client_has_seen(self.next) {
                drop(stored);
                wake();
                return WakeResult::Successful;
            }
            *stored = Some(wake);
        }
        parked.registered.cancel();
        WakeResult::Successful
    }
}

impl Drop for GatedStream {
    fn drop(&mut self) {
        if self.first_generation && self.next == 1 && !self.done {
            self.gate.generation_dropped.cancel();
        }
    }
}

impl Iterator for GatedStream {
    type Item = Stream<Messages, ModelState>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        if !self.started {
            self.started = true;
            return Some(Stream::Init);
        }
        if self.next == TOKENS.len() {
            self.done = true;
            self.gate.generation_finished.cancel();
            return Some(Stream::Pending(ModelState::Finished));
        }
        if self.next > 0 && !self.gate.client_has_seen(self.next) {
            if self.gate.parked.is_some() {
                return Some(Stream::Wait);
            }
            let since = *self.waiting_since.get_or_insert_with(Instant::now);
            if since.elapsed() > GATE_TIMEOUT {
                self.done = true;
                return Some(Stream::Pending(ModelState::Error(format!(
                    "client never received token {} — the stream is buffered",
                    self.next
                ))));
            }
            // Ask to be polled again without blocking a worker.
            if let Some((duration, began)) =
                self.gate.delay.as_ref().filter(|_| self.first_generation)
            {
                began.cancel();
                return Some(Stream::Delayed(*duration));
            }
            return Some(Stream::Delayed(Duration::from_millis(2)));
        }
        self.waiting_since = None;
        let token = TOKENS[self.next];
        self.next += 1;
        Some(Stream::Next(mock_text(token)))
    }
}

fn client(base_url: &str) -> AgentServiceClient {
    let transport: Arc<dyn Transport> =
        Arc::new(H1Transport::new(Arc::new(NativeHttpClient::from_system())));
    AgentServiceClient::new(transport, base_url, ClientOptions::new().with_connect())
        .expect("client")
}

/// Connect over HTTP/2 cleartext.
fn h2_client(base_url: &str) -> AgentServiceClient {
    let transport: Arc<dyn Transport> = Arc::new(H2Transport::new());
    AgentServiceClient::new(transport, base_url, ClientOptions::new().with_connect())
        .expect("client")
}

fn ctx() -> RpcCtx {
    // The tests in this binary share valtron's one global worker pool. The
    // gated test holds workers while it waits for the client to receive each
    // token, so on a small CI runner another test's server task can wait tens
    // of seconds for a worker. The deadline must outlast that starvation; a
    // real hang still fails the test, only later.
    RpcCtx::background().with_deadline(Duration::from_secs(120))
}

#[valtron_test(threads = 12)]
async fn chat_stream_delivers_each_token_before_the_next_is_produced() {
    let gate = Arc::new(Gate::default());
    let model = ModelHandle::from_model(
        "gated",
        ModelKind::Candle,
        Device::Cpu,
        GatedModel {
            gate: Arc::clone(&gate),
        },
    );
    let server = AgentRpcServer::builder()
        .with_ctx(foundation_context::Ctx::host())
        .with_model(model)
        .insecure_plaintext()
        .build()
        .expect("server builds")
        .serve("127.0.0.1:0")
        .expect("serves");
    let client = h2_client(&server.base_url());

    client
        .create_instance(
            ctx(),
            Request::new(CreateInstanceRequest {
                name: "alpha".into(),
                ..Default::default()
            }),
        )
        .await
        .expect("create");

    let mut stream = client
        .chat_stream(
            ctx(),
            Request::new(ChatRequest {
                instance: "alpha".into(),
                prompt: "talk to me".into(),
                ..Default::default()
            }),
        )
        .await
        .expect("open stream");

    let mut texts = Vec::new();
    let mut done = None;
    while let Some(event) = stream.receive().await.expect("receive") {
        match event.event {
            Some(Event::Text(text)) => {
                texts.push(text);
                gate.client_saw_one();
            }
            Some(Event::Done(summary)) => done = Some(summary),
            Some(Event::Failed(failed)) => panic!("turn failed: {}", failed.message),
            _ => {}
        }
    }

    assert_eq!(
        texts,
        TOKENS.map(String::from).to_vec(),
        "every token, in order"
    );
    let done = done.expect("a terminal Done event");
    assert!(done.message_count > 0);

    server.graceful_shutdown().expect("clean shutdown");
}

#[valtron_test(threads = 12)]
async fn chat_stream_disconnect_stops_the_active_generation() {
    assert_disconnect_stops_generation(Gate::default()).await;
}

#[valtron_test(threads = 12)]
async fn chat_stream_disconnect_wakes_and_stops_a_parked_generation() {
    assert_disconnect_stops_generation(Gate {
        parked: Some(ParkedGate::default()),
        ..Gate::default()
    })
    .await;
}

async fn assert_disconnect_stops_generation(gate: Gate) {
    let gate = Arc::new(gate);
    let host_ctx = foundation_context::Ctx::host();
    let server = gated_server(host_ctx.clone(), &gate)
        .serve("127.0.0.1:0")
        .expect("serves");
    let client = h2_client(&server.base_url());
    client
        .create_instance(
            ctx(),
            Request::new(CreateInstanceRequest {
                name: "alpha".into(),
                ..Default::default()
            }),
        )
        .await
        .expect("create");

    let mut stream = client
        .chat_stream(
            ctx(),
            Request::new(ChatRequest {
                instance: "alpha".into(),
                prompt: "start a generation".into(),
                ..Default::default()
            }),
        )
        .await
        .expect("open stream");
    let first = stream
        .receive()
        .await
        .expect("receive")
        .expect("first token");
    assert!(matches!(first.event, Some(Event::Text(text)) if text == TOKENS[0]));
    if let Some(parked) = &gate.parked {
        assert!(
            wait_for_signal(&parked.registered, &host_ctx).await,
            "the model must register a wake before the disconnect"
        );
    }
    assert!(!gate.generation_dropped.is_canceled());

    // Keep the next token blocked and disconnect the response.
    drop(stream);
    let stopped = wait_for_signal(&gate.generation_dropped, &host_ctx).await;
    if !stopped {
        for _ in TOKENS {
            gate.client_saw_one();
        }
    }
    assert!(
        stopped,
        "the disconnect must release the unfinished model stream"
    );

    server.graceful_shutdown().expect("clean shutdown");
}

#[valtron_test(threads = 12)]
async fn a_reconnected_turn_does_not_inherit_the_prior_turns_abort() {
    use foundation_ai_agentrpc::proto::v1::agent_service::AgentService;
    use futures::StreamExt;

    let delayed = CancelSignal::new();
    let gate = Arc::new(Gate {
        delay: Some((GATE_TIMEOUT, delayed.clone())),
        ..Gate::default()
    });
    let host_ctx = foundation_context::Ctx::host();
    let server = gated_server(host_ctx.clone(), &gate);
    let service = server.service();
    service
        .create_instance(
            ctx(),
            Request::new(CreateInstanceRequest {
                name: "alpha".into(),
                ..Default::default()
            }),
        )
        .await
        .expect("create");

    let request = |prompt: &str| {
        Request::new(ChatRequest {
            instance: "alpha".into(),
            prompt: prompt.into(),
            ..Default::default()
        })
    };
    let mut first = service
        .chat_stream(ctx(), request("start a generation"))
        .await
        .expect("first stream");
    let event = first.next().await.expect("first token").expect("event");
    assert!(matches!(event.event, Some(Event::Text(text)) if text == TOKENS[0]));
    assert!(wait_for_signal(&delayed, &host_ctx).await);

    drop(first);
    let mut second = service
        .chat_stream(ctx(), request("start another generation"))
        .await
        .expect("second stream");
    let event = second
        .next()
        .await
        .expect("second turn's first event")
        .expect("event");
    assert!(
        matches!(event.event, Some(Event::Text(ref text)) if text == TOKENS[0]),
        "the second turn must generate text: {:?}",
        event.event,
    );
    let stopped = wait_for_signal(&gate.generation_dropped, &host_ctx).await;
    for _ in TOKENS {
        gate.client_saw_one();
    }
    assert!(
        stopped,
        "the first generation must stop before its delay ends"
    );

    let mut done = false;
    while let Some(event) = second.next().await {
        match event.expect("second turn event").event {
            Some(Event::Done(_)) => done = true,
            Some(Event::Failed(failure)) => panic!("second turn failed: {}", failure.message),
            _ => {}
        }
    }
    assert!(done, "the second turn must complete");
}

fn gated_server(ctx: foundation_context::Ctx, gate: &Arc<Gate>) -> AgentRpcServer {
    AgentRpcServer::builder()
        .with_ctx(ctx)
        .with_model(ModelHandle::from_model(
            "gated",
            ModelKind::Candle,
            Device::Cpu,
            GatedModel {
                gate: Arc::clone(gate),
            },
        ))
        .insecure_plaintext()
        .build()
        .expect("server builds")
}

async fn wait_for_signal(signal: &CancelSignal, ctx: &foundation_context::Ctx) -> bool {
    use futures::future::{select, Either};

    let deadline = ctx.clock().now() + GATE_TIMEOUT / 2;
    let timeout = ctx.timer().sleep_until(ctx.clone(), deadline);
    matches!(
        select(Box::pin(signal.cancelled()), timeout).await,
        Either::Left(_)
    )
}

struct GatedCatalog(ModelHandle);

impl ModelCatalog for GatedCatalog {
    fn capabilities(&self) -> ModelCapabilities {
        ModelCapabilities {
            kinds: Vec::new(),
            models: Vec::new(),
        }
    }

    fn resolve<'a>(&'a self, _request: &'a ModelRequest) -> AgentRpcFuture<'a, ModelHandle> {
        Box::pin(async { Ok(self.0.clone()) })
    }
}

async fn native_gated_host(
    directory: &std::path::Path,
    host_ctx: foundation_context::Ctx,
    gate: Arc<Gate>,
    turns: TurnLimits,
) -> (RunningServer, AgentServiceClient) {
    let catalog = GatedCatalog(ModelHandle::from_model(
        "gated",
        ModelKind::Candle,
        Device::Cpu,
        GatedModel { gate },
    ));
    let mut config = NativeHostConfig::default()
        .with_state_dir(directory)
        .with_bind("127.0.0.1:0")
        .with_security(NativeSecurity::InsecurePlaintext)
        .with_catalog(Arc::new(catalog))
        .with_preload(false);
    config.turns = turns;
    config.http.shutdown_grace = Duration::from_millis(250);
    let server = NativeHost::start(config, host_ctx)
        .await
        .expect("native host");
    let client = h2_client(server.base_url());
    client
        .create_instance(
            ctx(),
            Request::new(CreateInstanceRequest {
                name: "alpha".into(),
                ..Default::default()
            }),
        )
        .await
        .expect("create instance");
    (server, client)
}

fn chat_prompt(prompt: &str) -> Request<ChatRequest> {
    Request::new(ChatRequest {
        instance: "alpha".into(),
        prompt: prompt.into(),
        ..Default::default()
    })
}

#[valtron_test(threads = 12)]
async fn native_model_continuation_saves_the_same_turn_once() {
    let directory = tempfile::tempdir().expect("state directory");
    let host_ctx = foundation_core::env::host();
    let gate = Arc::new(Gate {
        parked: Some(ParkedGate::default()),
        ..Gate::default()
    });
    let turns = TurnLimits::default().with_model_disconnect_policy(ModelDisconnectPolicy::Continue);
    let (server, client) =
        native_gated_host(directory.path(), host_ctx.clone(), Arc::clone(&gate), turns).await;
    let mut stream = client
        .chat_stream(ctx(), chat_prompt("first turn"))
        .await
        .expect("first stream");
    let first = stream
        .receive()
        .await
        .expect("first result")
        .expect("first token");
    assert!(matches!(first.event, Some(Event::Text(text)) if text == TOKENS[0]));
    assert!(wait_for_signal(&gate.parked.as_ref().unwrap().registered, &host_ctx).await);
    drop(stream);

    match client.chat_stream(ctx(), chat_prompt("too early")).await {
        Err(error) => assert_eq!(error.current_context().code(), Code::Aborted),
        Ok(mut other) => {
            let error = other
                .receive()
                .await
                .expect_err("running turn still owns the instance");
            assert_eq!(error.current_context().code(), Code::Aborted);
        }
    }
    assert_eq!(gate.generations.load(Ordering::SeqCst), 1);
    assert!(!gate.generation_dropped.is_canceled());
    for _ in TOKENS {
        gate.client_saw_one();
    }
    assert!(wait_for_signal(&gate.generation_finished, &host_ctx).await);

    let deadline = host_ctx.clock().now() + GATE_TIMEOUT / 2;
    loop {
        match client
            .chat(ctx(), chat_prompt("read the previous answer"))
            .await
        {
            Ok(_) => break,
            Err(error) if error.current_context().code() == Code::Aborted => {
                assert!(
                    host_ctx.clock().now() < deadline,
                    "turn never released its claim"
                );
                foundation_context::timer::sleep_for(Duration::from_millis(10), &host_ctx).await;
            }
            Err(error) => panic!("following turn failed: {error}"),
        }
    }
    assert_eq!(gate.generations.load(Ordering::SeqCst), 2);
    let answer = TOKENS.concat();
    {
        let prompts = gate.prompts.lock().expect("model prompt lock");
        let history = &prompts[1];
        let answers = history.iter().filter(|message| {
            matches!(message, Messages::Assistant { content: ModelOutput::Text(text), .. } if text.content == answer)
        }).count();
        assert_eq!(
            answers, 1,
            "the following turn reads one complete answer from history"
        );
    }
    server.graceful_shutdown().expect("clean shutdown");
}

#[valtron_test(threads = 12)]
async fn native_detached_models_still_stop_for_limits_destroy_and_shutdown() {
    for reason in ["cancel", "deadline", "destroy", "shutdown"] {
        let directory = tempfile::tempdir().expect("state directory");
        let host_ctx = foundation_core::env::host();
        let gate = Arc::new(Gate {
            parked: Some(ParkedGate::default()),
            ..Gate::default()
        });
        let mut turns = TurnLimits::default();
        if reason != "cancel" {
            turns = turns.with_model_disconnect_policy(ModelDisconnectPolicy::Continue);
        }
        if reason == "deadline" {
            turns = turns.with_max_duration(Some(Duration::from_secs(3)));
        }
        let (server, client) =
            native_gated_host(directory.path(), host_ctx.clone(), Arc::clone(&gate), turns).await;
        let mut stream = client
            .chat_stream(ctx(), chat_prompt("hold the model"))
            .await
            .expect("accept turn");
        let first = stream
            .receive()
            .await
            .expect("first result")
            .expect("first token");
        assert!(matches!(first.event, Some(Event::Text(text)) if text == TOKENS[0]));
        assert!(wait_for_signal(&gate.parked.as_ref().unwrap().registered, &host_ctx).await);
        drop(stream);
        if reason == "destroy" {
            client
                .destroy_instance(
                    ctx(),
                    Request::new(DestroyInstanceRequest {
                        name: "alpha".into(),
                        ..Default::default()
                    }),
                )
                .await
                .expect("destroy instance");
        }
        let mut server = Some(server);
        if reason == "shutdown" {
            server
                .take()
                .unwrap()
                .graceful_shutdown()
                .expect("clean shutdown");
        }
        assert!(
            wait_for_signal(&gate.generation_dropped, &host_ctx).await,
            "model did not stop for {reason}"
        );
        assert!(
            !gate.generation_finished.is_canceled(),
            "the model completed after {reason}"
        );
        if let Some(server) = server {
            server.graceful_shutdown().expect("clean shutdown");
        }
    }
}

/// Connect streaming over HTTP/1.1: every event arrives, then `Done`.
#[valtron_test(threads = 8)]
async fn chat_stream_round_trips_over_http1() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("one "), mock_text("two")]);
    let server = AgentRpcServer::builder()
        .with_ctx(foundation_context::Ctx::host())
        .with_model(ModelHandle::from_router(
            "mock",
            ModelKind::Api,
            Device::Remote,
            "mock",
            mock.into_router(),
        ))
        .insecure_plaintext()
        .build()
        .expect("server builds")
        .serve("127.0.0.1:0")
        .expect("serves");
    let client = client(&server.base_url());
    client
        .create_instance(
            ctx(),
            Request::new(CreateInstanceRequest {
                name: "alpha".into(),
                ..Default::default()
            }),
        )
        .await
        .expect("create");
    let mut stream = client
        .chat_stream(
            ctx(),
            Request::new(ChatRequest {
                instance: "alpha".into(),
                prompt: "count".into(),
                ..Default::default()
            }),
        )
        .await
        .expect("open stream");
    let mut texts = Vec::new();
    let mut done = false;
    while let Some(event) = stream.receive().await.expect("receive") {
        match event.event {
            Some(Event::Text(t)) => texts.push(t),
            Some(Event::Done(_)) => done = true,
            Some(Event::Failed(f)) => panic!("turn failed: {}", f.message),
            _ => {}
        }
    }
    assert_eq!(texts, vec!["one ".to_string(), "two".to_string()]);
    assert!(done, "a terminal Done event");
    server.graceful_shutdown().expect("clean shutdown");
}

/// The same gate without the network: the service's event stream itself
/// yields each token as it is produced.
#[valtron_test(threads = 8)]
async fn the_service_stream_is_unbuffered_in_process() {
    use foundation_ai_agentrpc::proto::v1::agent_service::AgentService;
    use futures::StreamExt;

    let gate = Arc::new(Gate::default());
    let server = AgentRpcServer::builder()
        .with_ctx(foundation_context::Ctx::host())
        .with_model(ModelHandle::from_model(
            "gated",
            ModelKind::Candle,
            Device::Cpu,
            GatedModel {
                gate: Arc::clone(&gate),
            },
        ))
        .insecure_plaintext()
        .build()
        .expect("server builds");
    let svc = Arc::clone(server.service());
    svc.create_instance(
        ctx(),
        Request::new(CreateInstanceRequest {
            name: "alpha".into(),
            ..Default::default()
        }),
    )
    .await
    .expect("create");
    let mut events = svc
        .chat_stream(
            ctx(),
            Request::new(ChatRequest {
                instance: "alpha".into(),
                prompt: "hi".into(),
                ..Default::default()
            }),
        )
        .await
        .expect("stream");
    let mut texts = Vec::new();
    while let Some(event) = events.next().await {
        match event.expect("event").event {
            Some(Event::Text(t)) => {
                texts.push(t);
                gate.client_saw_one();
            }
            Some(Event::Failed(f)) => panic!("turn failed: {}", f.message),
            _ => {}
        }
    }
    assert_eq!(texts.len(), TOKENS.len());
}

#[valtron_test(threads = 8)]
async fn chat_stream_on_a_missing_instance_is_not_found() {
    let gate = Arc::new(Gate::default());
    let server = AgentRpcServer::builder()
        .with_ctx(foundation_context::Ctx::host())
        .with_model(ModelHandle::from_model(
            "gated",
            ModelKind::Candle,
            Device::Cpu,
            GatedModel { gate },
        ))
        .insecure_plaintext()
        .build()
        .expect("server builds")
        .serve("127.0.0.1:0")
        .expect("serves");
    let client = client(&server.base_url());

    let opened = client
        .chat_stream(
            ctx(),
            Request::new(ChatRequest {
                instance: "nobody".into(),
                prompt: "hi".into(),
                ..Default::default()
            }),
        )
        .await;
    let err = match opened {
        Err(err) => err,
        Ok(mut stream) => stream.receive().await.expect_err("stream must fail"),
    };
    assert_eq!(err.current_context().code(), Code::NotFound);

    server.graceful_shutdown().expect("clean shutdown");
}

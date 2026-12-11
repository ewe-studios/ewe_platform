//! Provider-level server-sent event (SSE) wake tests on wasm.
//!
//! WHY: the sync wasm SSE path must wake the consumer that parked on it. Two
//! consumers exist:
//!
//! - the host coroutine, which awaits the turn stream directly (the
//!   `cf-cloud-provider` example does this and worked before the fix);
//! - a valtron task, which is how the agent RPC turn consumes the same stream
//!   inside a Durable Object. That consumer failed: the fetch promise woke a
//!   detached `spawn_local` task, not the valtron consumer, so the turn burned
//!   its central processing unit (CPU) budget (issue #1327).
//!
//! WHAT: three tests drive the same `OpenAIProvider` against a mock `fetch`
//! whose body is a host `ReadableStream` fed by `setTimeout`:
//!
//! - the host coroutine awaits the agent turn text stream directly;
//! - a valtron task runs the same turn collector (`from_future` + `execute`);
//! - a valtron task drives `Model::stream` itself, with `park_on` on `Wait`.
//!
//! The last two prove the fetch promise wakes a parked valtron task.
//!
//! HOW: `globalThis.fetch` is replaced for the test and put back afterwards.
//! The mock guards `enqueue` and `close`: the consumer may drop the reader
//! before a timer runs, and an unguarded close on a cancelled controller throws
//! an uncaught error that kills the Deno host.

use foundation_ai::agentic::{AgentSession, TurnTextEvent};
use foundation_ai::backends::openai_provider::{OpenAIConfig, OpenAIModel, OpenAIProvider};
use foundation_ai::types::{
    MessageRole, Messages, Model, ModelId, ModelInteraction, ModelOutput, ModelProvider,
    ModelState, ModelStreamBox, TextContent, ToolDeclarations, UserModelContent,
};
use foundation_context::Ctx;
use foundation_core::valtron::{
    self, park_on, Stream, StreamSpread, TaskIterator, TaskSpread, TaskStatus,
};
use foundation_macros::valtron_bindgen;
use foundation_netio::HttpClientBuilder;
use foundation_testbed::bindgen::wasm_bindgen::{JsCast, JsValue};
use foundation_testbed::bindgen::{js_sys, wasm_bindgen_futures};
use futures_lite::StreamExt;
use wasm_bindgen_test::wasm_bindgen_test;

/// Yield to the host event loop with a zero-delay timer.
async fn yield_host() {
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let global = js_sys::global();
        let set_timeout = js_sys::Reflect::get(&global, &JsValue::from_str("setTimeout"))
            .ok()
            .and_then(|value| value.dyn_into::<js_sys::Function>().ok());
        if let Some(set_timeout) = set_timeout {
            let _ = set_timeout.call2(&global, &resolve, &JsValue::from_f64(0.0));
        } else {
            let _ = resolve.call0(&JsValue::UNDEFINED);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}

/// Install a `fetch` that answers the provider request with three SSE frames
/// on host timers, then closes. The previous `fetch` is saved for restore.
fn install_sse_fetch() {
    js_sys::eval(
        r#"(function () {
            const encoder = new TextEncoder();
            const chunks = [
                'data: {"id":"c1","object":"chat.completion.chunk","created":0,"model":"gpt-4","choices":[{"index":0,"delta":{"content":"Hello"},"finish_reason":null}]}\n\n',
                'data: {"id":"c1","object":"chat.completion.chunk","created":0,"model":"gpt-4","choices":[{"index":0,"delta":{"content":" world"},"finish_reason":null}]}\n\n',
                'data: [DONE]\n\n',
            ];
            globalThis.__sse_provider_previous_fetch = globalThis.fetch;
            globalThis.fetch = (input) => {
                const url = typeof input === 'string' ? input : (input && input.url) || '';
                // The provider resolves the catalog (`/models`) and starts a
                // model-metadata lookup (`/models/{name}`) in the background.
                // Answer both with JSON so neither reaches a real network and
                // both finish at once.
                if (url.includes('/models')) {
                    return Promise.resolve(new Response(
                        '{"id":"gpt-4","object":"model","created":0,"owned_by":"openai"}',
                        { status: 200, headers: { 'content-type': 'application/json' } },
                    ));
                }
                return Promise.resolve(new Response(
                    new ReadableStream({
                        start(controller) {
                            let index = 0;
                            const push = () => {
                                if (index < chunks.length) {
                                    try { controller.enqueue(encoder.encode(chunks[index])); } catch (_) { return; }
                                    index += 1;
                                    setTimeout(push, 5);
                                } else {
                                    // The consumer may drop the reader before this
                                    // timer runs; closing a cancelled controller
                                    // throws and kills the Deno run.
                                    try { controller.close(); } catch (_) {}
                                }
                            };
                            setTimeout(push, 5);
                        },
                    }),
                    { status: 200, headers: { 'content-type': 'text/event-stream' } },
                ));
            };
        })()"#,
    )
    .expect("install the SSE provider fetch");
}

/// Put back the `fetch` that [`install_sse_fetch`] replaced.
fn restore_fetch() {
    js_sys::eval(
        r#"(function () {
            globalThis.fetch = globalThis.__sse_provider_previous_fetch;
            delete globalThis.__sse_provider_previous_fetch;
        })()"#,
    )
    .expect("restore the previous fetch");
}

/// Build a session over the `OpenAI`-compatible provider and the wasm fetch
/// client. The base URL is a name the mock `fetch` ignores.
async fn build_session() -> AgentSession {
    let ctx = Ctx::try_host().expect("a host context");
    let config = OpenAIConfig::new().with_base_url("http://sse.provider.mock");
    let provider = OpenAIProvider::with_http_client(HttpClientBuilder::new().build(), ctx.clone())
        .create(Some(config))
        .expect("the provider builds");
    AgentSession::builder(provider, ctx)
        .with_model(ModelId::from("gpt-4"))
        .with_system_prompt("You are a helpful assistant.")
        .build()
        .await
        .expect("the session builds")
}

/// The host coroutine awaits the provider's turn stream directly.
#[wasm_bindgen_test]
async fn sse_coverage_host_consumer_reads_the_provider_sse_stream() {
    let pool = valtron::initialize_pool(42, None);
    std::mem::forget(pool);
    install_sse_fetch();
    let session = build_session().await;

    let turn = session.run_turn_stream("hi").expect("the turn starts");
    let mut text_stream = turn.into_text_stream();
    let mut text = String::new();
    let mut done = false;
    while let Some(event) = text_stream.next().await {
        match event {
            TurnTextEvent::Text(chunk) => text.push_str(&chunk),
            TurnTextEvent::Done(_) => {
                done = true;
                break;
            }
            TurnTextEvent::Failed(error) => panic!("the turn failed: {error}"),
            _ => {}
        }
    }

    restore_fetch();
    assert_eq!(text, "Hello world", "the host consumer reads every delta");
    assert!(done, "the turn stream ends with Done");
}

/// A task that drives the provider `Model::stream` directly.
///
/// This is the shape the Worker turn uses: a valtron task calls `next()` on the
/// SSE stream and parks with `park_on` while the host promise is in flight. It
/// isolates the SSE wake from the agent loop.
struct ModelDrive {
    stream: ModelStreamBox,
}

impl TaskIterator for ModelDrive {
    type Ready = Messages;
    type Pending = ModelState;

    fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
        let status = match self.stream.next()? {
            Stream::Next(value) => TaskStatus::Ready(value),
            Stream::Pending(progress) => TaskStatus::Pending(progress),
            Stream::Delayed(duration) => TaskStatus::Delayed(duration),
            Stream::Init => TaskStatus::Init,
            Stream::Ignore => TaskStatus::Ignore,
            Stream::Wait => park_on(&mut *self.stream),
            Stream::Spread(items) => TaskStatus::Spread(
                items
                    .into_iter()
                    .map(|item| match item {
                        StreamSpread::Done(value) => TaskSpread::Ready(value),
                        StreamSpread::Pending(progress) => TaskSpread::Pending(progress),
                    })
                    .collect(),
            ),
        };
        Some(status)
    }
}

/// Build a model over the wasm fetch client and the mock `fetch`.
fn build_model() -> OpenAIModel {
    let ctx = Ctx::try_host().expect("a host context");
    let config = OpenAIConfig::new().with_base_url("http://sse.provider.mock");
    OpenAIProvider::with_http_client(HttpClientBuilder::new().build(), ctx)
        .create(Some(config))
        .expect("the provider builds")
        .get_model(ModelId::Name("gpt-4".into(), None))
        .expect("the model resolves")
}

fn interaction(prompt: &str) -> ModelInteraction {
    ModelInteraction {
        system_prompt: None,
        soul: None,
        tools_shed: ToolDeclarations::default(),
        messages: vec![Messages::User {
            id: foundation_compact::ids::new_scru128(),
            role: MessageRole::User,
            content: UserModelContent::Text(TextContent {
                content: prompt.to_string(),
                signature: None,
            }),
            signature: None,
        }],
        chat_template: None,
        tool_choice: None,
    }
}

/// A valtron task consumes the provider SSE stream and gets every delta.
#[wasm_bindgen_test]
async fn sse_coverage_valtron_task_reads_the_model_sse_stream() {
    let _pool = valtron::initialize_pool(7, None);
    install_sse_fetch();
    let model = build_model();
    let stream = model
        .stream(interaction("hi"), None)
        .expect("the model stream starts");

    let mut driven = valtron::execute(ModelDrive { stream }, None).expect("the valtron task runs");
    let mut text = String::new();
    let mut output = None;
    for _ in 0..4000 {
        match driven.next() {
            Some(Stream::Next(Messages::Assistant {
                content: ModelOutput::Text(chunk),
                ..
            })) => {
                text = chunk.content;
            }
            Some(Stream::Next(_other)) => {}
            Some(Stream::Pending(ModelState::Error(message))) => {
                panic!("the stream failed: {message}")
            }
            None => {
                output = Some(text.clone());
                break;
            }
            _ => yield_host().await,
        }
    }

    restore_fetch();
    let text = output.expect("the valtron task must complete, not stay parked");
    assert_eq!(
        text, "Hello world",
        "the valtron consumer reads every delta"
    );
}

/// The same provider stream, collected by a task on the valtron executor.
///
/// The collector future is wrapped with `from_future` and run by `execute`, so
/// the SSE consumer is a valtron task. The test yields to the host loop while
/// the task waits; the fetch promise must wake that task.
#[valtron_bindgen]
async fn sse_coverage_valtron_task_consumer_reads_the_provider_sse_stream() {
    install_sse_fetch();
    let session = build_session().await;

    let turn = session.run_turn_stream("hi").expect("the turn starts");
    let collector = async move {
        let mut text_stream = turn.into_text_stream();
        let mut text = String::new();
        let mut done = false;
        while let Some(event) = text_stream.next().await {
            match event {
                TurnTextEvent::Text(chunk) => text.push_str(&chunk),
                TurnTextEvent::Done(_) => {
                    done = true;
                    break;
                }
                TurnTextEvent::Failed(error) => panic!("the turn failed: {error}"),
                _ => {}
            }
        }
        (text, done)
    };

    let mut driven =
        valtron::execute(valtron::from_future(collector), None).expect("the valtron task runs");
    let mut output = None;
    for _ in 0..4000 {
        match driven.next() {
            Some(Stream::Next(value)) => {
                output = Some(value);
                break;
            }
            None => break,
            _ => yield_host().await,
        }
    }

    restore_fetch();
    let (text, done) = output.expect("the valtron task must complete, not stay parked");
    assert_eq!(
        text, "Hello world",
        "the valtron consumer reads every delta"
    );
    assert!(done, "the turn stream ends with Done");
}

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
//! WHAT: both tests drive the same `OpenAIProvider` model through
//! `AgentSession::run_turn_stream`, against a mock `fetch` whose body is a host
//! `ReadableStream` fed by `setTimeout`. One awaits the text stream on the host
//! coroutine. The other runs the collector as a valtron task (`from_future` +
//! `execute`) and drives it from the executor, so the wake must reach that
//! task.
//!
//! HOW: `globalThis.fetch` is replaced for the test and put back afterwards.

use foundation_ai::agentic::{AgentSession, TurnTextEvent};
use foundation_ai::backends::openai_provider::{OpenAIConfig, OpenAIProvider};
use foundation_ai::types::{ModelId, ModelProvider};
use foundation_context::Ctx;
use foundation_core::valtron::{self, Stream};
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
                                    controller.enqueue(encoder.encode(chunks[index]));
                                    index += 1;
                                    setTimeout(push, 5);
                                } else {
                                    controller.close();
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

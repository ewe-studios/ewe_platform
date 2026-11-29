//! Provider-level server-sent event (SSE) wake test on wasm.
//!
//! WHY: the sync wasm SSE path must let a host consumer read the provider
//! stream. The `cf-cloud-provider` example consumes the same stream on the host
//! coroutine.
//!
//! WHAT: the test drives an `OpenAIProvider` model stream against a mock
//! `fetch` whose body is a host `ReadableStream` fed by `setTimeout`.
//!
//! NOTE: the valtron-task consumer of the same stream, and a direct
//! `WasmSseIterator` wake test, currently fail because the promise waker fires
//! an empty registry. See issue #1358 for the root cause and the reproducers.
//! They are held out of the wasm CI run until that fix lands.
//!
//! HOW: `globalThis.fetch` is replaced for the test and put back afterwards.

use foundation_ai::backends::openai_provider::{OpenAIConfig, OpenAIModel, OpenAIProvider};
use foundation_ai::types::{
    MessageRole, Messages, Model, ModelId, ModelInteraction, ModelOutput, ModelProvider, ModelState,
    TextContent, ToolDeclarations, UserModelContent,
};
use foundation_context::Ctx;
use foundation_core::valtron::{self, Stream};
use foundation_netio::HttpClientBuilder;
use foundation_testbed::bindgen::wasm_bindgen::{JsCast, JsValue};
use foundation_testbed::bindgen::{js_sys, wasm_bindgen_futures};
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

/// Install a `fetch` that answers the provider request with three SSE frames on
/// host timers, then closes. The promise settles on a timer, as a real fetch
/// does. The previous `fetch` is saved for restore.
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
            globalThis.fetch = (input) => new Promise((resolve) => {
                setTimeout(() => {
                    const url = typeof input === 'string' ? input : (input && input.url) || '';
                    // The provider resolves the catalog (`/models`) and starts
                    // a model-metadata lookup (`/models/{name}`) in the
                    // background. Answer both with JSON so neither reaches a
                    // real network.
                    if (url.includes('/models')) {
                        resolve(new Response(
                            '{"id":"gpt-4","object":"model","created":0,"owned_by":"openai"}',
                            { status: 200, headers: { 'content-type': 'application/json' } },
                        ));
                        return;
                    }
                    resolve(new Response(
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
                }, 5);
            });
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

/// Build an `OpenAI`-compatible model over the wasm fetch client. The base URL
/// is a name the mock `fetch` ignores.
fn build_model() -> OpenAIModel {
    let ctx = Ctx::try_host().expect("a host context");
    let config = OpenAIConfig::new().with_base_url("http://sse.provider.mock");
    OpenAIProvider::with_http_client(HttpClientBuilder::new().build(), ctx)
        .create(Some(config))
        .expect("the provider builds")
        .get_model(ModelId::Name("gpt-4".into(), None))
        .expect("the model resolves")
}

/// The host coroutine polls the provider stream to its end.
#[wasm_bindgen_test]
async fn sse_coverage_host_consumer_reads_the_provider_sse_stream() {
    // The model-info lookup spawns on the valtron pool.
    let _pool = valtron::initialize_pool(42, None);
    install_sse_fetch();
    let model = build_model();
    let mut stream = model
        .stream(interaction("hi"), None)
        .expect("the model stream starts");

    let mut text = String::new();
    let mut saw_text = false;
    loop {
        match stream.next() {
            Some(Stream::Next(Messages::Assistant {
                content: ModelOutput::Text(chunk),
                ..
            })) => {
                text = chunk.content;
                saw_text = true;
            }
            Some(Stream::Pending(ModelState::Error(message))) => {
                panic!("the stream failed: {message}")
            }
            Some(Stream::Wait) => yield_host().await,
            Some(_) => {}
            None => break,
        }
    }

    restore_fetch();
    assert!(saw_text, "the host consumer reads at least one delta");
    assert_eq!(text, "Hello world", "the host consumer reads every delta");
}

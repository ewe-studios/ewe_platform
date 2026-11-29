// Tests build the effect sources on purpose (spec 84, section 6, item 2).
#![allow(clippy::disallowed_methods)]

//! End-to-end server-sent event (SSE) coverage for the `OpenAI`-compatible
//! provider and its model catalog, against a local fake HTTP server.
//!
//! WHY: the provider is the only place that turns SSE frames into an agent
//! turn. A regression in the stream, the status handling or the end of a
//! truncated stream either loses the answer or hangs the turn. The catalog is
//! resolved before the turn, so it is part of the same path.
//!
//! WHAT: one turn that reads the `/models` catalog and streams text from
//! `/chat/completions`; a `429` that ends the turn with one `TurnFailed`; and a
//! server that stops mid-stream, which must end the turn without a hang.
//!
//! HOW: `TestHttpServer` answers both paths. The provider uses the real native
//! HTTP client, so the SSE reader, the status check and the body framing are
//! all exercised. The text comes from `TurnStream::into_text_stream`, which
//! reduces the provider's snapshots to their new suffix.

use std::net::SocketAddr;

use foundation_ai::agentic::{AgentSession, TurnTextEvent};
use foundation_ai::backends::openai_provider::{OpenAIConfig, OpenAIProvider};
use foundation_ai::types::{ModelId, ModelProvider};
use foundation_context::Ctx;
use foundation_core::valtron::valtron_test;
use foundation_netio::DynNetClient;
use foundation_netio::HttpClientBuilder;
use foundation_testing::http::{HttpResponse, TestHttpServer};
use futures_lite::StreamExt;

/// A catalog with one model the turn uses.
const CATALOG: &[u8] = br#"{
    "object": "list",
    "data": [
        {"id": "gpt-4", "object": "model", "created": 1, "owned_by": "openai"}
    ]
}"#;

fn test_clock() -> Ctx {
    let ctx = Ctx::fixed(std::sync::Arc::new(
        foundation_context::MonotonicClock::new(),
    ));
    foundation_core::env::install(&ctx, |ctx| foundation_core::env::simulated(ctx, 0))
        .expect("a seeded effect environment");
    ctx
}

fn server_addr(server: &TestHttpServer) -> SocketAddr {
    server
        .base_url()
        .strip_prefix("http://")
        .expect("http base_url")
        .parse()
        .expect("valid addr")
}

fn json_ok(body: &[u8]) -> HttpResponse {
    HttpResponse {
        status: 200,
        status_text: "OK".to_string(),
        headers: vec![
            ("Content-Type".to_string(), "application/json".to_string()),
            ("Content-Length".to_string(), body.len().to_string()),
            ("Connection".to_string(), "close".to_string()),
        ],
        body: body.to_vec(),
    }
}

fn sse_response(body: &[u8]) -> HttpResponse {
    HttpResponse {
        status: 200,
        status_text: "OK".to_string(),
        headers: vec![
            ("Content-Type".to_string(), "text/event-stream".to_string()),
            ("Cache-Control".to_string(), "no-cache".to_string()),
            ("Content-Length".to_string(), body.len().to_string()),
            // Close after the body, so a stream that never sends `[DONE]` ends
            // instead of waiting for a read timeout.
            ("Connection".to_string(), "close".to_string()),
        ],
        body: body.to_vec(),
    }
}

/// A server that answers the catalog path with JSON and the chat path with the
/// given response.
fn provider_server(chat: HttpResponse) -> TestHttpServer {
    TestHttpServer::with_response(move |req| {
        if req.path.url.contains("/chat/completions") {
            chat.clone()
        } else {
            json_ok(CATALOG)
        }
    })
}

fn provider_for(server: &TestHttpServer) -> OpenAIProvider {
    let client: DynNetClient = HttpClientBuilder::new()
        .resolve_to(server_addr(server))
        .build();
    let config = OpenAIConfig::new()
        .with_base_url(server.base_url())
        .with_max_retries(0);
    OpenAIProvider::with_http_client_and_config(client, config.clone(), test_clock())
        .create(Some(config))
        .expect("the provider builds")
}

/// A session over the provider, using the model resolved from the catalog.
async fn session_for(provider: OpenAIProvider, model: ModelId) -> AgentSession {
    AgentSession::builder(provider, test_clock())
        .with_model(model)
        .with_system_prompt("You are a helpful assistant.")
        .build()
        .await
        .expect("the session builds")
}

/// One turn resolves the catalog, streams text and ends with `Done`.
#[valtron_test(timeout = 20_000)]
async fn a_catalog_turn_streams_text_and_ends_with_done() {
    let chat = sse_response(
        b"data: {\"id\":\"c1\",\"object\":\"chat.completion.chunk\",\"created\":0,\"model\":\"gpt-4\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"Hello\"},\"finish_reason\":null}]}\n\n\
data: {\"id\":\"c1\",\"object\":\"chat.completion.chunk\",\"created\":0,\"model\":\"gpt-4\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\" world\"},\"finish_reason\":null}]}\n\n\
data: {\"id\":\"c1\",\"object\":\"chat.completion.chunk\",\"created\":0,\"model\":\"gpt-4\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":3,\"completion_tokens\":2,\"total_tokens\":5}}\n\n\
data: [DONE]\n\n",
    );
    let server = provider_server(chat);
    let provider = provider_for(&server);

    // The catalog is resolved before the turn, as the app does.
    let specs = provider
        .get_all(ModelId::Name("gpt-4".into(), None))
        .expect("the catalog answers");
    assert_eq!(specs.len(), 1, "one model matches: {specs:?}");
    assert_eq!(specs[0].name, "gpt-4");

    let session = session_for(provider, specs[0].id.clone()).await;
    let mut text_stream = session
        .run_turn_stream("Hi")
        .expect("the turn starts")
        .into_text_stream();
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

    assert_eq!(text, "Hello world", "the streamed text");
    assert!(done, "Done is the final event");
}

/// A `429` ends the turn with exactly one `TurnFailed` and no `Done`.
#[valtron_test(timeout = 20_000)]
async fn a_429_answers_one_turn_failed() {
    let server = provider_server(HttpResponse {
        status: 429,
        status_text: "Too Many Requests".to_string(),
        headers: vec![
            ("Content-Type".to_string(), "text/event-stream".to_string()),
            ("Content-Length".to_string(), "12".to_string()),
        ],
        body: b"rate limited".to_vec(),
    });
    let provider = provider_for(&server);
    let session = session_for(provider, ModelId::Name("gpt-4".into(), None)).await;

    let mut text_stream = session
        .run_turn_stream("Hi")
        .expect("the turn starts")
        .into_text_stream();
    let mut text = String::new();
    let mut failures = 0usize;
    let mut done = false;
    while let Some(event) = text_stream.next().await {
        match event {
            TurnTextEvent::Text(chunk) => text.push_str(&chunk),
            TurnTextEvent::Failed(error) => {
                failures += 1;
                assert!(
                    error.to_string().contains("429"),
                    "the failure names the status: {error}"
                );
            }
            TurnTextEvent::Done(_) => {
                done = true;
            }
            _ => {}
        }
    }

    assert_eq!(failures, 1, "exactly one TurnFailed");
    assert!(!done, "no Done follows a failure");
    assert!(text.is_empty(), "no text before the failure: {text:?}");
}

/// A server that stops mid-stream ends the turn without a hang.
#[valtron_test(timeout = 20_000)]
async fn a_mid_stream_stop_ends_the_turn_without_a_hang() {
    // One delta, then the body ends: no `[DONE]` frame ever arrives.
    let server = provider_server(sse_response(
        b"data: {\"id\":\"c1\",\"object\":\"chat.completion.chunk\",\"created\":0,\"model\":\"gpt-4\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"Hello\"},\"finish_reason\":null}]}\n\n",
    ));
    let provider = provider_for(&server);
    let session = session_for(provider, ModelId::Name("gpt-4".into(), None)).await;

    let turn = session.run_turn("Hi").await.expect("the turn ends");

    assert_eq!(turn.text(), "Hello", "the partial text still stands");
}

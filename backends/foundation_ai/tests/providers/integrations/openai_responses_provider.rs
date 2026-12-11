// Tests build the effect sources on purpose (spec 84, section 6, item 2).
#![allow(clippy::disallowed_methods)]

//! Integration tests for `ResponsesProvider` against a running llama-server.
//!
//! These tests are #[ignore]-gated and require:
//!   1. llama-server built and running: `mise run llama:server:start`
//!   2. Environment: `LLAMA_SERVER_TEST=1`

use foundation_core::valtron::valtron_test;
use std::sync::Arc;
use std::time::Duration;

use foundation_ai::backends::openai_responses_provider::{ResponsesConfig, ResponsesProvider};
use foundation_ai::toolbox::llama_server_harness::start_llama_server;
use foundation_ai::types::{
    Messages, Model, ModelId, ModelInteraction, ModelOutput, ModelProvider, StopReason,
    TextContent, ToolDeclarations, UserModelContent,
};
use foundation_auth::{AuthCredential, ConfidentialText};
use foundation_core::valtron::Stream;
use foundation_netio::shared::client::http_client::HttpClient;
use foundation_netio::{DynNetClient, HttpClientBuilder};

fn setup_responses_provider(
    guard: &foundation_ai::toolbox::llama_server_harness::LlamaServerGuard,
) -> impl Model {
    // From the running server, not env — an empty LLAMA_SERVER_API_KEY was
    // rejected 401 by the harness's --api-key.
    let base_url = guard.base_url();
    let api_key = guard.api_key.clone();

    let http_client: DynNetClient = HttpClientBuilder::new()
        .expect_continue_timeout(Duration::from_secs(30))
        .build();

    let config = ResponsesConfig::new()
        .with_base_url(base_url)
        .with_auth(AuthCredential::SecretOnly(ConfidentialText::new(api_key)));

    let provider = ResponsesProvider::with_http_client(http_client, test_clock())
        .create(Some(config))
        .unwrap();

    provider
        .get_model(ModelId::Name("qwen2.5-0.5b-instruct".into(), None))
        .unwrap()
}

/// The explicit real clock backend for tests.
fn test_clock() -> foundation_context::Ctx {
    let ctx = foundation_context::Ctx::fixed(std::sync::Arc::new(
        foundation_context::MonotonicClock::new(),
    ));
    foundation_core::env::install(&ctx, |ctx| foundation_core::env::simulated(ctx, 0))
        .expect("a seeded effect environment");
    ctx
}

/// Test: generate a response via the Responses API.

#[valtron_test]
fn test_llama_server_responses_generate() {
    let llama_server_guard = start_llama_server(&test_clock());
    let model = setup_responses_provider(&llama_server_guard);

    let interaction = ModelInteraction {
        system_prompt: Some("You are a helpful assistant.".into()),
        soul: None,
        messages: vec![Messages::User {
            id: foundation_compact::ids::new_scru128(),
            role: foundation_ai::types::MessageRole::User,
            content: UserModelContent::Text(TextContent {
                content: "Say hello in one word.".into(),
                signature: None,
            }),
            signature: None,
        }],
        tools_shed: ToolDeclarations::default(),
        chat_template: None,
        tool_choice: None,
    };

    let result = model.generate(interaction, None).unwrap();
    assert!(!result.is_empty());

    if let Messages::Assistant {
        content,
        stop_reason,
        ..
    } = &result[0]
    {
        if let ModelOutput::Text(tc) = content {
            assert!(!tc.content.is_empty());
        } else {
            panic!("Expected Text output");
        }
        assert!(
            matches!(stop_reason, StopReason::Stop | StopReason::Length),
            "Expected Stop or Length, got {stop_reason:?}"
        );
    }
}

/// Test: streaming via the Responses API.
#[valtron_test]
fn test_llama_server_responses_stream() {
    let llama_server_guard = start_llama_server(&test_clock());
    let model = setup_responses_provider(&llama_server_guard);

    let interaction = ModelInteraction {
        system_prompt: None,
        soul: None,
        messages: vec![Messages::User {
            id: foundation_compact::ids::new_scru128(),
            role: foundation_ai::types::MessageRole::User,
            content: UserModelContent::Text(TextContent {
                content: "Count from 1 to 3.".into(),
                signature: None,
            }),
            signature: None,
        }],
        tools_shed: ToolDeclarations::default(),
        chat_template: None,
        tool_choice: None,
    };

    let mut stream = model.stream(interaction, None).unwrap();
    let mut last_text = String::new();
    let mut tool_call_name = None;
    let mut tool_call_id = None;
    for item in &mut stream {
        if let Stream::Next(msg) = item {
            if let Messages::Assistant { content, .. } = &msg {
                match content {
                    ModelOutput::Text(tc) => {
                        last_text.clone_from(&tc.content);
                    }
                    ModelOutput::ToolCall { name, id, .. } => {
                        tool_call_name = Some(name.clone());
                        tool_call_id = Some(id.clone());
                    }
                    _ => {}
                }
            }
        }
    }

    if let Some(name) = &tool_call_name {
        assert!(!name.is_empty(), "Tool call name should not be empty");
        assert!(
            tool_call_id.as_ref().is_some_and(|id| !id.is_empty()),
            "Tool call id should not be empty"
        );
    } else {
        assert!(
            !last_text.is_empty(),
            "Should have received non-empty streamed text or a tool call"
        );
    }
}

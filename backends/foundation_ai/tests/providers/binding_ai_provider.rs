// Tests build the effect sources on purpose (spec 84, section 6, item 2).
#![allow(clippy::disallowed_methods)]

//! Tests for the Cloudflare Worker `AI` binding provider (issue #1359).
//!
//! The binding lives behind [`AiBinding`], so these tests use a fake and never
//! name a `worker` type. They prove that:
//!
//! - `generate_async` sends the OpenAI-compatible request to the binding.
//! - `stream` yields one text chunk from one binding call.
//! - a binding error becomes `ModelState::Error`.

use std::sync::{Arc, Mutex};

use foundation_ai::backends::workers_ai::{
    AiBinding, AiBindingInput, BindingAiConfig, BindingAiProvider,
};
use foundation_ai::types::{
    MessageRole, Messages, Model, ModelId, ModelInteraction, ModelOutput, ModelProvider,
    ModelState, StopReason, TextContent, ToolDeclarations, UserModelContent,
};
use foundation_core::valtron::{valtron_test, Stream};

/// A binding that records its calls and answers from a script.
struct FakeBinding {
    calls: Mutex<Vec<(String, AiBindingInput)>>,
    reply: Mutex<Result<String, String>>,
}

impl FakeBinding {
    fn answer(text: &str) -> Self {
        Self {
            calls: Mutex::new(Vec::new()),
            reply: Mutex::new(Ok(text.to_string())),
        }
    }

    fn fail(message: &str) -> Self {
        Self {
            calls: Mutex::new(Vec::new()),
            reply: Mutex::new(Err(message.to_string())),
        }
    }

    fn calls(&self) -> Vec<(String, AiBindingInput)> {
        self.calls.lock().expect("binding calls").clone()
    }
}

#[async_trait::async_trait]
impl AiBinding for FakeBinding {
    async fn run(&self, model: &str, input: AiBindingInput) -> Result<String, String> {
        self.calls
            .lock()
            .expect("binding calls")
            .push((model.to_string(), input));
        self.reply.lock().expect("binding reply").clone()
    }
}

fn make_interaction(prompt: &str) -> ModelInteraction {
    ModelInteraction {
        system_prompt: None,
        soul: None,
        messages: vec![Messages::User {
            id: foundation_compact::ids::new_scru128(),
            role: MessageRole::User,
            content: UserModelContent::Text(TextContent {
                content: prompt.to_string(),
                signature: None,
            }),
            signature: None,
        }],
        tools_shed: ToolDeclarations::default(),
        chat_template: None,
        tool_choice: None,
    }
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

fn model(binding: Arc<FakeBinding>) -> impl Model {
    BindingAiProvider::new(binding, test_clock())
        .create(Some(BindingAiConfig))
        .expect("the binding provider builds")
        .get_model(ModelId::Name("@cf/meta/llama-3.1-8b-instruct".into(), None))
        .expect("the model builds")
}

#[valtron_test]
async fn generate_async_sends_the_openai_request_to_the_binding() {
    let binding = Arc::new(FakeBinding::answer("Hello from the binding"));
    let model = model(Arc::clone(&binding));

    let result = model
        .generate_async(make_interaction("Hi"), None)
        .await
        .expect("the binding answers");
    assert_eq!(result.len(), 1);
    let Messages::Assistant {
        content,
        stop_reason,
        ..
    } = &result[0]
    else {
        panic!("the answer is not an assistant message");
    };
    let ModelOutput::Text(text) = content else {
        panic!("the answer is not text");
    };
    assert_eq!(text.content, "Hello from the binding");
    assert_eq!(*stop_reason, StopReason::Stop);

    let calls = binding.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "@cf/meta/llama-3.1-8b-instruct");
    let request = &calls[0].1;
    assert_eq!(request.stream, Some(false));
    assert!(
        request
            .messages
            .iter()
            .any(|message| message.content == "Hi"),
        "the user prompt reaches the binding: {request:?}"
    );
}

#[valtron_test]
async fn stream_yields_one_text_chunk_from_the_binding() {
    let binding = Arc::new(FakeBinding::answer("Hello from the binding"));
    let model = model(Arc::clone(&binding));

    let mut stream = model
        .stream(make_interaction("Hi"), None)
        .expect("the stream builds");
    let mut texts = Vec::new();
    for _ in 0..64 {
        match stream.next() {
            Some(Stream::Next(Messages::Assistant {
                content: ModelOutput::Text(text),
                ..
            })) => texts.push(text.content),
            Some(Stream::Pending(ModelState::Error(error))) => {
                panic!("the binding failed: {error}")
            }
            Some(Stream::Next(other)) => panic!("unexpected stream value: {other:?}"),
            // The driven task may need some turns before its first item.
            Some(_) => {}
            None => break,
        }
    }
    assert_eq!(texts, vec!["Hello from the binding".to_string()]);
    assert_eq!(binding.calls().len(), 1);
}

#[valtron_test]
async fn stream_reports_a_binding_error() {
    let binding = Arc::new(FakeBinding::fail("the binding refused the run"));
    let model = model(Arc::clone(&binding));

    let mut stream = model
        .stream(make_interaction("Hi"), None)
        .expect("the stream builds");
    let mut error = None;
    for _ in 0..64 {
        match stream.next() {
            Some(Stream::Pending(ModelState::Error(message))) => {
                error = Some(message);
                break;
            }
            Some(Stream::Next(message)) => panic!("unexpected answer: {message:?}"),
            Some(_) => {}
            None => break,
        }
    }
    assert_eq!(error.as_deref(), Some("the binding refused the run"));
}

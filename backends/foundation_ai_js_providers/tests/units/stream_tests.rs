//! Unit tests for `JsExecutionStream`, `JsModelStream`, and `ModelStreamBox` (`stream.rs`).

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use foundation_ai::types::{
    Messages, ModelId, ModelOutput, ModelProviders, ModelState, ModelStreamBox, StopReason,
};
use foundation_ai_js_providers::{
    ErrorCategory, ExecutionChannel, ExecutionLimits, ExecutionState, JsExecutionStream,
    RedactionConfig, RuntimeResourceCounters, SecretRedactor, StreamEventPayload, StructuredError,
};
use foundation_core::valtron::{
    valtron_test, Stream, StreamIteratorExt, WakeResult, WakeableStream,
};
use futures_lite::StreamExt as _;

use super::support::{ctx_with_clock, ManualClock};

fn make_channel(clock: Arc<ManualClock>) -> (String, Arc<ExecutionChannel>) {
    let token = "tok-stream-001".to_string();
    let redactor = Arc::new(SecretRedactor::new(
        RedactionConfig::default(),
        None,
        &BTreeMap::new(),
    ));
    let channel = ExecutionChannel::new(
        token.clone(),
        ExecutionLimits::default(),
        redactor,
        clock,
        Arc::new(RuntimeResourceCounters::new()),
    );
    (token, channel)
}

#[valtron_test]
async fn js_execution_stream_delivers_ordered_events_and_idempotent_cancel() {
    let clock = Arc::new(ManualClock::new());
    let (token, channel) = make_channel(Arc::clone(&clock));
    let mut stream = JsExecutionStream::new(Arc::clone(&channel), ctx_with_clock(clock));

    assert_eq!(stream.execution_token(), token);
    assert_eq!(stream.state(), ExecutionState::Pending);

    channel
        .emit_event(
            &token,
            StreamEventPayload::TextChunk {
                text: "hello ".to_string(),
            },
            BTreeMap::new(),
        )
        .await
        .expect("emit chunk 0");
    channel
        .emit_event(
            &token,
            StreamEventPayload::Completion {
                stop_reason: "stop".to_string(),
            },
            BTreeMap::new(),
        )
        .await
        .expect("emit completion");

    let ev0 = stream.next_event().await.expect("ev0").expect("ok ev0");
    assert_eq!(ev0.sequence, 0);
    assert_eq!(
        ev0.payload,
        StreamEventPayload::TextChunk {
            text: "hello ".to_string()
        }
    );

    let ev1 = stream.next_event().await.expect("ev1").expect("ok ev1");
    assert_eq!(ev1.sequence, 1);
    assert!(matches!(ev1.payload, StreamEventPayload::Completion { .. }));

    assert!(stream.next_event().await.is_none());
    assert_eq!(stream.state(), ExecutionState::Completed);

    // Cancelling after completion is idempotent and preserves Completed state.
    stream.cancel();
    assert_eq!(stream.state(), ExecutionState::Completed);
    assert!(stream.next_event().await.is_none());
}

#[valtron_test]
async fn js_model_stream_maps_all_event_types_over_model_stream_box() {
    let clock = Arc::new(ManualClock::new());
    let (token, channel) = make_channel(Arc::clone(&clock));
    let exec_stream = JsExecutionStream::new(Arc::clone(&channel), ctx_with_clock(clock));

    // Convert to JsModelStream without triggering drop cancellation.
    let model_stream =
        exec_stream.into_model_stream(ModelId::from("gpt-4.1-mini"), ModelProviders::OPENAI);
    assert_eq!(channel.state(), ExecutionState::Pending);

    // Emit UsageUpdate, TextChunk, valid ToolCall, malformed ToolCall, and Completion.
    channel
        .emit_event(
            &token,
            StreamEventPayload::UsageUpdate {
                input_tokens: 12,
                output_tokens: 8,
                total_tokens: 20,
            },
            BTreeMap::new(),
        )
        .await
        .expect("usage");
    channel
        .emit_event(
            &token,
            StreamEventPayload::TextChunk {
                text: "Hello world".to_string(),
            },
            BTreeMap::new(),
        )
        .await
        .expect("text");
    channel
        .emit_event(
            &token,
            StreamEventPayload::ToolCall {
                id: "call_1".to_string(),
                name: "get_weather".to_string(),
                arguments: r#"{"city":"London"}"#.to_string(),
            },
            BTreeMap::new(),
        )
        .await
        .expect("tool call");
    channel
        .emit_event(
            &token,
            StreamEventPayload::ToolCall {
                id: "call_2".to_string(),
                name: "broken_args".to_string(),
                arguments: "not-json".to_string(),
            },
            BTreeMap::new(),
        )
        .await
        .expect("tool call 2");
    channel
        .emit_event(
            &token,
            StreamEventPayload::Completion {
                stop_reason: "stop".to_string(),
            },
            BTreeMap::new(),
        )
        .await
        .expect("completion");

    let mut future_stream = model_stream.into_future_stream().with_progress();
    let mut items = Vec::new();
    while let Some(item) = future_stream.next().await {
        items.push(item);
    }

    // Also verify conversion to ModelStreamBox works seamlessly.
    let clock_box = Arc::new(ManualClock::new());
    let (tok_box, ch_box) = make_channel(Arc::clone(&clock_box));
    ch_box
        .emit_event(
            &tok_box,
            StreamEventPayload::Completion {
                stop_reason: "stop".to_string(),
            },
            BTreeMap::new(),
        )
        .await
        .expect("box completion");
    let mut model_box: ModelStreamBox = JsExecutionStream::new(ch_box, ctx_with_clock(clock_box))
        .into_model_stream_box(ModelId::from("box-model"), ModelProviders::OPENAI);
    assert!(matches!(
        model_box.next(),
        Some(Stream::Pending(ModelState::Finished))
    ));
    assert!(model_box.next().is_none());

    assert_eq!(items.len(), 5);

    // 0: UsageUpdate -> Stream::Pending(ModelState::GeneratingTokens(Some(usage)))
    match &items[0] {
        Stream::Pending(ModelState::GeneratingTokens(Some(usage))) => {
            assert!((usage.input - 12.0).abs() < f64::EPSILON);
            assert!((usage.output - 8.0).abs() < f64::EPSILON);
            assert!((usage.total_tokens - 20.0).abs() < f64::EPSILON);
        }
        other => panic!("expected usage progress, got {other:?}"),
    }

    // 1: TextChunk -> Stream::Next(Messages::Assistant { content: Text, .. }) carrying last_usage
    match &items[1] {
        Stream::Next(Messages::Assistant {
            model,
            provider,
            content: ModelOutput::Text(text_content),
            stop_reason,
            usage,
            ..
        }) => {
            assert_eq!(*model, ModelId::from("gpt-4.1-mini"));
            assert_eq!(*provider, ModelProviders::OPENAI);
            assert_eq!(text_content.content, "Hello world");
            assert_eq!(*stop_reason, StopReason::Stop);
            assert!((usage.total_tokens - 20.0).abs() < f64::EPSILON);
        }
        other => panic!("expected assistant text message, got {other:?}"),
    }

    // 2: ToolCall with JSON object arguments
    match &items[2] {
        Stream::Next(Messages::Assistant {
            content:
                ModelOutput::ToolCall {
                    id,
                    name,
                    arguments,
                    ..
                },
            stop_reason,
            ..
        }) => {
            assert_eq!(id, "call_1");
            assert_eq!(name, "get_weather");
            assert_eq!(*stop_reason, StopReason::ToolUse);
            let args = arguments.as_ref().expect("parsed tool args");
            assert_eq!(args.get("city").and_then(|v| v.as_str()), Some("London"));
        }
        other => panic!("expected tool call message, got {other:?}"),
    }

    // 3: ToolCall with non-JSON arguments -> arguments: None
    match &items[3] {
        Stream::Next(Messages::Assistant {
            content:
                ModelOutput::ToolCall {
                    id,
                    name,
                    arguments,
                    ..
                },
            ..
        }) => {
            assert_eq!(id, "call_2");
            assert_eq!(name, "broken_args");
            assert!(arguments.is_none());
        }
        other => panic!("expected malformed tool call message, got {other:?}"),
    }

    // 4: Completion -> Stream::Pending(ModelState::Finished)
    assert!(matches!(items[4], Stream::Pending(ModelState::Finished)));
}

#[valtron_test]
async fn js_model_stream_maps_errors_wakes_and_cancels_on_drop() {
    // Error mapping
    let clock = Arc::new(ManualClock::new());
    let (_token, channel) = make_channel(Arc::clone(&clock));
    let exec_stream = JsExecutionStream::new(Arc::clone(&channel), ctx_with_clock(clock));
    let mut model_stream =
        exec_stream.into_model_stream(ModelId::from("claude-sonnet"), ModelProviders::ANTHROPIC);

    // While pending, wake_send registers callback and fires on terminal commit.
    let wakes = Arc::new(AtomicUsize::new(0));
    let wakes_clone = Arc::clone(&wakes);
    assert_eq!(
        model_stream.wake_send(Box::new(move || {
            wakes_clone.fetch_add(1, Ordering::SeqCst);
        })),
        WakeResult::Successful
    );
    assert_eq!(wakes.load(Ordering::SeqCst), 0);
    assert!(matches!(model_stream.next(), Some(Stream::Wait)));

    assert!(channel.commit_failure(StructuredError::rate_limit("throttled", Some(1_000))));
    assert_eq!(wakes.load(Ordering::SeqCst), 1);

    let err_item = model_stream.next().expect("error state");
    match err_item {
        Stream::Pending(ModelState::Error(msg)) => {
            assert!(msg.contains(ErrorCategory::RateLimit.as_code()));
            assert!(msg.contains("throttled"));
        }
        other => panic!("expected ModelState::Error, got {other:?}"),
    }
    assert!(model_stream.next().is_none());

    // Dropping active JsModelStream cancels the underlying channel.
    let clock2 = Arc::new(ManualClock::new());
    let (_tok2, ch2) = make_channel(Arc::clone(&clock2));
    let ms2 = JsExecutionStream::new(Arc::clone(&ch2), ctx_with_clock(clock2))
        .into_model_stream(ModelId::from("m"), ModelProviders::OPENAI);
    assert_eq!(ch2.state(), ExecutionState::Pending);
    drop(ms2);
    assert_eq!(ch2.state(), ExecutionState::Cancelled);
}

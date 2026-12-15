//! A guarded turn always ends with one terminal wire event (issue #1320).
//!
//! A provider can answer a 200 response with no body, or end the turn with a
//! `Done` and no text. The client must then get one `TurnFailed`, not a stream
//! that closes with nothing.

use std::sync::Arc;

use foundation_ai::agentic::{TokenSnapshot, TurnEvent as ModelTurnEvent, TurnSummary};
use foundation_ai_agentrpc::core::config::TurnLimits;
use foundation_ai_agentrpc::core::turn::{guarded_turn, TurnShutdown};
use foundation_ai_agentrpc::proto::v1::__buffa::oneof::turn_event::Event;
use foundation_context::Ctx;
use futures::stream;
use futures_lite::StreamExt as _;

fn summary() -> TurnSummary {
    TurnSummary {
        message_count: 0,
        usage: TokenSnapshot {
            total: 0,
            input: 0,
            output: 0,
            rolling: 0,
            budget: None,
            remaining: None,
            cost: 0.0,
        },
    }
}

fn wire(events: Vec<ModelTurnEvent>) -> Vec<Event> {
    wire_with_limits(events, &TurnLimits::default())
}

fn wire_with_limits(events: Vec<ModelTurnEvent>, limits: &TurnLimits) -> Vec<Event> {
    let abort: Arc<dyn Fn() + Send + Sync> = Arc::new(|| {});
    let guarded = guarded_turn(
        stream::iter(events),
        (),
        abort,
        TurnShutdown::default(),
        Ctx::host(),
        limits,
    );
    let mut guarded = Box::pin(guarded);
    let mut out = Vec::new();
    futures_lite::future::block_on(async {
        while let Some(item) = guarded.next().await {
            let event = item.expect("the guard answers wire events");
            out.push(event.event.expect("every wire event holds an event"));
        }
    });
    out
}

#[test]
fn a_ready_model_event_cannot_pass_an_expired_turn_limit() {
    let events = wire_with_limits(
        vec![
            ModelTurnEvent::Text("too late".into()),
            ModelTurnEvent::Done(summary()),
        ],
        &TurnLimits::default().with_max_duration(Some(std::time::Duration::ZERO)),
    );
    assert!(
        matches!(events.as_slice(), [Event::Failed(failed)] if failed.message == "turn time limit")
    );
}

#[test]
fn a_provider_that_answers_no_bytes_is_one_turn_failed() {
    let events = wire(Vec::new());
    assert_eq!(events.len(), 1, "one terminal event: {events:?}");
    match &events[0] {
        Event::Failed(failed) => assert!(
            failed.message.contains("no text"),
            "the failure names the missing text: {}",
            failed.message
        ),
        other => panic!("expected TurnFailed, got {other:?}"),
    }
}

#[test]
fn a_stream_that_ends_after_text_without_a_terminal_is_one_failed() {
    let events = wire(vec![ModelTurnEvent::Text("hello".to_string())]);
    assert_eq!(events.len(), 2, "text and one terminal: {events:?}");
    assert!(matches!(&events[0], Event::Text(_)));
    assert!(
        matches!(&events[1], Event::Failed(_)),
        "a turn without a terminal event answers TurnFailed"
    );
}

#[test]
fn a_done_with_no_text_is_one_turn_failed() {
    let events = wire(vec![
        ModelTurnEvent::Thinking("thinking".to_string()),
        ModelTurnEvent::Done(summary()),
    ]);
    assert_eq!(events.len(), 2, "thinking and one terminal: {events:?}");
    assert!(matches!(&events[0], Event::Thinking(_)));
    match &events[1] {
        Event::Failed(failed) => assert!(
            failed.message.contains("no text"),
            "the failure names the missing text: {}",
            failed.message
        ),
        other => panic!("expected TurnFailed, got {other:?}"),
    }
}

#[test]
fn a_done_after_text_stays_one_turn_done() {
    let events = wire(vec![
        ModelTurnEvent::Text("hello".to_string()),
        ModelTurnEvent::Done(summary()),
    ]);
    assert_eq!(events.len(), 2, "text and one terminal: {events:?}");
    assert!(matches!(&events[0], Event::Text(_)));
    assert!(
        matches!(&events[1], Event::Done(_)),
        "a turn with text ends with TurnDone"
    );
}

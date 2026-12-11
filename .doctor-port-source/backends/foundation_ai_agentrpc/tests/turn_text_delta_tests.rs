//! The wire turn stream sends text in the delivery that the instance chose.
//!
//! WHY: an HTTP model provider streams snapshots: each chunk re-sends the
//! assistant text so far. Different chat clients want different shapes. A
//! client that appends needs the new text only (Delta). A client that replaces
//! its text needs the whole text so far (Complete). A client that shows the
//! answer once needs the final message (Final). The wire must send the shape
//! that the create call asked for, and the terminal event must stay terminal.
//!
//! WHAT: [`guarded_turn_with`] over a scripted snapshot stream.
//!
//! HOW: the stream runs with no socket and no model; the events are `ready`.

use std::sync::Arc;

use foundation_ai::agentic::{
    TextDelivery, TokenSnapshot, TurnEvent as ModelTurnEvent, TurnSummary,
};
use foundation_ai_agentrpc::core::config::TurnLimits;
use foundation_ai_agentrpc::core::turn::{guarded_turn_with, TurnShutdown};
use foundation_ai_agentrpc::proto::v1::__buffa::oneof::turn_event::Event;
use foundation_context::{Ctx, MonotonicClock};
use foundation_core::valtron::valtron_test;
use futures::StreamExt;

/// The context of one test: a fixed clock and a host environment.
fn ctx() -> Ctx {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    foundation_core::env::install(&ctx, foundation_core::env::system).expect("the Env builds");
    ctx
}

/// The terminal event of a turn.
fn done() -> ModelTurnEvent {
    ModelTurnEvent::Done(TurnSummary {
        message_count: 4,
        usage: TokenSnapshot {
            total: 0,
            input: 0,
            output: 0,
            rolling: 0,
            budget: None,
            remaining: None,
            cost: 0.0,
        },
    })
}

/// The snapshot stream of the tests: "H", "Hi", "Hi there", then Done.
fn snapshots() -> Vec<ModelTurnEvent> {
    vec![
        ModelTurnEvent::Text("H".to_string()),
        ModelTurnEvent::Text("Hi".to_string()),
        ModelTurnEvent::Text("Hi there".to_string()),
        done(),
    ]
}

/// The wire text events and the terminal flag of one turn.
async fn wire_texts(events: Vec<ModelTurnEvent>, delivery: TextDelivery) -> (Vec<String>, bool) {
    let abort: Arc<dyn Fn() + Send + Sync> = Arc::new(|| {});
    let mut stream = guarded_turn_with(
        futures::stream::iter(events),
        (),
        abort,
        TurnShutdown::default(),
        ctx(),
        &TurnLimits::default(),
        delivery,
    );

    let mut texts = Vec::new();
    let mut terminal = false;
    while let Some(item) = stream.next().await {
        let event = item.expect("an event");
        match event.event {
            Some(Event::Text(text)) => texts.push(text),
            // A retract is a client-visible event that clears the text; the
            // next text event starts a new message.
            Some(Event::Retract(_)) => {}
            Some(Event::Done(_)) => {
                terminal = true;
                break;
            }
            other => panic!("unexpected event: {other:?}"),
        }
    }
    (texts, terminal)
}

/// Delta gives the new suffix of each snapshot, and an appending client gets
/// the whole message.
#[valtron_test(threads = 2)]
async fn delta_snapshots_emit_their_new_suffix() {
    let (texts, terminal) = wire_texts(snapshots(), TextDelivery::Delta).await;
    assert_eq!(texts, vec!["H", "i", " there"]);
    assert!(terminal, "the Done event stays terminal");
    let appended: String = texts.concat();
    assert_eq!(
        appended, "Hi there",
        "an appending client shows the message once"
    );
}

/// Complete gives the whole text so far, and a replacing client gets the whole
/// message.
#[valtron_test(threads = 2)]
async fn complete_snapshots_replace_the_text() {
    let (texts, terminal) = wire_texts(snapshots(), TextDelivery::Complete).await;
    assert_eq!(texts, vec!["H", "Hi", "Hi there"]);
    assert!(terminal, "the Done event stays terminal");
    let replaced = texts.last().cloned().unwrap_or_default();
    assert_eq!(
        replaced, "Hi there",
        "a replacing client shows the message once"
    );
}

/// Final gives one text event with the whole message, before the terminal.
#[valtron_test(threads = 2)]
async fn final_snapshots_send_one_message() {
    let (texts, terminal) = wire_texts(snapshots(), TextDelivery::Final).await;
    assert_eq!(texts, vec!["Hi there"]);
    assert!(terminal, "the Done event stays terminal");
}

/// A delta stream is correct in every delivery.
#[valtron_test(threads = 2)]
async fn delta_chunks_are_correct_in_every_delivery() {
    let chunks = || {
        vec![
            ModelTurnEvent::Text("H".to_string()),
            ModelTurnEvent::Text("i".to_string()),
            ModelTurnEvent::Text(" there".to_string()),
            done(),
        ]
    };
    let (delta, _) = wire_texts(chunks(), TextDelivery::Delta).await;
    assert_eq!(delta, vec!["H", "i", " there"]);
    let (complete, _) = wire_texts(chunks(), TextDelivery::Complete).await;
    assert_eq!(complete, vec!["H", "Hi", "Hi there"]);
    let (final_text, _) = wire_texts(chunks(), TextDelivery::Final).await;
    assert_eq!(final_text, vec!["Hi there"]);
}

/// A retract clears the shown text, so the retry goes whole in every delivery.
#[valtron_test(threads = 2)]
async fn a_retract_resets_the_snapshot_baseline() {
    let events = || {
        vec![
            ModelTurnEvent::Text("H".to_string()),
            ModelTurnEvent::Text("Hi".to_string()),
            ModelTurnEvent::Retract {
                reason: "the model retried".to_string(),
            },
            ModelTurnEvent::Text("Hello".to_string()),
            done(),
        ]
    };
    let (delta, _) = wire_texts(events(), TextDelivery::Delta).await;
    assert_eq!(delta, vec!["H", "i", "Hello"]);
    let (complete, _) = wire_texts(events(), TextDelivery::Complete).await;
    assert_eq!(complete, vec!["H", "Hi", "Hello"]);
    let (final_text, _) = wire_texts(events(), TextDelivery::Final).await;
    assert_eq!(final_text, vec!["Hello"]);
}

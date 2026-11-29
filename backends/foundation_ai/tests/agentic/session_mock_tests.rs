// Tests build the effect sources on purpose (spec 84, section 6, item 2).
#![allow(clippy::disallowed_methods)]

//! `AgentSession` API driven by a `MockModelProvider` — deterministic, no model.
//!
//! WHY: `session_tests.rs` only covers the builder + preflight; `run_turn`,
//! `steer`, `follow_up`, and `end` are exercised only by the real-model
//! `integrations/session_turn.rs`, which needs `integration_tests` and a
//! download. This mirrors the same public API on a mock so it runs offline on
//! every change and covers the flow branches a real model cannot force.
//!
//! Matrix rows: 3.1, 3.2, 6.5, 6.9, 7.1, 7.2, 7.3.

use foundation_ai::agentic::testing::{
    last_user_contains, mock_text, mock_tool_call, MockModelProvider,
};
use foundation_ai::agentic::{
    AgentSession, Answer, ContextConfig, ErrorPolicy, KvMemoryStore, MemoryConfig, TextDelivery,
    TurnEvent, TurnOutcome, TurnTextEvent,
};
use foundation_ai::types::{
    BoxModel, MessageRole, Messages, ModelId, ModelInteraction, ModelOutput, RoutableProvider,
    SessionRecord, TextContent, ToolArguments, ToolDeclarations, UserModelContent,
};
use foundation_core::valtron::{valtron_test, Stream};
use foundation_db::{MemoryDocumentStore, MemoryStorage, SqlDocumentStore, TursoStorage};
use futures_lite::future::block_on;
use futures_lite::StreamExt;

/// A context with the seeded effect environment that the agent loop needs.
fn effect_ctx() -> foundation_context::Ctx {
    let ctx = foundation_context::Ctx::host();
    foundation_core::env::install(&ctx, |ctx| foundation_core::env::simulated(ctx, 0))
        .expect("a seeded effect environment");
    ctx
}

type Session = AgentSession<MemoryDocumentStore, KvMemoryStore<MemoryStorage>>;

/// The same session over SQL-backed stores (Turso / `SQLite`), which the
/// session uses through the async store traits directly.
type SqlSession = AgentSession<SqlDocumentStore<TursoStorage>, KvMemoryStore<TursoStorage>>;

/// A migrated in-memory Turso database, opened asynchronously.
async fn in_memory_turso() -> TursoStorage {
    let storage = TursoStorage::new(":memory:", effect_ctx())
        .await
        .expect("open an in-memory Turso database");
    storage
        .init_schema()
        .await
        .expect("migrate the in-memory Turso database");
    storage
}

fn user_msg(text: &str) -> Messages {
    Messages::User {
        id: foundation_compact::ids::new_scru128(),
        role: MessageRole::User,
        content: UserModelContent::Text(TextContent {
            content: text.into(),
            signature: None,
        }),
        signature: None,
    }
}

/// A session whose router is the given mock, built the way the app builds one.
async fn session_with(mock: MockModelProvider) -> Session {
    AgentSession::builder(mock.into_router(), test_clock())
        .with_system_prompt("You are a helpful assistant.")
        .with_model("mock")
        .with_context_config(ContextConfig::default())
        .with_memory_config(MemoryConfig::default())
        .with_error_policy(ErrorPolicy::new())
        .build()
        .await
        .expect("session builds")
}

fn assistant_texts(records: &[SessionRecord]) -> Vec<String> {
    records
        .iter()
        .filter_map(|r| match r {
            SessionRecord::Conversation {
                message: Messages::Assistant { content, .. },
            } => match content {
                ModelOutput::Text(t) => Some(t.content.clone()),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Matrix 7.1 — run_turn returns the assistant reply

/// The explicit real clock backend for tests.
fn test_clock() -> foundation_context::Ctx {
    let ctx = foundation_context::Ctx::fixed(std::sync::Arc::new(
        foundation_context::MonotonicClock::new(),
    ));
    foundation_core::env::install(&ctx, |ctx| foundation_core::env::simulated(ctx, 0))
        .expect("a seeded effect environment");
    ctx
}

#[valtron_test]
async fn run_turn_returns_the_mock_reply() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("mock says hi")]);

    let session = session_with(mock).await;
    let records = session
        .run_turn(user_msg("hi"))
        .await
        .expect("turn should succeed");

    assert_eq!(assistant_texts(&records), vec!["mock says hi".to_string()]);
}

// ---------------------------------------------------------------------------
// Matrix 7.3 — run_turn on a failing provider reports the failure

#[valtron_test]
async fn run_turn_reports_a_provider_failure() {
    let mut mock = MockModelProvider::new();
    mock.fail_with(|_| true, "mock failure");

    let session = session_with(mock).await;
    let turn = session
        .run_turn(user_msg("hi"))
        .await
        .expect("the turn started");

    assert!(
        turn.failure().is_some(),
        "a failing provider must end the turn with a failure: {turn:?}"
    );
    assert!(turn.text().is_empty(), "nothing was produced before it");
    assert!(
        turn.into_result().is_err(),
        "into_result turns the failure into Err"
    );
}

// ---------------------------------------------------------------------------
// Proposal 15, item 7/8 — partial output first, then the error

/// A model that says something and looks for a tool on its first call, then
/// fails on the next generation (the one that sees the tool result).
fn fails_after_partial_output() -> MockModelProvider {
    let mut mock = MockModelProvider::new();
    mock.fail_with(
        |mi| {
            mi.messages
                .iter()
                .any(|m| matches!(m, Messages::ToolResult { .. }))
        },
        "mock failure after the tool round",
    );
    mock.on_nth_call(
        0,
        vec![
            mock_text("Working on it. "),
            mock_tool_call(
                "shed",
                ToolArguments::from_iter([(
                    "description".to_string(),
                    serde_json::Value::String("anything".into()),
                )]),
            ),
        ],
    );
    mock
}

/// The chunks an HTTP backend streams for one answer: each re-sends the text so
/// far (a snapshot), and the closing chunk repeats the whole answer.
fn snapshot_chunks() -> Vec<Messages> {
    [
        "The",
        "The capital",
        "The capital of",
        "The capital of France",
        "The capital of France is",
        "The capital of France is Paris",
        "The capital of France is Paris.",
        "The capital of France is Paris.",
    ]
    .into_iter()
    .map(mock_text)
    .collect()
}

/// Regression (spec 83 feature 06 T5 smoke test): the loop detector ran on the
/// raw chunks, so consecutive snapshots looked like a repeating answer. A
/// one-line reply took four model calls and ended in `LoopDetected`, and
/// `Turn::text` concatenated every snapshot. One generation, one answer.
#[valtron_test]
async fn snapshot_stream_is_one_answer_not_a_loop() {
    let mut mock = MockModelProvider::new();
    mock.on_any(snapshot_chunks());
    let session = session_with(mock).await;

    let turn = session
        .run_turn("What is the capital of France?")
        .await
        .expect("turn runs");

    assert!(turn.failure().is_none(), "{:?}", turn.failure());
    assert_eq!(turn.text(), "The capital of France is Paris.");
}

/// The same snapshot stream through the text-only `Answer` path.
#[valtron_test]
async fn snapshot_stream_answer_is_the_last_snapshot() {
    let mut mock = MockModelProvider::new();
    mock.on_any(snapshot_chunks());
    let session = session_with(mock).await;

    let answer = session
        .ask("What is the capital of France?")
        .await
        .expect("turn runs");

    assert!(answer.is_complete(), "{answer:?}");
    assert_eq!(answer.text(), "The capital of France is Paris.");
}

/// A provider rate limit (HTTP 429) answers one terminal `Failed` event.
///
/// WHY: the lazy wasm SSE fetch reports a non-2xx status in band as
/// `Pending(ModelState::Error)`. A turn must map it to one `TurnFailed` and end,
/// not hang until its idle timeout (issues #1320 and #1327).
#[valtron_test]
async fn a_provider_429_answers_one_terminal_failed_event() {
    let mut mock = MockModelProvider::new();
    mock.stream_fails_after_partial(|_| true, Vec::new(), "SSE request failed with status 429");
    let session = session_with(mock).await;

    let events: Vec<TurnEvent> = session
        .run_turn_stream("hi")
        .expect("the turn started")
        .events()
        .filter(|e| !matches!(e, TurnEvent::Progress(_)))
        .collect()
        .await;

    let failed = events
        .iter()
        .filter(|e| matches!(e, TurnEvent::Failed(_)))
        .count();
    assert_eq!(failed, 1, "exactly one TurnFailed: {events:?}");
    assert!(
        matches!(events.last(), Some(TurnEvent::Failed(_))),
        "Failed is the last event: {events:?}"
    );
    assert!(
        !events.iter().any(|e| matches!(e, TurnEvent::Done(_))),
        "no Done follows a failure: {events:?}"
    );
}

/// A normal SSE text stream delivers every chunk and ends with `Done`.
///
/// WHY: the wasm lazy SSE path yields text as the fetch streams. A turn must
/// forward each chunk in order and end with one terminal `Done`.
#[valtron_test]
async fn an_sse_text_stream_delivers_its_chunks_and_ends_with_done() {
    let mut mock = MockModelProvider::new();
    // The HTTP backends stream snapshots of the text so far.
    mock.on_any(vec![
        mock_text("Hel"),
        mock_text("Hello"),
        mock_text("Hello there"),
    ]);
    let session = session_with(mock).await;

    let events: Vec<TurnEvent> = session
        .run_turn_stream("hi")
        .expect("the turn started")
        .events()
        .filter(|e| !matches!(e, TurnEvent::Progress(_)))
        .collect()
        .await;

    let chunks: Vec<&str> = events
        .iter()
        .filter_map(|e| match e {
            TurnEvent::Text(text) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(chunks, vec!["Hel", "Hello", "Hello there"], "{events:?}");
    match events.last() {
        Some(TurnEvent::Done(summary)) => assert!(summary.message_count > 0),
        other => panic!("expected a terminal Done, got {other:?}"),
    }
}

#[valtron_test]
async fn run_turn_keeps_the_partial_output_before_a_failure() {
    let session = session_with(fails_after_partial_output()).await;
    let turn = session
        .run_turn("do the thing")
        .await
        .expect("a mid-turn failure is not an Err");

    assert_eq!(turn.text(), "Working on it. ");
    assert_eq!(turn.tool_calls().count(), 1);
    assert_eq!(turn.tool_results().count(), 1);
    let failure = turn.failure().expect("the failure is reported");
    assert!(
        failure
            .to_string()
            .contains("mock failure after the tool round"),
        "{failure}"
    );
    assert!(matches!(turn.outcome(), TurnOutcome::Failed { .. }));
    // Deref to Vec<SessionRecord>: old call sites keep working.
    assert!(!turn.is_empty());
    assert!(!turn
        .iter()
        .any(|r| matches!(r, SessionRecord::FailedAction { .. })));
}

#[valtron_test]
async fn ask_returns_the_partial_text_and_the_error() {
    let session = session_with(fails_after_partial_output()).await;
    let answer = session.ask("do the thing").await.expect("the turn started");

    match &answer {
        Answer::Failed {
            partial_text,
            error,
            ..
        } => {
            assert_eq!(partial_text, "Working on it. ");
            assert!(error.to_string().contains("mock failure"), "{error}");
        }
        other @ Answer::Complete(_) => panic!("expected Answer::Failed, got {other:?}"),
    }
    assert_eq!(answer.text(), "Working on it. ");
    assert!(!answer.is_complete());
    assert!(answer.into_result().is_err());
}

#[valtron_test]
async fn events_yield_the_partial_output_then_a_terminal_failure() {
    let session = session_with(fails_after_partial_output()).await;
    let events: Vec<TurnEvent> = session
        .run_turn_stream("do the thing")
        .expect("the turn started")
        .events()
        .filter(|e| !matches!(e, TurnEvent::Progress(_)))
        .collect()
        .await;

    let text = events
        .iter()
        .position(|e| matches!(e, TurnEvent::Text(t) if t == "Working on it. "))
        .expect("the text arrives");
    let call = events
        .iter()
        .position(|e| matches!(e, TurnEvent::ToolCall { name, .. } if name == "shed"))
        .expect("the tool call arrives");
    let result = events
        .iter()
        .position(|e| matches!(e, TurnEvent::ToolResult { name, .. } if name == "shed"))
        .expect("the tool result arrives");
    assert!(text < call && call < result, "{events:?}");
    assert!(
        matches!(events.last(), Some(TurnEvent::Failed(_))),
        "Failed is the last event: {events:?}"
    );
    assert!(
        !events.iter().any(|e| matches!(e, TurnEvent::Done(_))),
        "no Done follows a failure: {events:?}"
    );
}

#[valtron_test]
async fn ask_and_events_on_a_completed_turn() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("Hel"), mock_text("lo")]);
    let session = session_with(mock).await;

    let answer = session.ask("hi").await.expect("turn runs");
    assert_eq!(answer, Answer::Complete("Hello".into()));

    let events: Vec<TurnEvent> = session
        .run_turn_stream("hi again")
        .expect("turn runs")
        .events()
        .collect()
        .await;
    let text: String = events
        .iter()
        .filter_map(|e| match e {
            TurnEvent::Text(t) => Some(t.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(text, "Hello");
    match events.last() {
        Some(TurnEvent::Done(summary)) => assert!(summary.message_count > 0),
        other => panic!("expected a terminal Done, got {other:?}"),
    }

    let turn = session.run_turn("and again").await.expect("turn runs");
    assert_eq!(turn.text(), "Hello");
    assert!(turn.failure().is_none());
    assert!(turn.usage().is_some(), "the summary's usage is exposed");
}

// ---------------------------------------------------------------------------
// Matrix 7.2 — run_turn_stream yields records progressively

#[valtron_test]
async fn run_turn_stream_yields_records() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("streamed")]);

    let session = session_with(mock).await;
    let stream = session
        .run_turn_stream(user_msg("hi"))
        .expect("stream should schedule");

    let mut assistant = Vec::new();
    for item in stream {
        if let Stream::Next(SessionRecord::Conversation {
            message: Messages::Assistant { content, .. },
        }) = item
        {
            if let ModelOutput::Text(t) = content {
                assistant.push(t.content);
            }
        }
    }
    assert_eq!(assistant, vec!["streamed".to_string()]);
}

// ---------------------------------------------------------------------------
// Matrix 6.5 — the assistant reply is persisted to session history

#[valtron_test]
async fn assistant_reply_persisted_to_history() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("remember me")]);

    let session = session_with(mock).await;
    session
        .run_turn(user_msg("hi"))
        .await
        .expect("turn succeeds");

    let history = session.message_api().all().await.expect("history readable");
    let has_assistant = history.iter().any(|r| {
        matches!(
            r,
            SessionRecord::Conversation {
                message: Messages::Assistant { .. }
            }
        )
    });
    assert!(
        has_assistant,
        "the assistant reply must be persisted: {history:?}"
    );
}

// ---------------------------------------------------------------------------
// Matrix 3.2 — follow_up is processed by a subsequent turn

#[valtron_test]
async fn follow_up_message_is_processed() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("answered")]);

    let session = session_with(mock).await;
    session.follow_up(user_msg("queued question"));

    // run_turn drains the follow-up queue at the outer boundary alongside its
    // own prompt; both are answered.
    let records = session
        .run_turn(user_msg("direct question"))
        .await
        .expect("turn succeeds");
    assert!(
        !assistant_texts(&records).is_empty(),
        "a queued follow-up must be answered: {records:?}"
    );
}

// ---------------------------------------------------------------------------
// Matrix 6.9 — end() drains queues and persists remaining messages

#[valtron_test]
async fn end_persists_queued_messages() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("hi")]);

    let session = session_with(mock).await;
    session.follow_up(user_msg("left in the queue"));

    session.end().await.expect("end should succeed");

    let history = session.message_api().all().await.expect("history readable");
    let persisted_user = history.iter().any(|r| {
        matches!(
            r,
            SessionRecord::Conversation {
                message: Messages::User { .. }
            }
        )
    });
    assert!(
        persisted_user,
        "end() must persist the queued message, not drop it: {history:?}"
    );
}

// ---------------------------------------------------------------------------
// Matrix 3.1 — steer injects a priority message answered on the next turn

#[valtron_test]
async fn steer_injects_priority_message() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("steered reply")]);

    let session = session_with(mock).await;
    session.steer(user_msg("urgent priority"));
    // steer() sets the priority queue; run the turn, then confirm the priority
    // message reached session history (whether the turn Ok's or trips loop
    // detection on the mock's identical replies — both drain the queue).
    let _ = session.run_turn(user_msg("normal")).await;

    let history = session.message_api().all().await.expect("history readable");
    let saw_priority = history.iter().any(|r| matches!(
        r,
        SessionRecord::Conversation { message: Messages::User { content: UserModelContent::Text(TextContent { content, .. }), .. } }
        if content == "urgent priority"
    ));
    assert!(
        saw_priority,
        "the steered priority message must be processed and persisted: {history:?}"
    );
}

// ---------------------------------------------------------------------------
// Persistent (SQL) stores run a session through the async store traits

#[valtron_test]
async fn build_and_run_a_turn_on_sql_backed_stores() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("hello from sqlite")]);

    let session: SqlSession = AgentSession::builder(mock.into_router(), test_clock())
        .with_doc_store(SqlDocumentStore::new(in_memory_turso().await))
        .with_memory_store(KvMemoryStore::new(in_memory_turso().await))
        .with_model("mock")
        .build()
        .await
        .expect("a session over default SQL stores builds");

    let records = session
        .run_turn(user_msg("hi"))
        .await
        .expect("turn should succeed");
    assert_eq!(
        assistant_texts(&records),
        vec!["hello from sqlite".to_string()]
    );
}

// ---------------------------------------------------------------------------
// Proposal 15, item 6: turns and steering take anything Into<Messages>

#[valtron_test]
async fn run_turn_accepts_a_plain_string() {
    let mut mock = MockModelProvider::new();
    mock.on(
        last_user_contains("plain prompt"),
        vec![mock_text("got it")],
    );
    mock.on_any(vec![mock_text("wrong prompt")]);
    let session = session_with(mock).await;

    let records = session
        .run_turn("plain prompt")
        .await
        .expect("turn should succeed");
    assert_eq!(assistant_texts(&records), vec!["got it".to_string()]);

    // An owned String works the same way.
    let records = session
        .run_turn(String::from("plain prompt again"))
        .await
        .expect("turn should succeed");
    assert_eq!(assistant_texts(&records), vec!["got it".to_string()]);
}

#[valtron_test]
async fn follow_up_accepts_a_plain_string() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("ok")]);
    let session = session_with(mock).await;

    session.follow_up("queued as a user message");
    let queued = session.steering_queues().drain_follow_up();
    assert_eq!(queued.len(), 1);
    assert!(matches!(
        &queued[0],
        Messages::User { role: MessageRole::User, content: UserModelContent::Text(t), .. }
            if t.content == "queued as a user message"
    ));
}

// ---------------------------------------------------------------------------
// TurnStream keeps the raw valtron stream reachable (review on #65)

mod raw_stream_access {
    use super::*;
    use foundation_ai::agentic::{AgentProgress, Turn, TurnStream};
    use foundation_core::valtron::{DrivenStreamIterator, StreamIterator, StreamIteratorExt};

    type Raw = DrivenStreamIterator<
        foundation_ai::agentic::internals::AgentLoop<
            MemoryDocumentStore,
            KvMemoryStore<MemoryStorage>,
        >,
    >;

    /// Compile-time: a `TurnStream` is a valtron `StreamIterator` over
    /// `SessionRecord` / `AgentProgress`.
    fn assert_stream_iterator<S>(_: &S)
    where
        S: StreamIterator<D = SessionRecord, P = AgentProgress>,
    {
    }

    fn texts<I>(items: I) -> Vec<String>
    where
        I: Iterator<Item = Stream<String, AgentProgress>>,
    {
        items
            .filter_map(|item| match item {
                Stream::Next(text) if !text.is_empty() => Some(text),
                _ => None,
            })
            .collect::<Vec<_>>()
    }

    fn streamed(
        reply: &str,
    ) -> (
        Session,
        TurnStream<MemoryDocumentStore, KvMemoryStore<MemoryStorage>>,
    ) {
        let mut mock = MockModelProvider::new();
        mock.on_any(vec![mock_text(reply)]);
        // These tests drive the turn synchronously; the in-memory stores make
        // `build()` resolve at once, so `block_on` is the sync boundary here.
        let session = block_on(session_with(mock));
        let stream = session
            .run_turn_stream("hi")
            .expect("stream should schedule");
        (session, stream)
    }

    #[valtron_test]
    fn stream_iterator_ext_combinators_apply_to_a_turn_stream() {
        let (_session, stream) = streamed("mapped");
        assert_stream_iterator(&stream);

        // `map_done` straight on the TurnStream.
        let mapped = stream.map_done(|record| Turn::text_of(&record));
        assert_eq!(texts(mapped), vec!["mapped".to_string()]);
    }

    #[valtron_test]
    fn into_stream_iter_and_filter_done_on_a_turn_stream() {
        let (_session, stream) = streamed("filtered");

        let only_conversation = stream
            .into_stream_iter()
            .filter_done(|record| matches!(record, SessionRecord::Conversation { .. }))
            .map_done(|record| Turn::text_of(&record));
        assert_eq!(texts(only_conversation), vec!["filtered".to_string()]);
    }

    #[valtron_test]
    fn inner_mut_drives_the_raw_iterator_and_the_turn_stream_stays_usable() {
        let (_session, mut stream) = streamed("raw");

        // Drive the raw valtron iterator through the borrow…
        let mut assistant = Vec::new();
        while let Some(item) = stream.inner_mut().next() {
            if let Stream::Next(record) = item {
                let text = Turn::text_of(&record);
                if !text.is_empty() {
                    assistant.push(text);
                }
            }
        }
        assert_eq!(assistant, vec!["raw".to_string()]);
        // …and the TurnStream is still there, reporting the same state.
        assert!(stream.inner().is_closed());
        assert!(stream.is_closed());
        assert!(stream.next().is_none());
    }

    #[valtron_test]
    fn into_inner_and_from_hand_over_the_raw_iterator() {
        let (_session, stream) = streamed("handed over");
        let raw: Raw = stream.into_inner();
        let mapped = raw.map_done(|record| Turn::text_of(&record));
        assert_eq!(texts(mapped), vec!["handed over".to_string()]);

        let (_session, stream) = streamed("converted");
        let raw = Raw::from(stream);
        let mapped = raw.map_done(|record| Turn::text_of(&record));
        assert_eq!(texts(mapped), vec!["converted".to_string()]);
    }
}

// ---------------------------------------------------------------------------
// TurnStream::into_text_stream — the async text-only view a chat UI streams

/// Deltas (local backends) arrive whole; the turn's text adds up once.
#[valtron_test]
async fn text_stream_yields_deltas_once() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("Hel"), mock_text("lo")]);
    let pieces: Vec<TurnTextEvent> = session_with(mock)
        .await
        .run_turn_stream("hi")
        .expect("turn runs")
        .into_text_stream()
        .collect()
        .await;
    let text: String = pieces
        .iter()
        .filter_map(|e| match e {
            TurnTextEvent::Text(t) => Some(t.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(text, "Hello", "{pieces:?}");
    assert!(pieces
        .iter()
        .all(|p| !matches!(p, TurnTextEvent::Text(t) if t.is_empty())));
    assert!(
        matches!(pieces.last(), Some(TurnTextEvent::Done(_))),
        "{pieces:?}"
    );
}

/// Snapshots (HTTP backends re-send the text so far) yield only what is new.
#[valtron_test]
async fn text_stream_turns_snapshots_into_new_text() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![
        mock_text("Hel"),
        mock_text("Hello"),
        mock_text("Hello!"),
    ]);
    let pieces: Vec<TurnTextEvent> = session_with(mock)
        .await
        .run_turn_stream("hi")
        .expect("turn runs")
        .into_text_stream()
        .collect()
        .await;
    let text: String = pieces
        .iter()
        .filter_map(|e| match e {
            TurnTextEvent::Text(t) => Some(t.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(text, "Hello!", "{pieces:?}");
    assert_eq!(pieces.first(), Some(&TurnTextEvent::Text("Hel".into())));
    assert!(
        matches!(pieces.last(), Some(TurnTextEvent::Done(_))),
        "{pieces:?}"
    );
}

/// Complete: each event is the whole text so far, so a replacing client shows
/// the message once.
#[valtron_test]
async fn text_messages_complete_gives_the_text_so_far() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("H"), mock_text("Hi"), mock_text("Hi there")]);
    let pieces: Vec<TurnTextEvent> = session_with(mock)
        .await
        .run_turn_stream("hi")
        .expect("turn runs")
        .into_text_messages(TextDelivery::Complete)
        .collect()
        .await;
    let texts: Vec<&str> = pieces
        .iter()
        .filter_map(|e| match e {
            TurnTextEvent::Text(t) => Some(t.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, vec!["H", "Hi", "Hi there"], "{pieces:?}");
    assert!(
        matches!(pieces.last(), Some(TurnTextEvent::Done(_))),
        "{pieces:?}"
    );
}

/// Final: one text event with the whole message, then the terminal outcome.
#[valtron_test]
async fn text_messages_final_gives_one_message() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("H"), mock_text("Hi"), mock_text("Hi there")]);
    let pieces: Vec<TurnTextEvent> = session_with(mock)
        .await
        .run_turn_stream("hi")
        .expect("turn runs")
        .into_text_messages(TextDelivery::Final)
        .collect()
        .await;
    let texts: Vec<&str> = pieces
        .iter()
        .filter_map(|e| match e {
            TurnTextEvent::Text(t) => Some(t.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, vec!["Hi there"], "{pieces:?}");
    assert!(
        matches!(pieces.last(), Some(TurnTextEvent::Done(_))),
        "{pieces:?}"
    );
}

/// Delta is the default: `into_text_stream` equals
/// `into_text_messages(TextDelivery::Delta)`.
#[valtron_test]
async fn text_stream_is_the_delta_delivery() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("H"), mock_text("Hi"), mock_text("Hi there")]);
    let pieces: Vec<TurnTextEvent> = session_with(mock)
        .await
        .run_turn_stream("hi")
        .expect("turn runs")
        .into_text_messages(TextDelivery::Delta)
        .collect()
        .await;
    let texts: Vec<&str> = pieces
        .iter()
        .filter_map(|e| match e {
            TurnTextEvent::Text(t) => Some(t.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, vec!["H", "i", " there"], "{pieces:?}");
}

/// A failing turn yields its partial text and then the `Failed` outcome, so a
/// chat UI can tell failure from success instead of the stream ending blank.
#[valtron_test]
async fn text_stream_reports_a_failed_turn() {
    let session = session_with(fails_after_partial_output()).await;
    let events: Vec<TurnTextEvent> = session
        .run_turn_stream("do the thing")
        .expect("the turn started")
        .into_text_stream()
        .collect()
        .await;

    let text: String = events
        .iter()
        .filter_map(|e| match e {
            TurnTextEvent::Text(t) => Some(t.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(text, "Working on it. ", "{events:?}");
    assert!(
        matches!(events.last(), Some(TurnTextEvent::Failed(_))),
        "Failed must be the terminal event: {events:?}"
    );
    assert!(
        !events.iter().any(|e| matches!(e, TurnTextEvent::Done(_))),
        "no Done follows a failure: {events:?}"
    );
}

/// A provider that errors in-band AFTER streaming partial text — the HTTP
/// backends' `Spread([Done(partial), Pending(Error)])` shape — must leave the
/// partial text in the turn and report the failure, not an empty success.
#[valtron_test]
async fn run_turn_keeps_partial_text_from_an_in_band_stream_error() {
    let mut mock = MockModelProvider::new();
    mock.stream_fails_after_partial(|_| true, vec![mock_text("Hello")], "stream exploded");

    let session = session_with(mock).await;
    let turn = session.run_turn("hi").await.expect("the turn started");

    assert_eq!(turn.text(), "Hello", "{turn:?}");
    assert!(
        matches!(turn.outcome(), TurnOutcome::Failed { .. }),
        "{turn:?}"
    );
    let failure = turn.failure().expect("the failure is reported");
    assert!(failure.to_string().contains("stream exploded"), "{failure}");
}

/// The same in-band stream error through `into_text_stream`: partial text, then
/// the terminal `Failed` — so a chat UI appends "Hello" and reports the error
/// instead of streaming a blank body.
#[valtron_test]
async fn text_stream_reports_an_in_band_stream_error_after_partial() {
    let mut mock = MockModelProvider::new();
    mock.stream_fails_after_partial(|_| true, vec![mock_text("Hello")], "stream exploded");

    let session = session_with(mock).await;
    let events: Vec<TurnTextEvent> = session
        .run_turn_stream("hi")
        .expect("the turn started")
        .into_text_stream()
        .collect()
        .await;

    let text: String = events
        .iter()
        .filter_map(|e| match e {
            TurnTextEvent::Text(t) => Some(t.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(text, "Hello", "{events:?}");
    assert!(
        matches!(events.last(), Some(TurnTextEvent::Failed(_))),
        "Failed must be the terminal event: {events:?}"
    );
    assert!(
        !events.iter().any(|e| matches!(e, TurnTextEvent::Done(_))),
        "no Done follows a failure: {events:?}"
    );
}

/// Sync at the boundary: a plain `for` loop over the async events, driven by
/// valtron's `run_stream_iter` — no separate sync API.
#[valtron_test]
async fn events_can_be_iterated_from_sync_code() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("Hel"), mock_text("lo")]);
    let session = session_with(mock).await;

    let mut text = String::new();
    let mut done = false;
    for event in foundation_core::valtron::run_stream_iter(
        session.run_turn_stream("hi").expect("turn runs").events(),
    )
    .expect("scheduled")
    {
        match event {
            TurnEvent::Text(t) => text.push_str(&t),
            TurnEvent::Done(_) => done = true,
            _ => {}
        }
    }
    assert_eq!(text, "Hello");
    assert!(done, "the terminal Done arrived");

    let answer =
        foundation_core::valtron::block_on_future(session.ask("again")).expect("turn runs");
    assert_eq!(answer.text(), "Hello");
}

/// The `Model` trait's async-first `generate_async` returns a scripted
/// completion on a native mock provider (the default implementation runs the
/// synchronous `generate`).
#[valtron_test]
async fn generate_async_returns_completion() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("async mock reply")]);

    let model: BoxModel = mock
        .get_model(&ModelId::from("mock"))
        .expect("the mock resolves its model");

    let interaction = ModelInteraction {
        system_prompt: None,
        soul: None,
        tools_shed: ToolDeclarations::default(),
        messages: vec![Messages::user("hi")],
        chat_template: None,
        tool_choice: None,
    };

    let out = model
        .generate_async(interaction, None)
        .await
        .expect("async completion");
    assert_eq!(out.len(), 1, "one assistant message");
    match &out[0] {
        Messages::Assistant {
            content: ModelOutput::Text(t),
            ..
        } => assert_eq!(t.content, "async mock reply"),
        other => panic!("expected assistant text, got {other:?}"),
    }
}

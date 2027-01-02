//! Unit, concurrency, and property-based state-machine oracle tests (`state.rs`).

use std::collections::{BTreeMap, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Barrier};
use std::task::{Context, Poll, Waker};

use foundation_ai_js_providers::{
    DiagnosticLog, DiagnosticOverflowPolicy, EmitOutcome, ErrorCategory, ExecutionChannel,
    ExecutionLimits, ExecutionState, JsExecutionStream, NetworkHandleGuard, RedactionConfig,
    RuntimeResourceCounters, SecretRedactor, StreamEvent, StreamEventPayload, StructuredError,
    TimerGuard, TryPopOutcome,
};
use foundation_core::valtron::valtron_test;
use proptest::prelude::*;

use super::support::{ctx_with_clock, ManualClock};

fn noop_waker() -> Waker {
    Waker::noop().clone()
}

#[derive(Debug, Clone)]
enum ModelOp {
    EmitChunk(String),
    EmitCompletion,
    CommitFail,
    CommitCancel,
    CommitTimeout,
    Pop,
    RecordLog(String),
}

fn model_op_strategy() -> impl Strategy<Value = ModelOp> {
    prop_oneof![
        4 => "[a-z0-9]{1,8}".prop_map(ModelOp::EmitChunk),
        2 => Just(ModelOp::EmitCompletion),
        1 => Just(ModelOp::CommitFail),
        1 => Just(ModelOp::CommitCancel),
        1 => Just(ModelOp::CommitTimeout),
        4 => Just(ModelOp::Pop),
        1 => "[a-z]{1,6}".prop_map(ModelOp::RecordLog),
    ]
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum OracleTerminal {
    Completed(StreamEvent),
    Error(ErrorCategory),
}

/// Reference state-machine oracle verifying laws `L5`, `L6`, `L7`, `L8`, `L9`, and invariants `I3`, `I5`.
struct ChannelOracle {
    state: ExecutionState,
    next_seq: u64,
    capacity: usize,
    queue: VecDeque<StreamEvent>,
    terminal: Option<OracleTerminal>,
    delivered_sequences: Vec<u64>,
    terminal_error_delivered: bool,
}

impl ChannelOracle {
    fn new(capacity: usize) -> Self {
        Self {
            state: ExecutionState::Pending,
            next_seq: 0,
            capacity,
            queue: VecDeque::new(),
            terminal: None,
            delivered_sequences: Vec::new(),
            terminal_error_delivered: false,
        }
    }

    fn try_emit_chunk(&mut self, text: String) -> Option<EmitOutcome> {
        if self.state.is_terminal() {
            return Some(EmitOutcome::DroppedPostTerminal);
        }
        if self.queue.len() >= self.capacity {
            // Skip blocking enqueue in single-step synchronous oracle; backpressure is tested separately.
            return None;
        }
        let seq = self.next_seq;
        self.next_seq += 1;
        if seq == 0 && self.state == ExecutionState::Pending {
            self.state = ExecutionState::Streaming;
        }
        self.queue.push_back(StreamEvent {
            sequence: seq,
            payload: StreamEventPayload::TextChunk { text },
            metadata: BTreeMap::new(),
        });
        Some(EmitOutcome::Enqueued(seq))
    }

    fn emit_completion(&mut self) -> EmitOutcome {
        if self.state.is_terminal() {
            return EmitOutcome::DroppedPostTerminal;
        }
        self.state = ExecutionState::Completed;
        let seq = self.next_seq;
        self.next_seq += 1;
        self.terminal = Some(OracleTerminal::Completed(StreamEvent {
            sequence: seq,
            payload: StreamEventPayload::Completion {
                stop_reason: "stop".to_string(),
            },
            metadata: BTreeMap::new(),
        }));
        EmitOutcome::Completed(seq)
    }

    fn commit_fail(&mut self) -> bool {
        if self.state.is_terminal() {
            return false;
        }
        self.state = ExecutionState::Failed;
        self.terminal = Some(OracleTerminal::Error(ErrorCategory::AdapterRuntime));
        true
    }

    fn commit_cancel(&mut self) -> bool {
        if self.state.is_terminal() {
            return false;
        }
        self.state = ExecutionState::Cancelled;
        self.queue.clear();
        self.terminal = Some(OracleTerminal::Error(ErrorCategory::Cancellation));
        true
    }

    fn commit_timeout(&mut self) -> bool {
        if self.state.is_terminal() {
            return false;
        }
        self.state = ExecutionState::TimedOut;
        self.queue.clear();
        self.terminal = Some(OracleTerminal::Error(ErrorCategory::Timeout));
        true
    }

    fn pop(&mut self) -> Result<Option<StreamEvent>, ErrorCategory> {
        if let Some(ev) = self.queue.pop_front() {
            self.delivered_sequences.push(ev.sequence);
            return Ok(Some(ev));
        }
        if self.state.is_terminal() {
            if let Some(term) = self.terminal.take() {
                return match term {
                    OracleTerminal::Completed(ev) => {
                        self.delivered_sequences.push(ev.sequence);
                        Ok(Some(ev))
                    }
                    OracleTerminal::Error(cat) => {
                        self.terminal_error_delivered = true;
                        Err(cat)
                    }
                };
            }
            return Ok(None);
        }
        Ok(None)
    }
}

proptest! {
    #[test]
    fn prop_six_state_machine_matches_reference_oracle(
        capacity in 1usize..=6,
        ops in prop::collection::vec(model_op_strategy(), 1..40),
    ) {
        let clock = Arc::new(ManualClock::new());
        let counters = Arc::new(RuntimeResourceCounters::new());
        let redactor = Arc::new(SecretRedactor::new(
            RedactionConfig::default(),
            None,
            &BTreeMap::new(),
        ));
        let limits = ExecutionLimits::default()
            .with_queue_capacity(capacity)
            .with_diagnostic_overflow_policy(DiagnosticOverflowPolicy::Truncate);

        let token = "tok-oracle-0001".to_string();
        let channel = ExecutionChannel::new(token.clone(), limits, redactor, clock, counters);
        let mut oracle = ChannelOracle::new(capacity);

        for op in ops {
            match op {
                ModelOp::EmitChunk(text) => {
                    if let Some(expected_outcome) = oracle.try_emit_chunk(text.clone()) {
                        let actual = futures_lite::future::block_on(channel.emit_event(
                            &token,
                            StreamEventPayload::TextChunk { text },
                            BTreeMap::new(),
                        ))
                        .expect("emit chunk");
                        prop_assert_eq!(actual, expected_outcome);
                    }
                }
                ModelOp::EmitCompletion => {
                    let expected = oracle.emit_completion();
                    let actual = futures_lite::future::block_on(channel.emit_event(
                        &token,
                        StreamEventPayload::Completion {
                            stop_reason: "stop".to_string(),
                        },
                        BTreeMap::new(),
                    ))
                    .expect("emit completion");
                    prop_assert_eq!(actual, expected);
                }
                ModelOp::CommitFail => {
                    let expected = oracle.commit_fail();
                    let actual = channel.commit_failure(StructuredError::adapter_runtime("boom"));
                    prop_assert_eq!(actual, expected);
                }
                ModelOp::CommitCancel => {
                    let expected = oracle.commit_cancel();
                    let actual = channel.commit_cancel("cancelled");
                    prop_assert_eq!(actual, expected);
                }
                ModelOp::CommitTimeout => {
                    let expected = oracle.commit_timeout();
                    let actual = channel.commit_timeout(StructuredError::timeout("expired"));
                    prop_assert_eq!(actual, expected);
                }
                ModelOp::Pop => {
                    let was_active = !oracle.state.is_terminal();
                    let had_queue = !oracle.queue.is_empty();
                    let oracle_res = oracle.pop();
                    let actual = channel.try_pop_for_consumer();
                    match (oracle_res, actual) {
                        (Ok(Some(expected_ev)), TryPopOutcome::Event(actual_ev)) => {
                            prop_assert_eq!(actual_ev, expected_ev);
                        }
                        (Err(expected_cat), TryPopOutcome::Error(actual_err)) => {
                            prop_assert_eq!(actual_err.category, expected_cat);
                        }
                        (Ok(None), TryPopOutcome::Pending) => {
                            prop_assert!(was_active && !had_queue);
                        }
                        (Ok(None), TryPopOutcome::Ended) => {
                            prop_assert!(!was_active);
                        }
                        (exp, act) => {
                            prop_assert!(false, "mismatch: expected {exp:?}, got {act:?}");
                        }
                    }
                }
                ModelOp::RecordLog(line) => {
                    let _ = channel.record_diagnostic_log(&line);
                }
            }

            // State matches after every transition.
            prop_assert_eq!(channel.state(), oracle.state);
        }

        // Verify contiguous 0-based sequence numbers for every delivered event (Invariant I3).
        for (idx, seq) in oracle.delivered_sequences.iter().enumerate() {
            prop_assert_eq!(*seq, idx as u64);
        }

        // If terminal, repeated cancel is idempotent (Law L8) and late emissions drop (Law L6).
        if oracle.state.is_terminal() {
            let final_state = oracle.state;
            prop_assert!(!channel.commit_cancel("duplicate cancel"));
            prop_assert_eq!(channel.state(), final_state);

            let late = futures_lite::future::block_on(channel.emit_event(
                &token,
                StreamEventPayload::TextChunk {
                    text: "late".to_string(),
                },
                BTreeMap::new(),
            ))
            .expect("late emit returns DroppedPostTerminal");
            prop_assert_eq!(late, EmitOutcome::DroppedPostTerminal);
            prop_assert_eq!(channel.state(), final_state);
        }
    }
}

#[test]
fn atomic_first_terminal_state_wins_across_concurrent_threads() {
    for _round in 0..25 {
        let clock = Arc::new(ManualClock::new());
        let counters = Arc::new(RuntimeResourceCounters::new());
        let redactor = Arc::new(SecretRedactor::new(
            RedactionConfig::default(),
            None,
            &BTreeMap::new(),
        ));
        let token = "tok-race".to_string();
        let channel = ExecutionChannel::new(
            token.clone(),
            ExecutionLimits::default(),
            redactor,
            clock,
            counters,
        );

        let barrier = Arc::new(Barrier::new(4));

        let c1 = Arc::clone(&channel);
        let b1 = Arc::clone(&barrier);
        let t1 = std::thread::spawn(move || {
            b1.wait();
            c1.commit_cancel("race cancel")
        });

        let c2 = Arc::clone(&channel);
        let b2 = Arc::clone(&barrier);
        let t2 = std::thread::spawn(move || {
            b2.wait();
            c2.commit_failure(StructuredError::adapter_runtime("race fail"))
        });

        let c3 = Arc::clone(&channel);
        let b3 = Arc::clone(&barrier);
        let t3 = std::thread::spawn(move || {
            b3.wait();
            c3.commit_timeout(StructuredError::timeout("race timeout"))
        });

        let c4 = Arc::clone(&channel);
        let b4 = Arc::clone(&barrier);
        let tok4 = token.clone();
        let t4 = std::thread::spawn(move || {
            b4.wait();
            matches!(
                futures_lite::future::block_on(c4.emit_event(
                    &tok4,
                    StreamEventPayload::Completion {
                        stop_reason: "stop".to_string(),
                    },
                    BTreeMap::new(),
                ))
                .expect("completion emit"),
                EmitOutcome::Completed(_)
            )
        });

        let winners = usize::from(t1.join().expect("t1"))
            + usize::from(t2.join().expect("t2"))
            + usize::from(t3.join().expect("t3"))
            + usize::from(t4.join().expect("t4"));
        assert_eq!(winners, 1, "exactly one terminal transition must win");
        assert!(channel.state().is_terminal());

        // Exactly one terminal outcome is delivered, followed by Ended.
        let first = channel.try_pop_for_consumer();
        assert!(matches!(
            first,
            TryPopOutcome::Event(_) | TryPopOutcome::Error(_)
        ));
        assert_eq!(channel.try_pop_for_consumer(), TryPopOutcome::Ended);
    }
}

#[valtron_test]
async fn bounded_queue_backpressure_pauses_idle_timer_while_total_deadline_runs() {
    let clock = Arc::new(ManualClock::new());
    let counters = Arc::new(RuntimeResourceCounters::new());
    let redactor = Arc::new(SecretRedactor::new(
        RedactionConfig::default(),
        None,
        &BTreeMap::new(),
    ));
    let limits = ExecutionLimits::default()
        .with_queue_capacity(2)
        .with_idle_chunk_timeout_ms(100)
        .with_total_deadline_ms(500);
    let token = "tok-bp".to_string();
    let channel = ExecutionChannel::new(
        token.clone(),
        limits,
        redactor,
        Arc::clone(&clock) as Arc<dyn foundation_context::Clock>,
        counters,
    );

    // Fill bounded queue of capacity 2.
    assert_eq!(
        channel
            .emit_event(
                &token,
                StreamEventPayload::TextChunk {
                    text: "a".to_string()
                },
                BTreeMap::new(),
            )
            .await
            .expect("emit 0"),
        EmitOutcome::Enqueued(0)
    );
    assert_eq!(
        channel
            .emit_event(
                &token,
                StreamEventPayload::TextChunk {
                    text: "b".to_string()
                },
                BTreeMap::new(),
            )
            .await
            .expect("emit 1"),
        EmitOutcome::Enqueued(1)
    );

    // Start 3rd emission: queue is full, so polling must suspend and pause idle timer.
    let mut blocked_emit = Box::pin(channel.emit_event(
        &token,
        StreamEventPayload::TextChunk {
            text: "c".to_string(),
        },
        BTreeMap::new(),
    ));
    let waker = noop_waker();
    let mut cx = Context::from_waker(&waker);
    assert!(matches!(
        Pin::as_mut(&mut blocked_emit).poll(&mut cx),
        Poll::Pending
    ));
    assert!(channel.is_in_backpressure());

    // Advance clock past idle_chunk_timeout_ms (100ms), staying below total_deadline_ms (500ms).
    clock.advance_ms(300);
    assert!(
        channel.check_timeouts().is_none(),
        "idle timer must remain paused during backpressure"
    );

    // Pop one item to relieve backpressure -> 3rd emission completes.
    let popped0 = channel.try_pop_for_consumer();
    assert!(matches!(popped0, TryPopOutcome::Event(ev) if ev.sequence == 0));

    let emit2_res = blocked_emit.await.expect("emit 2 completes after pop");
    assert_eq!(emit2_res, EmitOutcome::Enqueued(2));
    assert!(!channel.is_in_backpressure());

    // Now advance past idle timeout (100ms) while NOT in backpressure -> idle timeout triggers.
    clock.advance_ms(110);
    let idle_err = channel
        .check_timeouts()
        .expect("idle timeout should fire when not in backpressure");
    assert_eq!(idle_err.category, ErrorCategory::Timeout);

    // Also prove total deadline fires EVEN during backpressure.
    let clock2 = Arc::new(ManualClock::new());
    let channel2 = ExecutionChannel::new(
        token.clone(),
        ExecutionLimits::default()
            .with_queue_capacity(1)
            .with_idle_chunk_timeout_ms(100)
            .with_total_deadline_ms(400),
        Arc::new(SecretRedactor::new(
            RedactionConfig::default(),
            None,
            &BTreeMap::new(),
        )),
        Arc::clone(&clock2) as Arc<dyn foundation_context::Clock>,
        Arc::new(RuntimeResourceCounters::new()),
    );
    let _ = channel2
        .emit_event(
            &token,
            StreamEventPayload::TextChunk {
                text: "x".to_string(),
            },
            BTreeMap::new(),
        )
        .await
        .expect("fill queue");
    let mut blocked2 = Box::pin(channel2.emit_event(
        &token,
        StreamEventPayload::TextChunk {
            text: "y".to_string(),
        },
        BTreeMap::new(),
    ));
    assert!(matches!(
        Pin::as_mut(&mut blocked2).poll(&mut cx),
        Poll::Pending
    ));
    assert!(channel2.is_in_backpressure());

    clock2.advance_ms(450);
    let total_err = channel2
        .check_timeouts()
        .expect("total deadline must still expire during backpressure");
    assert_eq!(total_err.category, ErrorCategory::Timeout);
}

#[valtron_test]
async fn reserved_terminal_slot_delivers_completion_and_failure_on_full_queue() {
    let clock = Arc::new(ManualClock::new());
    let counters = Arc::new(RuntimeResourceCounters::new());
    let redactor = Arc::new(SecretRedactor::new(
        RedactionConfig::default(),
        None,
        &BTreeMap::new(),
    ));
    let limits = ExecutionLimits::default().with_queue_capacity(2);
    let token = "tok-slot".to_string();

    // Case 1: Full queue + Completion -> drains 0, 1, then delivers Completion at seq 2.
    let ch_ok = ExecutionChannel::new(
        token.clone(),
        limits.clone(),
        Arc::clone(&redactor),
        Arc::clone(&clock) as Arc<dyn foundation_context::Clock>,
        Arc::clone(&counters),
    );
    assert_eq!(
        ch_ok
            .emit_event(
                &token,
                StreamEventPayload::TextChunk {
                    text: "0".to_string()
                },
                BTreeMap::new(),
            )
            .await
            .unwrap(),
        EmitOutcome::Enqueued(0)
    );
    assert_eq!(
        ch_ok
            .emit_event(
                &token,
                StreamEventPayload::TextChunk {
                    text: "1".to_string()
                },
                BTreeMap::new(),
            )
            .await
            .unwrap(),
        EmitOutcome::Enqueued(1)
    );
    assert_eq!(
        ch_ok
            .emit_event(
                &token,
                StreamEventPayload::Completion {
                    stop_reason: "stop".to_string()
                },
                BTreeMap::new(),
            )
            .await
            .unwrap(),
        EmitOutcome::Completed(2)
    );
    assert_eq!(ch_ok.state(), ExecutionState::Completed);

    assert!(matches!(ch_ok.try_pop_for_consumer(), TryPopOutcome::Event(ev) if ev.sequence == 0));
    assert!(matches!(ch_ok.try_pop_for_consumer(), TryPopOutcome::Event(ev) if ev.sequence == 1));
    assert!(matches!(
        ch_ok.try_pop_for_consumer(),
        TryPopOutcome::Event(ev) if ev.sequence == 2 && matches!(ev.payload, StreamEventPayload::Completion { .. })
    ));
    assert_eq!(ch_ok.try_pop_for_consumer(), TryPopOutcome::Ended);

    // Case 2: Full queue + Failed -> drains 0, 1, then delivers Error (no sequence consumed).
    let ch_fail = ExecutionChannel::new(
        token.clone(),
        limits,
        redactor,
        clock as Arc<dyn foundation_context::Clock>,
        counters,
    );
    let _ = ch_fail
        .emit_event(
            &token,
            StreamEventPayload::TextChunk {
                text: "0".to_string(),
            },
            BTreeMap::new(),
        )
        .await
        .unwrap();
    let _ = ch_fail
        .emit_event(
            &token,
            StreamEventPayload::TextChunk {
                text: "1".to_string(),
            },
            BTreeMap::new(),
        )
        .await
        .unwrap();
    assert!(ch_fail.commit_failure(StructuredError::upstream_provider("503")));
    assert_eq!(ch_fail.state(), ExecutionState::Failed);

    assert!(matches!(ch_fail.try_pop_for_consumer(), TryPopOutcome::Event(ev) if ev.sequence == 0));
    assert!(matches!(ch_fail.try_pop_for_consumer(), TryPopOutcome::Event(ev) if ev.sequence == 1));
    assert!(matches!(
        ch_fail.try_pop_for_consumer(),
        TryPopOutcome::Error(err) if err.category == ErrorCategory::UpstreamProvider
    ));
    assert_eq!(ch_fail.try_pop_for_consumer(), TryPopOutcome::Ended);
}

#[valtron_test]
async fn consumer_drop_triggers_cancellation_and_drops_buffered_events() {
    let clock = Arc::new(ManualClock::new());
    let counters = Arc::new(RuntimeResourceCounters::new());
    let redactor = Arc::new(SecretRedactor::new(
        RedactionConfig::default(),
        None,
        &BTreeMap::new(),
    ));
    let token = "tok-drop".to_string();
    let channel = ExecutionChannel::new(
        token.clone(),
        ExecutionLimits::default(),
        redactor,
        Arc::clone(&clock) as Arc<dyn foundation_context::Clock>,
        counters,
    );

    let stream = JsExecutionStream::new(Arc::clone(&channel), ctx_with_clock(clock));
    let _ = channel
        .emit_event(
            &token,
            StreamEventPayload::TextChunk {
                text: "unread".to_string(),
            },
            BTreeMap::new(),
        )
        .await
        .unwrap();
    assert_eq!(channel.state(), ExecutionState::Streaming);

    let abort = channel.abort_token();
    drop(stream);

    assert_eq!(channel.state(), ExecutionState::Cancelled);
    assert!(abort.is_aborted());
    // Unread buffered event was dropped; only terminal Cancellation error remains.
    assert!(matches!(
        channel.try_pop_for_consumer(),
        TryPopOutcome::Error(err) if err.category == ErrorCategory::Cancellation
    ));
    assert_eq!(channel.try_pop_for_consumer(), TryPopOutcome::Ended);
}

#[valtron_test]
async fn forged_token_and_oversized_event_are_rejected_with_adapter_runtime() {
    let clock = Arc::new(ManualClock::new());
    let counters = Arc::new(RuntimeResourceCounters::new());
    let redactor = Arc::new(SecretRedactor::new(
        RedactionConfig::default(),
        None,
        &BTreeMap::new(),
    ));
    let limits = ExecutionLimits::default().with_max_event_bytes(16);
    let channel =
        ExecutionChannel::new("real-token".to_string(), limits, redactor, clock, counters);

    let forged = channel
        .emit_event(
            "forged-token",
            StreamEventPayload::TextChunk {
                text: "hi".to_string(),
            },
            BTreeMap::new(),
        )
        .await
        .unwrap_err();
    assert_eq!(forged.category, ErrorCategory::AdapterRuntime);
    assert_eq!(channel.state(), ExecutionState::Pending);

    let oversized = channel
        .emit_event(
            "real-token",
            StreamEventPayload::TextChunk {
                text: "01234567890123456789".to_string(),
            },
            BTreeMap::new(),
        )
        .await
        .unwrap_err();
    assert_eq!(oversized.category, ErrorCategory::AdapterRuntime);
    assert_eq!(channel.state(), ExecutionState::Failed);
}

#[test]
fn diagnostic_log_overflow_policies_and_resource_snapshot_counters() {
    let redactor = SecretRedactor::new(RedactionConfig::default(), None, &BTreeMap::new());

    // Strict policy returns ResourceLimit on overflow.
    let mut strict = DiagnosticLog::new(10);
    strict
        .append(
            "12345",
            &redactor,
            DiagnosticOverflowPolicy::FailWithResourceLimit,
        )
        .expect("fits");
    let err = strict
        .append(
            "678901",
            &redactor,
            DiagnosticOverflowPolicy::FailWithResourceLimit,
        )
        .unwrap_err();
    assert_eq!(err.category, ErrorCategory::ResourceLimit);
    assert_eq!(strict.total_bytes, 5);

    // Truncate policy stays within max_bytes and respects UTF-8 char boundaries.
    let mut trunc = DiagnosticLog::new(7);
    trunc
        .append("ab", &redactor, DiagnosticOverflowPolicy::Truncate)
        .expect("first");
    // Multi-byte UTF-8: each 'é' is 2 bytes, so remaining 5 bytes fits "éé" (4 bytes).
    trunc
        .append("éééé", &redactor, DiagnosticOverflowPolicy::Truncate)
        .expect("truncated utf8");
    assert!(trunc.total_bytes <= 7);
    assert_eq!(trunc.entries[1], "éé");

    // ResourceSnapshot & RAII guards.
    let counters = Arc::new(RuntimeResourceCounters::new());
    counters.try_acquire_execution(1).expect("slot 1");
    let cap_err = counters.try_acquire_execution(1).unwrap_err();
    assert_eq!(cap_err.category, ErrorCategory::ResourceLimit);

    let net_guard = NetworkHandleGuard::acquire(Arc::clone(&counters));
    let timer_guard = TimerGuard::acquire(Arc::clone(&counters));
    let mid = counters.snapshot(false, false);
    assert_eq!(mid.active_executions, 1);
    assert_eq!(mid.open_network_handles, 1);
    assert_eq!(mid.active_timers, 1);
    assert!(!mid.stream_closed);
    assert!(!mid.isolate_reclaimed);

    drop(net_guard);
    drop(timer_guard);

    let channel = ExecutionChannel::new(
        "tok-res".to_string(),
        ExecutionLimits::default(),
        Arc::new(redactor),
        Arc::new(ManualClock::new()),
        Arc::clone(&counters),
    );
    channel.mark_isolate_reclaimed();
    // Second reclaim call must be idempotent and never underflow.
    channel.mark_isolate_reclaimed();

    let end = channel.resource_snapshot();
    assert_eq!(end.active_executions, 0);
    assert_eq!(end.open_network_handles, 0);
    assert_eq!(end.active_timers, 0);
    assert!(end.stream_closed);
    assert!(end.isolate_reclaimed);
}

#[test]
fn concurrent_emit_and_pop_preserve_contiguous_sequences_across_completion() {
    let clock = Arc::new(ManualClock::new());
    let counters = Arc::new(RuntimeResourceCounters::new());
    let redactor = Arc::new(SecretRedactor::new(
        RedactionConfig::default(),
        None,
        &BTreeMap::new(),
    ));
    let token = "tok-seq-race".to_string();

    for _ in 0..200 {
        let channel = ExecutionChannel::new(
            token.clone(),
            ExecutionLimits::default(),
            Arc::clone(&redactor),
            Arc::clone(&clock) as Arc<dyn foundation_context::Clock>,
            Arc::clone(&counters),
        );
        let producer_channel = Arc::clone(&channel);
        let producer_token = token.clone();
        let barrier = Arc::new(Barrier::new(2));
        let producer_barrier = Arc::clone(&barrier);

        let producer = std::thread::spawn(move || {
            futures_lite::future::block_on(async move {
                producer_barrier.wait();
                for idx in 0..5 {
                    let _ = producer_channel
                        .emit_event(
                            &producer_token,
                            StreamEventPayload::TextChunk {
                                text: format!("chunk-{idx}"),
                            },
                            BTreeMap::new(),
                        )
                        .await
                        .expect("emit chunk");
                }
                let _ = producer_channel
                    .emit_event(
                        &producer_token,
                        StreamEventPayload::Completion {
                            stop_reason: "stop".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await
                    .expect("emit completion");
            });
        });

        barrier.wait();
        let mut sequences = Vec::new();
        loop {
            match channel.try_pop_for_consumer() {
                TryPopOutcome::Event(ev) => sequences.push(ev.sequence),
                TryPopOutcome::Pending => std::thread::yield_now(),
                TryPopOutcome::Ended => break,
                TryPopOutcome::Error(err) => panic!("unexpected error: {err:?}"),
            }
        }
        producer.join().expect("producer join");
        assert_eq!(sequences, vec![0, 1, 2, 3, 4, 5]);
    }
}

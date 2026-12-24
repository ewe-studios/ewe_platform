//! Live cross-platform validation application harness and acceptance tests.
//!
//! These tests verify Story 02 Feature 04 laws across in-process channels,
//! newline-delimited JSON (NDJSON) transport, release isolation, missing
//! evidence handling, and a live headless Chromium document.

use core::future::Future;
use std::collections::VecDeque;
use std::io::{self, BufReader, Read, Write};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};

use foundation_browser::{
    resolve_browser, AccessibilityLimits, AccessibilityNode, AccessibilityTree, Browser,
    BrowserDriver, BrowserError, LaunchConfig, Page, ScreenshotLimits, ScreenshotMode,
};
use foundation_context::Ctx;
use foundation_inspect::images::{
    compute_ssim_structure, evaluate_comp_diff, CompDiffConfig, ImageLimits, PhaseGate, RgbaImage,
};
use foundation_inspect::shared::{
    evaluate, BodyCopy, CheckResult, Heading, RuleSettings, SeparatorLimit, Snapshot, Status,
    SNAPSHOT_VERSION,
};
use foundation_inspect::window::{Bounds, CoordinateSpace, Fact, Unavailable, WindowSource};
use foundation_ui::inspection::web::{WebInspectionBackend, WebInspectionConfig};
use foundation_ui::inspection::{
    in_process_session, serve_ndjson_session, ActionInput, ActionReceipt, ActionTarget,
    Capabilities, ControlAction, ControlHandle, ControlNode, ControlRole, ControlState,
    ControlTree, DriverError, DriverLimits, EvidenceFamily, ExternalTransportSession,
    InspectionBackend, InspectionSession, ObservationRequest, Scope, SessionId,
    SharedInspectionHandler, TargetedAction, ViewRevision, PROTOCOL_VERSION,
};
use foundation_ui_native::inspection_activation::{
    has_inspection_driver_flag, resolve_inspection_launch_with_build, ActivationError,
    InspectionLaunchState, INSPECTION_DRIVER_FLAG,
};
use serde::Deserialize;
use serde_json::json;

const RULE_SKIPPED_HEADING: &str = "skipped-heading";
const RULE_EM_DASH_OVERUSE: &str = "em-dash-overuse";
const RULE_NESTED_CARDS: &str = "nested-cards";
const RULE_BROKEN_IMAGE: &str = "broken-image";
const RULE_TEXT_OCCLUSION: &str = "text-occlusion";
const FIX_ISSUES_CONTROL: &str = "fix-issues";
const SWITCH_MISSING_CONTROL: &str = "switch-missing-evidence";

const FAILING_PROSE: &str =
    "Status — alpha — beta — gamma — delta — epsilon — zeta — eta — theta — iota — kappa.";
const CLEAN_PROSE: &str = "Status report is clear and uses standard punctuation.";

/// Validation view state exposed by [`ValidationAppFixture`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ValidationViewState {
    /// Intentional skipped heading (`h1` to `h3`) and em-dash overuse.
    Failing,
    /// Valid heading outline (`h1` to `h2`) and clean body prose.
    Passing,
    /// Previously failing view fixed through isolated session input.
    EditedClear,
    /// Native or incomplete surface that omits heading and body evidence.
    MissingEvidence,
}

struct FixtureState {
    view_state: ValidationViewState,
    revision: ViewRevision,
    focused_control: Option<String>,
    focus_change_count: usize,
    action_count: u32,
}

/// Deterministic cross-platform validation application backend for acceptance tests.
struct ValidationAppFixture {
    session_id: SessionId,
    window_name: String,
    surface: String,
    source: WindowSource,
    state: Mutex<FixtureState>,
    disconnect_calls: AtomicUsize,
}

impl ValidationAppFixture {
    /// Create a validation fixture that starts in the intentional failing state.
    fn failing(session_id: impl Into<String>, window_name: impl Into<String>) -> Self {
        Self::new(
            session_id,
            window_name,
            "browser",
            WindowSource::Web,
            ValidationViewState::Failing,
        )
    }

    /// Create a validation fixture that starts in the clean passing state.
    fn passing(session_id: impl Into<String>, window_name: impl Into<String>) -> Self {
        Self::new(
            session_id,
            window_name,
            "browser",
            WindowSource::Web,
            ValidationViewState::Passing,
        )
    }

    /// Create a native desktop fixture that omits heading semantics and body copy.
    fn missing_evidence_native(
        session_id: impl Into<String>,
        window_name: impl Into<String>,
    ) -> Self {
        Self::new(
            session_id,
            window_name,
            "gpui",
            WindowSource::Gpui,
            ValidationViewState::MissingEvidence,
        )
    }

    /// Create a browser fixture with missing heading and separator evidence.
    fn missing_evidence_web(session_id: impl Into<String>, window_name: impl Into<String>) -> Self {
        Self::new(
            session_id,
            window_name,
            "browser",
            WindowSource::Web,
            ValidationViewState::MissingEvidence,
        )
    }

    fn new(
        session_id: impl Into<String>,
        window_name: impl Into<String>,
        surface: impl Into<String>,
        source: WindowSource,
        view_state: ValidationViewState,
    ) -> Self {
        Self {
            session_id: SessionId::new(session_id),
            window_name: window_name.into(),
            surface: surface.into(),
            source,
            state: Mutex::new(FixtureState {
                view_state,
                revision: ViewRevision::new(1),
                focused_control: None,
                focus_change_count: 0,
                action_count: 0,
            }),
            disconnect_calls: AtomicUsize::new(0),
        }
    }

    fn focus_change_count(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .focus_change_count
    }

    fn focused_control(&self) -> Option<String> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .focused_control
            .clone()
    }

    fn disconnect_count(&self) -> usize {
        self.disconnect_calls.load(Ordering::Acquire)
    }

    fn build_controls(&self, revision: ViewRevision, focused: Option<&str>) -> Vec<ControlNode> {
        let fix_bounds = Bounds {
            x: 24.0,
            y: 120.0,
            width: 140.0,
            height: 36.0,
        };
        let missing_bounds = Bounds {
            x: 180.0,
            y: 120.0,
            width: 180.0,
            height: 36.0,
        };
        let heading_bounds = Bounds {
            x: 24.0,
            y: 24.0,
            width: 320.0,
            height: 32.0,
        };

        vec![
            ControlNode {
                handle: ControlHandle::new(
                    self.session_id.clone(),
                    self.window_name.clone(),
                    revision,
                    "ctrl-title",
                ),
                parent: None,
                author_name: Some("page-title".to_owned()),
                accessible_name: Some("Validation App".to_owned()),
                role: ControlRole::Heading,
                declared_role: Some(ControlRole::Heading),
                supported_actions: Vec::new(),
                state: ControlState::default()
                    .with_enabled(true)
                    .with_focused(focused == Some("page-title")),
                accessibility_bounds: Fact::Measured(heading_bounds),
                hit_bounds: Fact::Unknown(Unavailable::HitBoundsNotReported),
                redacted_value: false,
            },
            ControlNode {
                handle: ControlHandle::new(
                    self.session_id.clone(),
                    self.window_name.clone(),
                    revision,
                    "ctrl-fix-issues",
                ),
                parent: None,
                author_name: Some(FIX_ISSUES_CONTROL.to_owned()),
                accessible_name: Some("Fix issues".to_owned()),
                role: ControlRole::Button,
                declared_role: Some(ControlRole::Button),
                supported_actions: vec![ControlAction::Click, ControlAction::Activate],
                state: ControlState::default()
                    .with_enabled(true)
                    .with_focused(focused == Some(FIX_ISSUES_CONTROL)),
                accessibility_bounds: Fact::Measured(fix_bounds),
                hit_bounds: Fact::Unknown(Unavailable::HitBoundsNotReported),
                redacted_value: false,
            },
            ControlNode {
                handle: ControlHandle::new(
                    self.session_id.clone(),
                    self.window_name.clone(),
                    revision,
                    "ctrl-missing-evidence",
                ),
                parent: None,
                author_name: Some(SWITCH_MISSING_CONTROL.to_owned()),
                accessible_name: Some("Switch to missing evidence".to_owned()),
                role: ControlRole::Button,
                declared_role: Some(ControlRole::Button),
                supported_actions: vec![ControlAction::Click, ControlAction::Activate],
                state: ControlState::default()
                    .with_enabled(true)
                    .with_focused(focused == Some(SWITCH_MISSING_CONTROL)),
                accessibility_bounds: Fact::Measured(missing_bounds),
                hit_bounds: Fact::Unknown(Unavailable::HitBoundsNotReported),
                redacted_value: false,
            },
        ]
    }
    fn heading(identity: &str, level: u8, text: &str) -> Heading {
        Heading {
            identity: identity.to_owned(),
            level,
            text: text.to_owned(),
            footer: None,
            source_offset: None,
            line: None,
        }
    }

    fn build_snapshot(
        &self,
        view_state: ValidationViewState,
        target: String,
        revision: ViewRevision,
    ) -> Snapshot {
        let document = Some(format!("validation-rev-{revision}"));
        match view_state {
            ValidationViewState::Failing => Snapshot {
                version: SNAPSHOT_VERSION,
                surface: self.surface.clone(),
                target,
                document,
                headings: Some(vec![
                    Self::heading("heading-1", 1, "Validation App"),
                    Self::heading("heading-3", 3, "Skipped Section"),
                ]),
                body_copy: Some(BodyCopy {
                    text: FAILING_PROSE.to_owned(),
                    separator_count: 0,
                    separator_limits: Vec::new(),
                    truncated_reason: None,
                }),
                ..Snapshot::default()
            },
            ValidationViewState::Passing | ValidationViewState::EditedClear => Snapshot {
                version: SNAPSHOT_VERSION,
                surface: self.surface.clone(),
                target,
                document,
                headings: Some(vec![
                    Self::heading("heading-1", 1, "Validation App"),
                    Self::heading("heading-2", 2, "Ordered Section"),
                ]),
                body_copy: Some(BodyCopy {
                    text: CLEAN_PROSE.to_owned(),
                    separator_count: 0,
                    separator_limits: Vec::new(),
                    truncated_reason: None,
                }),
                ..Snapshot::default()
            },
            ValidationViewState::MissingEvidence => Snapshot {
                version: SNAPSHOT_VERSION,
                surface: self.surface.clone(),
                target,
                document,
                body_copy: (self.surface == "browser").then(|| BodyCopy {
                    text: CLEAN_PROSE.to_owned(),
                    separator_count: 0,
                    separator_limits: vec![SeparatorLimit::ListItems],
                    truncated_reason: None,
                }),
                notes: vec![
                    format!(
                        "Unavailable({:?}): native surface omits numbered heading levels.",
                        Unavailable::HeadingLevelsNotReported
                    ),
                    format!(
                        "Unavailable({:?}): native surface omits prose structure.",
                        Unavailable::BodyCopyStructureNotReported
                    ),
                    format!(
                        "Unavailable({:?}): separate hit bounds are not reported.",
                        Unavailable::HitBoundsNotReported
                    ),
                ],
                ..Snapshot::default()
            },
        }
    }
}

impl InspectionBackend for ValidationAppFixture {
    fn capabilities(&self) -> impl Future<Output = Result<Capabilities, DriverError>> + Send {
        let source = self.source;
        core::future::ready(Ok(Capabilities {
            protocol_version: PROTOCOL_VERSION,
            source,
            supported_actions: vec![ControlAction::Click, ControlAction::Activate],
            supported_observations: vec![EvidenceFamily::TextAndOrder, EvidenceFamily::Geometry],
            supports_foreground_activation: false,
            supports_hit_bounds: false,
            supports_focus_order: true,
            platform_notes: vec!["Deterministic validation application fixture.".to_owned()],
        }))
    }

    fn discover(
        &self,
        scope: Scope,
    ) -> impl Future<Output = Result<ControlTree, DriverError>> + Send {
        if scope.window_name != self.window_name {
            return core::future::ready(Err(DriverError::TargetNotFound));
        }

        let state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let revision = state.revision;
        let nodes = self.build_controls(revision, state.focused_control.as_deref());
        drop(state);

        let focus_order = nodes
            .iter()
            .filter(|node| !node.supported_actions.is_empty())
            .map(|node| node.handle.clone())
            .collect();

        let coordinates = if self.source == WindowSource::Web {
            CoordinateSpace::CssPixels
        } else {
            CoordinateSpace::WindowPoints
        };

        core::future::ready(Ok(ControlTree {
            session_id: self.session_id.clone(),
            window_name: scope.window_name,
            view_revision: revision,
            coordinates,
            scale_factor: 1.0,
            nodes,
            focus_order,
            active_descendant: None,
            semantic_mismatches: Vec::new(),
        }))
    }

    fn perform(
        &self,
        resolved_target: &ControlNode,
        action: &TargetedAction,
    ) -> impl Future<Output = Result<ActionReceipt, DriverError>> + Send {
        let target_name = resolved_target
            .author_name
            .as_deref()
            .unwrap_or(&resolved_target.handle.control_id);

        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let change_note = match target_name {
            FIX_ISSUES_CONTROL => {
                state.view_state = ValidationViewState::EditedClear;
                "transitioned validation view to edited-clear"
            }
            SWITCH_MISSING_CONTROL => {
                state.view_state = ValidationViewState::MissingEvidence;
                "transitioned validation view to missing-evidence"
            }
            _ => "clicked control without state transition",
        };
        state.action_count = state.action_count.saturating_add(1);
        state.revision = state.revision.next();
        let revision = state.revision;
        drop(state);

        core::future::ready(Ok(ActionReceipt {
            requested_action: action.action.kind(),
            resolved_target: resolved_target.handle.clone(),
            delivered_event_count: 1,
            observed_change: Some(change_note.to_owned()),
            view_revision: revision,
            foreground_preserved: action.preserve_foreground,
        }))
    }

    fn observe(
        &self,
        request: ObservationRequest,
    ) -> impl Future<Output = Result<Snapshot, DriverError>> + Send {
        if request.window_name != self.window_name {
            return core::future::ready(Err(DriverError::TargetNotFound));
        }

        let state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let view_state = state.view_state;
        let revision = state.revision;
        drop(state);

        core::future::ready(Ok(self.build_snapshot(
            view_state,
            request.window_name,
            revision,
        )))
    }

    fn on_disconnect(&self) -> impl Future<Output = ()> + Send {
        self.disconnect_calls.fetch_add(1, Ordering::AcqRel);
        core::future::ready(())
    }
}

/// Immutable pair of pre-edit and post-edit snapshots for deterministic replay checks.
#[derive(Debug, PartialEq)]
struct LiveSnapshotPair {
    settings: RuleSettings,
    snapshot_a: Snapshot,
    skipped_heading_a: CheckResult,
    em_dash_a: CheckResult,
    snapshot_b: Snapshot,
    skipped_heading_b: CheckResult,
    em_dash_b: CheckResult,
    receipt: ActionReceipt,
}

impl LiveSnapshotPair {
    /// Re-evaluate the original snapshot with its original settings to verify immutability.
    fn replay_initial(&self) -> (CheckResult, CheckResult) {
        (
            evaluate(RULE_SKIPPED_HEADING, &self.snapshot_a, &self.settings),
            evaluate(RULE_EM_DASH_OVERUSE, &self.snapshot_a, &self.settings),
        )
    }
}

/// Release build audit record verifying zero tooling side effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ReleaseAuditRecord {
    tooling_network_request_count: usize,
    open_driver_channel_count: usize,
    visible_test_marker_count: usize,
    normal_accessibility_healthy: bool,
}

impl ReleaseAuditRecord {
    const fn is_passing(self) -> bool {
        self.tooling_network_request_count == 0
            && self.open_driver_channel_count == 0
            && self.visible_test_marker_count == 0
            && self.normal_accessibility_healthy
    }
}

struct PipeBuffer {
    bytes: VecDeque<u8>,
    closed: bool,
}

struct PipeShared {
    buffer: Mutex<PipeBuffer>,
    ready: Condvar,
}

struct PipeReader(Arc<PipeShared>);
struct PipeWriter(Arc<PipeShared>);

fn memory_pipe() -> (PipeReader, PipeWriter) {
    let shared = Arc::new(PipeShared {
        buffer: Mutex::new(PipeBuffer {
            bytes: VecDeque::new(),
            closed: false,
        }),
        ready: Condvar::new(),
    });
    (PipeReader(Arc::clone(&shared)), PipeWriter(shared))
}

impl Read for PipeReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let mut guard = self
            .0
            .buffer
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        while guard.bytes.is_empty() && !guard.closed {
            guard = self
                .0
                .ready
                .wait(guard)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        let mut read_len = 0;
        while read_len < buf.len() {
            if let Some(byte) = guard.bytes.pop_front() {
                buf[read_len] = byte;
                read_len += 1;
            } else {
                break;
            }
        }
        Ok(read_len)
    }
}

impl Write for PipeWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut guard = self
            .0
            .buffer
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if guard.closed {
            return Err(io::Error::new(io::ErrorKind::BrokenPipe, "pipe closed"));
        }
        guard.bytes.extend(buf);
        self.0.ready.notify_all();
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for PipeWriter {
    fn drop(&mut self) {
        let mut guard = self
            .0
            .buffer
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.closed = true;
        self.0.ready.notify_all();
    }
}

fn observe_text_request(window_name: &str) -> ObservationRequest {
    ObservationRequest {
        window_name: window_name.to_owned(),
        rule_ids: vec![
            RULE_SKIPPED_HEADING.to_owned(),
            RULE_EM_DASH_OVERUSE.to_owned(),
        ],
        evidence_families: vec![EvidenceFamily::TextAndOrder],
        capture_scope: None,
        limits: DriverLimits::default(),
        include_accessibility_tree: true,
    }
}

/// Run the full discover, fail, live-edit, pass, and replay loop over any session.
async fn run_live_edit_and_replay_scenario<S: InspectionSession>(
    session: S,
    window_name: &str,
    settings: &RuleSettings,
) -> LiveSnapshotPair {
    let capabilities = session
        .capabilities()
        .await
        .expect("capabilities should succeed");
    assert_eq!(capabilities.protocol_version, PROTOCOL_VERSION);
    assert!(!capabilities.supports_foreground_activation);

    let initial_tree = session
        .discover(Scope::window(window_name))
        .await
        .expect("discover should succeed");
    assert!(
        initial_tree
            .nodes
            .iter()
            .any(|node| node.author_name.as_deref() == Some(FIX_ISSUES_CONTROL)),
        "validation app must expose the fix-issues control"
    );

    let snapshot_a = session
        .observe(observe_text_request(window_name))
        .await
        .expect("initial observe should succeed");
    let skipped_heading_a = evaluate(RULE_SKIPPED_HEADING, &snapshot_a, settings);
    let em_dash_a = evaluate(RULE_EM_DASH_OVERUSE, &snapshot_a, settings);
    assert_eq!(skipped_heading_a.status, Status::Fail);
    assert_eq!(skipped_heading_a.findings.len(), 1);
    assert_eq!(em_dash_a.status, Status::Advisory);
    assert_eq!(em_dash_a.findings.len(), 1);

    let receipt = session
        .perform(TargetedAction {
            target: ActionTarget::Named {
                window_name: window_name.to_owned(),
                author_name: FIX_ISSUES_CONTROL.to_owned(),
            },
            action: ActionInput::Click,
            preserve_foreground: true,
        })
        .await
        .expect("clicking fix-issues control should succeed");
    assert!(receipt.delivered_event_count > 0);
    assert!(receipt.foreground_preserved);
    assert!(receipt.view_revision > initial_tree.view_revision);

    let snapshot_b = session
        .observe(observe_text_request(window_name))
        .await
        .expect("post-edit observe should succeed");
    let skipped_heading_b = evaluate(RULE_SKIPPED_HEADING, &snapshot_b, settings);
    let em_dash_b = evaluate(RULE_EM_DASH_OVERUSE, &snapshot_b, settings);
    assert_eq!(skipped_heading_b.status, Status::Pass);
    assert_eq!(skipped_heading_b.findings.len(), 0);
    assert_eq!(em_dash_b.status, Status::Pass);
    assert_eq!(em_dash_b.findings.len(), 0);

    session.close().await.expect("session close should succeed");

    let pair = LiveSnapshotPair {
        settings: *settings,
        snapshot_a,
        skipped_heading_a,
        em_dash_a,
        snapshot_b,
        skipped_heading_b,
        em_dash_b,
        receipt,
    };

    let (replayed_skipped, replayed_em_dash) = pair.replay_initial();
    assert_eq!(replayed_skipped, pair.skipped_heading_a);
    assert_eq!(replayed_em_dash, pair.em_dash_a);
    assert_eq!(replayed_skipped.status, Status::Fail);
    assert_eq!(replayed_em_dash.status, Status::Advisory);

    pair
}

#[test]
fn l1_fixture_covers_failing_passing_and_missing_evidence_states() {
    let settings = RuleSettings::default();

    // Failing state reports skipped heading failure and em-dash advisory.
    let failing_handler = SharedInspectionHandler::new(
        SessionId::new("l1-failing"),
        DriverLimits::default(),
        ValidationAppFixture::failing("l1-failing", "main"),
    );
    let failing_snapshot =
        futures_lite::future::block_on(failing_handler.observe(observe_text_request("main")))
            .expect("failing snapshot should observe");
    let failing_heading = evaluate(RULE_SKIPPED_HEADING, &failing_snapshot, &settings);
    let failing_dashes = evaluate(RULE_EM_DASH_OVERUSE, &failing_snapshot, &settings);
    assert_eq!(failing_heading.status, Status::Fail);
    assert_eq!(failing_dashes.status, Status::Advisory);

    // Passing state passes both rules with zero findings.
    let passing_handler = SharedInspectionHandler::new(
        SessionId::new("l1-passing"),
        DriverLimits::default(),
        ValidationAppFixture::passing("l1-passing", "main"),
    );
    let passing_snapshot =
        futures_lite::future::block_on(passing_handler.observe(observe_text_request("main")))
            .expect("passing snapshot should observe");
    let passing_heading = evaluate(RULE_SKIPPED_HEADING, &passing_snapshot, &settings);
    let passing_dashes = evaluate(RULE_EM_DASH_OVERUSE, &passing_snapshot, &settings);
    assert_eq!(passing_heading.status, Status::Pass);
    assert_eq!(passing_heading.findings.len(), 0);
    assert_eq!(passing_dashes.status, Status::Pass);
    assert_eq!(passing_dashes.findings.len(), 0);

    // Missing-evidence state returns unknown instead of pass.
    let missing_handler = SharedInspectionHandler::new(
        SessionId::new("l1-missing"),
        DriverLimits::default(),
        ValidationAppFixture::missing_evidence_web("l1-missing", "main"),
    );
    let missing_snapshot =
        futures_lite::future::block_on(missing_handler.observe(observe_text_request("main")))
            .expect("missing-evidence snapshot should observe");
    let missing_heading = evaluate(RULE_SKIPPED_HEADING, &missing_snapshot, &settings);
    let missing_dashes = evaluate(RULE_EM_DASH_OVERUSE, &missing_snapshot, &settings);
    assert_eq!(missing_heading.status, Status::Unknown);
    assert_eq!(missing_dashes.status, Status::Unknown);
}

#[test]
fn l2_in_process_and_ndjson_transport_run_live_edit_and_immutable_replay() {
    let settings = RuleSettings::default();

    // Run over the bounded in-process typed channel.
    let in_process_handler = Arc::new(SharedInspectionHandler::new(
        SessionId::new("l2-session"),
        DriverLimits::default(),
        ValidationAppFixture::failing("l2-session", "validation"),
    ));
    let (in_process_client, runner) = in_process_session(Arc::clone(&in_process_handler));
    let runner_thread = thread::spawn(move || {
        futures_lite::future::block_on(runner.run());
    });
    let in_process_pair = futures_lite::future::block_on(run_live_edit_and_replay_scenario(
        in_process_client,
        "validation",
        &settings,
    ));
    runner_thread
        .join()
        .expect("in-process runner thread should finish cleanly");

    // Verify discovery and action did not focus any control.
    assert_eq!(in_process_handler.backend().focus_change_count(), 0);
    assert_eq!(in_process_handler.backend().focused_control(), None);
    assert_eq!(in_process_handler.backend().disconnect_count(), 1);

    // Run the exact same scenario over the private NDJSON external transport.
    let external_handler = Arc::new(SharedInspectionHandler::new(
        SessionId::new("l2-session"),
        DriverLimits::default(),
        ValidationAppFixture::failing("l2-session", "validation"),
    ));
    let (c2s_reader, c2s_writer) = memory_pipe();
    let (s2c_reader, s2c_writer) = memory_pipe();
    let server_handler = Arc::clone(&external_handler);
    let server_thread = thread::spawn(move || {
        futures_lite::future::block_on(serve_ndjson_session(
            server_handler,
            BufReader::new(c2s_reader),
            s2c_writer,
        ))
    });
    let external_client = ExternalTransportSession::new(
        BufReader::new(s2c_reader),
        c2s_writer,
        DriverLimits::default(),
    );
    let external_pair = futures_lite::future::block_on(run_live_edit_and_replay_scenario(
        external_client,
        "validation",
        &settings,
    ));
    server_thread
        .join()
        .expect("external transport server thread should finish cleanly")
        .expect("external transport server should exit without error");

    assert_eq!(external_handler.backend().focus_change_count(), 0);
    assert_eq!(external_handler.backend().focused_control(), None);
    assert_eq!(external_handler.backend().disconnect_count(), 1);

    // Both transports must return identical snapshots, receipts, and rule findings.
    assert_eq!(in_process_pair, external_pair);
}

#[test]
fn l3_release_build_rejects_driver_flag_and_stays_isolated() {
    let channel_opened = AtomicBool::new(false);

    // Release build with `--inspection-driver` fails before opening any channel.
    let launch_with_flag = resolve_inspection_launch_with_build(
        false,
        has_inspection_driver_flag(["validation_app", INSPECTION_DRIVER_FLAG]),
    );
    assert_eq!(launch_with_flag, Err(ActivationError::FeatureUnavailable));
    if matches!(launch_with_flag, Ok(InspectionLaunchState::Active)) {
        channel_opened.store(true, Ordering::Release);
    }
    assert!(!channel_opened.load(Ordering::Acquire));

    // Release build without the flag starts normally with driver disabled.
    let launch_without_flag =
        resolve_inspection_launch_with_build(false, has_inspection_driver_flag(["validation_app"]));
    assert_eq!(launch_without_flag, Ok(InspectionLaunchState::Disabled));
    if matches!(launch_without_flag, Ok(InspectionLaunchState::Active)) {
        channel_opened.store(true, Ordering::Release);
    }
    assert!(!channel_opened.load(Ordering::Acquire));

    // Verify release audit record rejects any non-zero tooling side effect.
    let clean_audit = ReleaseAuditRecord {
        tooling_network_request_count: 0,
        open_driver_channel_count: usize::from(channel_opened.load(Ordering::Acquire)),
        visible_test_marker_count: 0,
        normal_accessibility_healthy: true,
    };
    assert!(clean_audit.is_passing());

    let leaky_audit = ReleaseAuditRecord {
        open_driver_channel_count: 1,
        ..clean_audit
    };
    assert!(!leaky_audit.is_passing());
}

#[test]
fn l4_missing_evidence_never_yields_false_pass() {
    let settings = RuleSettings::default();
    let native_handler = SharedInspectionHandler::new(
        SessionId::new("l4-native"),
        DriverLimits::default(),
        ValidationAppFixture::missing_evidence_native("l4-native", "desktop"),
    );

    let snapshot =
        futures_lite::future::block_on(native_handler.observe(observe_text_request("desktop")))
            .expect("native missing-evidence snapshot should observe");
    assert_eq!(snapshot.surface, "gpui");
    assert!(snapshot.headings.is_none());
    assert!(snapshot.body_copy.is_none());

    let skipped = evaluate(RULE_SKIPPED_HEADING, &snapshot, &settings);
    let dashes = evaluate(RULE_EM_DASH_OVERUSE, &snapshot, &settings);

    assert_eq!(skipped.status, Status::Unknown);
    assert_ne!(skipped.status, Status::Pass);
    assert_eq!(skipped.findings.len(), 0);
    assert!(
        skipped
            .notes
            .iter()
            .any(|note| note.contains("Unavailable(")),
        "missing-evidence result must preserve explicit Unavailable reason"
    );
    assert!(
        skipped
            .notes
            .iter()
            .any(|note| note.contains("unavailable")),
        "missing-evidence result must explain why heading evaluation is unknown"
    );

    assert_eq!(dashes.status, Status::Unknown);
    assert_ne!(dashes.status, Status::Pass);
    assert_eq!(dashes.findings.len(), 0);
    assert!(
        dashes
            .notes
            .iter()
            .any(|note| note.contains("Unavailable(")),
        "missing-evidence body result must preserve explicit Unavailable reason"
    );
}

// ---------------------------------------------------------------------------
// Live headless Chromium validation application adapter and acceptance test
// ---------------------------------------------------------------------------

enum LiveBrowserCommand {
    Discover {
        scope: Scope,
        reply: mpsc::Sender<Result<ControlTree, DriverError>>,
    },
    Perform {
        target: Box<ControlNode>,
        action: Box<TargetedAction>,
        reply: mpsc::Sender<Result<ActionReceipt, DriverError>>,
    },
    Observe {
        request: ObservationRequest,
        reply: mpsc::Sender<Result<Snapshot, DriverError>>,
    },
    Eval {
        expression: String,
        reply: mpsc::Sender<Result<serde_json::Value, DriverError>>,
    },
    Disconnect {
        reply: mpsc::Sender<()>,
    },
}

struct LiveBrowserValidationBackend {
    session_id: SessionId,
    window_name: String,
    sender: Mutex<Option<mpsc::Sender<LiveBrowserCommand>>>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl LiveBrowserValidationBackend {
    fn launch(
        session_id: SessionId,
        window_name: impl Into<String>,
        launch_config: LaunchConfig,
        initial_url: String,
    ) -> Result<Self, DriverError> {
        let window_name = window_name.into();
        let (cmd_tx, cmd_rx) = mpsc::channel::<LiveBrowserCommand>();
        let (ready_tx, ready_rx) = mpsc::channel::<Result<(), DriverError>>();
        let worker_session = session_id.clone();
        let worker_window = window_name.clone();

        let handle = thread::Builder::new()
            .name("validation-app-browser".to_owned())
            .spawn(move || {
                run_live_browser_worker(
                    &worker_session,
                    &worker_window,
                    launch_config,
                    &initial_url,
                    &ready_tx,
                    &cmd_rx,
                );
            })
            .map_err(|error| DriverError::Transport(error.to_string()))?;

        match ready_rx.recv() {
            Ok(Ok(())) => Ok(Self {
                session_id,
                window_name,
                sender: Mutex::new(Some(cmd_tx)),
                worker: Mutex::new(Some(handle)),
            }),
            Ok(Err(error)) => {
                let _ = handle.join();
                Err(error)
            }
            Err(_) => {
                let _ = handle.join();
                Err(DriverError::Disconnected)
            }
        }
    }

    fn eval(&self, expression: &str) -> Result<serde_json::Value, DriverError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.send(LiveBrowserCommand::Eval {
            expression: expression.to_owned(),
            reply: reply_tx,
        })?;
        reply_rx.recv().unwrap_or(Err(DriverError::Disconnected))
    }

    fn send(&self, command: LiveBrowserCommand) -> Result<(), DriverError> {
        let guard = self
            .sender
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(sender) = guard.as_ref() else {
            return Err(DriverError::Disconnected);
        };
        sender.send(command).map_err(|_| DriverError::Disconnected)
    }

    fn shutdown(&self) {
        let sender = {
            let mut guard = self
                .sender
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard.take()
        };
        if let Some(sender) = sender {
            let (reply_tx, reply_rx) = mpsc::channel();
            if sender
                .send(LiveBrowserCommand::Disconnect { reply: reply_tx })
                .is_ok()
            {
                let _ = reply_rx.recv();
            }
        }
        let worker = {
            let mut guard = self
                .worker
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard.take()
        };
        if let Some(worker) = worker {
            let _ = worker.join();
        }
    }
}

impl Drop for LiveBrowserValidationBackend {
    fn drop(&mut self) {
        self.shutdown();
    }
}

impl InspectionBackend for LiveBrowserValidationBackend {
    fn capabilities(&self) -> impl Future<Output = Result<Capabilities, DriverError>> + Send {
        core::future::ready(Ok(Capabilities {
            protocol_version: PROTOCOL_VERSION,
            source: WindowSource::Web,
            supported_actions: vec![ControlAction::Click, ControlAction::Activate],
            supported_observations: vec![EvidenceFamily::TextAndOrder, EvidenceFamily::Geometry],
            supports_foreground_activation: false,
            supports_hit_bounds: false,
            supports_focus_order: true,
            platform_notes: vec!["Live Chromium validation application.".to_owned()],
        }))
    }

    fn discover(
        &self,
        scope: Scope,
    ) -> impl Future<Output = Result<ControlTree, DriverError>> + Send {
        if scope.window_name != self.window_name {
            return core::future::ready(Err(DriverError::TargetNotFound));
        }
        let (reply_tx, reply_rx) = mpsc::channel();
        let result = self
            .send(LiveBrowserCommand::Discover {
                scope,
                reply: reply_tx,
            })
            .and_then(|()| reply_rx.recv().unwrap_or(Err(DriverError::Disconnected)));
        core::future::ready(result)
    }

    fn perform(
        &self,
        resolved_target: &ControlNode,
        action: &TargetedAction,
    ) -> impl Future<Output = Result<ActionReceipt, DriverError>> + Send {
        let (reply_tx, reply_rx) = mpsc::channel();
        let result = self
            .send(LiveBrowserCommand::Perform {
                target: Box::new(resolved_target.clone()),
                action: Box::new(action.clone()),
                reply: reply_tx,
            })
            .and_then(|()| reply_rx.recv().unwrap_or(Err(DriverError::Disconnected)));
        core::future::ready(result)
    }

    fn observe(
        &self,
        request: ObservationRequest,
    ) -> impl Future<Output = Result<Snapshot, DriverError>> + Send {
        if request.window_name != self.window_name {
            return core::future::ready(Err(DriverError::TargetNotFound));
        }
        let (reply_tx, reply_rx) = mpsc::channel();
        let result = self
            .send(LiveBrowserCommand::Observe {
                request,
                reply: reply_tx,
            })
            .and_then(|()| reply_rx.recv().unwrap_or(Err(DriverError::Disconnected)));
        core::future::ready(result)
    }

    fn on_disconnect(&self) -> impl Future<Output = ()> + Send {
        let _ = &self.session_id;
        self.shutdown();
        core::future::ready(())
    }
}

#[derive(Debug, Deserialize)]
struct BrowserDomPayload {
    document: String,
    headings: Vec<Heading>,
    body_text: String,
}

fn run_live_browser_worker(
    session_id: &SessionId,
    window_name: &str,
    launch_config: LaunchConfig,
    initial_url: &str,
    ready_tx: &mpsc::Sender<Result<(), DriverError>>,
    cmd_rx: &mpsc::Receiver<LiveBrowserCommand>,
) {
    let browser_kind = launch_config.browser;
    let driver = match BrowserDriver::launch(launch_config) {
        Ok(driver) => driver,
        Err(error) => {
            let _ = ready_tx.send(Err(map_browser_error(error)));
            return;
        }
    };
    let page = match driver.new_page() {
        Ok(page) => page,
        Err(error) => {
            let _ = ready_tx.send(Err(map_browser_error(error)));
            return;
        }
    };
    if let Err(error) = page.goto(initial_url) {
        let _ = ready_tx.send(Err(map_browser_error(error)));
        return;
    }
    if ready_tx.send(Ok(())).is_err() {
        drop(page);
        close_browser(driver, browser_kind);
        return;
    }

    let mut revision = ViewRevision::new(1);

    while let Ok(command) = cmd_rx.recv() {
        match command {
            LiveBrowserCommand::Discover { scope, reply } => {
                let _ = reply.send(discover_browser_controls(
                    &page,
                    session_id,
                    window_name,
                    revision,
                    &scope,
                ));
            }
            LiveBrowserCommand::Perform {
                target,
                action,
                reply,
            } => {
                let outcome = perform_browser_action(&page, &target, &action, revision);
                if let Ok(receipt) = &outcome {
                    revision = receipt.view_revision;
                }
                let _ = reply.send(outcome);
            }
            LiveBrowserCommand::Observe { request, reply } => {
                let _ = reply.send(observe_browser_snapshot(&page, &request));
            }
            LiveBrowserCommand::Eval { expression, reply } => {
                let _ = reply.send(page.eval(&expression).map_err(map_browser_error));
            }
            LiveBrowserCommand::Disconnect { reply } => {
                drop(page);
                close_browser(driver, browser_kind);
                let _ = reply.send(());
                return;
            }
        }
    }

    drop(page);
    close_browser(driver, browser_kind);
}

fn close_browser(driver: BrowserDriver<'static>, browser: Browser) {
    if browser == Browser::Chromium {
        let _ = driver.close();
    } else {
        drop(driver);
    }
}

fn discover_browser_controls(
    page: &Page<'_>,
    session_id: &SessionId,
    window_name: &str,
    revision: ViewRevision,
    scope: &Scope,
) -> Result<ControlTree, DriverError> {
    let ax_tree: AccessibilityTree = page
        .observe_accessibility(&AccessibilityLimits::default())
        .map_err(map_browser_error)?;

    let nodes = ax_tree
        .nodes
        .iter()
        .filter(|node| scope.include_hidden || !node.state.hidden)
        .map(|node| convert_browser_node(node, session_id, window_name, revision))
        .collect();

    Ok(ControlTree {
        session_id: session_id.clone(),
        window_name: window_name.to_owned(),
        view_revision: revision,
        coordinates: CoordinateSpace::CssPixels,
        scale_factor: 1.0,
        nodes,
        focus_order: Vec::new(),
        active_descendant: None,
        semantic_mismatches: Vec::new(),
    })
}

fn convert_browser_node(
    node: &AccessibilityNode,
    session_id: &SessionId,
    window_name: &str,
    revision: ViewRevision,
) -> ControlNode {
    let role = match node.role.to_ascii_lowercase().as_str() {
        "button" => ControlRole::Button,
        "heading" => ControlRole::Heading,
        "textbox" => ControlRole::TextInput,
        "rootwebarea" | "webarea" => ControlRole::Window,
        _ => ControlRole::Group,
    };
    let supported_actions = if role == ControlRole::Button {
        vec![ControlAction::Click, ControlAction::Activate]
    } else {
        Vec::new()
    };
    let accessibility_bounds =
        node.bounds
            .map_or(Fact::Unknown(Unavailable::BoundsNotReported), |rect| {
                Fact::Measured(Bounds {
                    x: rect.x,
                    y: rect.y,
                    width: rect.width,
                    height: rect.height,
                })
            });

    ControlNode {
        handle: ControlHandle::new(
            session_id.clone(),
            window_name,
            revision,
            node.node_id.clone(),
        ),
        parent: None,
        author_name: node.author_id.clone(),
        accessible_name: (!node.accessible_name.trim().is_empty())
            .then(|| node.accessible_name.clone()),
        role,
        declared_role: None,
        supported_actions,
        state: ControlState {
            enabled: Some(node.state.enabled && !node.state.disabled),
            selected: node.state.selected,
            checked: node.state.checked,
            expanded: node.state.expanded,
            focused: Some(node.state.focused),
        },
        accessibility_bounds,
        hit_bounds: Fact::Unknown(Unavailable::HitBoundsNotReported),
        redacted_value: node.redacted_value,
    }
}

fn perform_browser_action(
    page: &Page<'_>,
    target: &ControlNode,
    action: &TargetedAction,
    revision: ViewRevision,
) -> Result<ActionReceipt, DriverError> {
    let author_name = target
        .author_name
        .as_deref()
        .ok_or(DriverError::TargetNotFound)?;
    let quoted = serde_json::to_string(author_name)
        .map_err(|error| DriverError::Transport(error.to_string()))?;
    let selector = format!("[id={quoted}]");

    match &action.action {
        ActionInput::Click | ActionInput::Activate => {
            let locator = page.locator(&selector);
            locator.scroll_into_view().map_err(map_browser_error)?;
            locator.click().map_err(map_browser_error)?;
        }
        _ => return Err(DriverError::UnsupportedCapability),
    }

    Ok(ActionReceipt {
        requested_action: action.action.kind(),
        resolved_target: target.handle.clone(),
        delivered_event_count: 1,
        observed_change: Some(format!("clicked {selector}")),
        view_revision: revision.next(),
        foreground_preserved: action.preserve_foreground,
    })
}

fn observe_browser_snapshot(
    page: &Page<'_>,
    request: &ObservationRequest,
) -> Result<Snapshot, DriverError> {
    let raw = page
        .eval(
            "(() => {\
                const nodes = Array.from(document.querySelectorAll('h1, h2, h3, h4, h5, h6'));\
                const headings = nodes.map((el, index) => ({\
                    identity: el.id || ('heading-' + index),\
                    level: Number(el.tagName.slice(1)) || 1,\
                    text: (el.innerText || el.textContent || '').trim(),\
                    footer: null,\
                }));\
                return {\
                    document: String(document.location.href || ''),\
                    headings,\
                    body_text: document.body ? (document.body.innerText || '') : '',\
                };\
            })()",
        )
        .map_err(map_browser_error)?;
    let payload: BrowserDomPayload =
        serde_json::from_value(raw).map_err(|error| DriverError::Transport(error.to_string()))?;

    Ok(Snapshot {
        version: SNAPSHOT_VERSION,
        surface: "browser".to_owned(),
        target: request.window_name.clone(),
        document: Some(payload.document),
        headings: Some(payload.headings),
        body_copy: Some(BodyCopy {
            text: payload.body_text,
            separator_count: 0,
            separator_limits: Vec::new(),
            truncated_reason: None,
        }),
        ..Snapshot::default()
    })
}

fn map_browser_error(error: BrowserError) -> DriverError {
    match error {
        BrowserError::SelectorNotFound(_) => DriverError::TargetNotFound,
        BrowserError::Timeout { .. } => DriverError::Timeout,
        BrowserError::Unsupported { .. } => DriverError::UnsupportedCapability,
        BrowserError::ConnectionLost { .. } => DriverError::Disconnected,
        other => DriverError::Transport(other.to_string()),
    }
}

#[test]
fn live_chromium_validation_app_runs_discover_fail_fix_pass_and_replay() {
    let launch_config = LaunchConfig::chromium()
        .headless(!foundation_browser::web::is_headful())
        .ctx(Ctx::host());

    if resolve_browser(&launch_config).is_err() {
        return;
    }

    let html_url = format!(
        "data:text/html;charset=utf-8,\
        <!doctype html><html><body>\
        <main id='app'>\
        <h1 id='heading-1'>Validation App</h1>\
        <h3 id='heading-section'>Skipped Section</h3>\
        <p id='body-copy'>{FAILING_PROSE}</p>\
        <input id='focus-anchor' aria-label='Focus anchor' value='stay'>\
        <button id='{FIX_ISSUES_CONTROL}' onclick='fixIssues()'>Fix Issues</button>\
        </main>\
        <script>\
        function fixIssues() {{\
            const oldHeading = document.getElementById('heading-section');\
            const fixed = document.createElement('h2');\
            fixed.id = 'heading-section';\
            fixed.textContent = 'Ordered Section';\
            oldHeading.replaceWith(fixed);\
            document.getElementById('body-copy').textContent = {clean_prose};\
        }}\
        </script>\
        </body></html>",
        clean_prose = json!(CLEAN_PROSE)
    );

    let session_id = SessionId::new("live-chromium-validation");
    let backend =
        LiveBrowserValidationBackend::launch(session_id.clone(), "main", launch_config, html_url)
            .expect("live Chromium validation backend should launch");

    // Focus an unrelated input before discovery to verify discovery preserves focus.
    backend
        .eval("document.getElementById('focus-anchor').focus()")
        .expect("focus anchor input");
    assert_eq!(
        backend
            .eval("document.activeElement.id")
            .expect("read active element before discovery")
            .as_str(),
        Some("focus-anchor")
    );

    let handler = Arc::new(SharedInspectionHandler::new(
        session_id,
        DriverLimits::default(),
        backend,
    ));

    // Confirm discovery leaves the active element undisturbed in Chromium.
    let discovered = futures_lite::future::block_on(handler.discover(Scope::window("main")))
        .expect("direct discovery should succeed");
    assert!(discovered
        .nodes
        .iter()
        .any(|node| node.author_name.as_deref() == Some(FIX_ISSUES_CONTROL)));
    assert_eq!(
        handler
            .backend()
            .eval("document.activeElement.id")
            .expect("read active element after discovery")
            .as_str(),
        Some("focus-anchor")
    );

    let (session, runner) = in_process_session(Arc::clone(&handler));
    let runner_thread = thread::spawn(move || {
        futures_lite::future::block_on(runner.run());
    });

    let pair = futures_lite::future::block_on(run_live_edit_and_replay_scenario(
        session,
        "main",
        &RuleSettings::default(),
    ));
    runner_thread
        .join()
        .expect("live browser runner thread should finish cleanly");

    assert_eq!(pair.snapshot_a.surface, "browser");
    assert_eq!(pair.snapshot_b.surface, "browser");
    assert!(handler.is_disconnected());
}

fn decode_png_to_rgba(png_bytes: &[u8]) -> RgbaImage {
    let decoded = image::load_from_memory(png_bytes)
        .expect("captured screenshot bytes must decode as valid PNG")
        .to_rgba8();
    let (width, height) = decoded.dimensions();
    RgbaImage::from_rgba(width, height, decoded.into_raw(), &ImageLimits::default())
        .expect("decoded RGBA pixels must satisfy foundation_inspect image limits")
}

fn observe_full_web_request(window_name: &str) -> ObservationRequest {
    ObservationRequest {
        window_name: window_name.to_owned(),
        rule_ids: vec![
            RULE_SKIPPED_HEADING.to_owned(),
            RULE_EM_DASH_OVERUSE.to_owned(),
            RULE_NESTED_CARDS.to_owned(),
            RULE_BROKEN_IMAGE.to_owned(),
            RULE_TEXT_OCCLUSION.to_owned(),
        ],
        evidence_families: vec![
            EvidenceFamily::TextAndOrder,
            EvidenceFamily::Geometry,
            EvidenceFamily::MotionAndEvents,
        ],
        capture_scope: None,
        limits: DriverLimits::default(),
        include_accessibility_tree: true,
    }
}

#[derive(Debug, Deserialize)]
struct SnapshotStreamRecord {
    revision: u64,
    stage: String,
    screenshot: String,
    snapshot: Snapshot,
}

fn assert_failing_web_rules(snapshot: &Snapshot, settings: &RuleSettings) {
    assert_eq!(
        evaluate(RULE_SKIPPED_HEADING, snapshot, settings).status,
        Status::Fail
    );
    assert_eq!(
        evaluate(RULE_EM_DASH_OVERUSE, snapshot, settings).status,
        Status::Advisory
    );
    assert_eq!(
        evaluate(RULE_NESTED_CARDS, snapshot, settings).status,
        Status::Fail
    );
    assert_eq!(
        evaluate(RULE_BROKEN_IMAGE, snapshot, settings).status,
        Status::Fail
    );
    assert_eq!(
        evaluate(RULE_TEXT_OCCLUSION, snapshot, settings).status,
        Status::Fail
    );
}

fn assert_passing_web_rules(snapshot: &Snapshot, settings: &RuleSettings) {
    for rule in [
        RULE_SKIPPED_HEADING,
        RULE_EM_DASH_OVERUSE,
        RULE_BROKEN_IMAGE,
        RULE_NESTED_CARDS,
        RULE_TEXT_OCCLUSION,
    ] {
        assert_eq!(
            evaluate(rule, snapshot, settings).status,
            Status::Pass,
            "rule {rule} must pass after clicking #fix-issues"
        );
    }
}

async fn capture_and_record_stage(
    backend: &WebInspectionBackend,
    stream_file: &mut std::fs::File,
    png_path: &std::path::Path,
    stage: &str,
    revision: ViewRevision,
    snapshot: &Snapshot,
) -> RgbaImage {
    let capture = backend
        .capture_screenshot(ScreenshotMode::Viewport, ScreenshotLimits::default())
        .await
        .expect("capture lossless viewport PNG screenshot");
    std::fs::write(png_path, &capture.png_bytes).expect("write PNG screenshot artifact");
    let rgba = decode_png_to_rgba(&capture.png_bytes);
    assert_eq!(rgba.width, capture.width);
    assert_eq!(rgba.height, capture.height);

    let record = json!({
        "revision": revision.value(),
        "stage": stage,
        "screenshot": png_path.display().to_string(),
        "snapshot": snapshot,
    });
    writeln!(
        stream_file,
        "{}",
        serde_json::to_string(&record).expect("serialize NDJSON stream record")
    )
    .expect("write NDJSON stream record");
    rgba
}

struct VisibleWebArtifacts<'a> {
    before_png: &'a std::path::Path,
    after_png: &'a std::path::Path,
    before_json: &'a std::path::Path,
    stream_ndjson: &'a std::path::Path,
}

fn verify_visual_diff_stream_and_replay(
    artifacts: &VisibleWebArtifacts<'_>,
    before_rgba: &RgbaImage,
    after_rgba: &RgbaImage,
    before_snapshot: &Snapshot,
    after_snapshot: &Snapshot,
    settings: &RuleSettings,
) {
    assert_ne!(
        before_rgba.pixels, after_rgba.pixels,
        "clicking #fix-issues must change rendered screenshot pixels"
    );
    let comp_diff = evaluate_comp_diff(
        "before_vs_after.png",
        before_rgba,
        after_rgba,
        &CompDiffConfig::for_phase(PhaseGate::Hero),
    );
    let metrics = comp_diff
        .images
        .expect("comp-diff must produce visual metrics for valid screenshots");
    assert!(
        metrics.overall < 1.0,
        "comp-diff overall score must detect visual change (got {})",
        metrics.overall
    );
    let ssim_score = compute_ssim_structure(before_rgba, after_rgba, &ImageLimits::default())
        .expect("SSIM computation must succeed for valid screenshots");
    assert!(
        ssim_score < 1.0,
        "SSIM must detect real pixel change between before.png and after.png (got {ssim_score})"
    );

    let stream_text = std::fs::read_to_string(artifacts.stream_ndjson).expect("read stream.ndjson");
    let stream_records: Vec<SnapshotStreamRecord> = stream_text
        .lines()
        .map(|line| {
            serde_json::from_str::<SnapshotStreamRecord>(line)
                .expect("every stream.ndjson line must parse as valid JSON")
        })
        .collect();
    assert_eq!(stream_records.len(), 2);
    assert_eq!(stream_records[0].stage, "before");
    assert_eq!(stream_records[1].stage, "after");
    assert_eq!(
        stream_records[0].screenshot,
        artifacts.before_png.display().to_string()
    );
    assert_eq!(
        stream_records[1].screenshot,
        artifacts.after_png.display().to_string()
    );
    assert!(stream_records[1].revision > stream_records[0].revision);
    assert_eq!(&stream_records[0].snapshot, before_snapshot);
    assert_eq!(&stream_records[1].snapshot, after_snapshot);

    let replayed_before: Snapshot = serde_json::from_slice(
        &std::fs::read(artifacts.before_json).expect("read persisted before_snapshot.json"),
    )
    .expect("deserialize persisted before_snapshot.json");
    assert_eq!(&replayed_before, before_snapshot);
    assert_failing_web_rules(&replayed_before, settings);
}

async fn run_visible_web_session<S: InspectionSession>(
    session: S,
    backend: &WebInspectionBackend,
    artifacts: &VisibleWebArtifacts<'_>,
    settings: &RuleSettings,
) -> (Snapshot, Snapshot, RgbaImage, RgbaImage) {
    let tree = session
        .discover(Scope::window("main"))
        .await
        .expect("discover controls on visible web validation app");
    assert!(
        tree.nodes
            .iter()
            .any(|node| node.author_name.as_deref() == Some(FIX_ISSUES_CONTROL)),
        "visible web app must expose #fix-issues control"
    );
    assert!(
        tree.nodes.iter().any(
            |node| node.author_name.as_deref() == Some("secret-password") && node.redacted_value
        ),
        "password field must remain redacted in discovered control tree"
    );

    let before_snapshot = session
        .observe(observe_full_web_request("main"))
        .await
        .expect("observe initial failing DOM snapshot");
    assert_eq!(before_snapshot.surface, "browser");
    assert_failing_web_rules(&before_snapshot, settings);

    std::fs::write(
        artifacts.before_json,
        serde_json::to_vec_pretty(&before_snapshot).expect("serialize before_snapshot.json"),
    )
    .expect("write before_snapshot.json artifact");

    let mut stream_file =
        std::fs::File::create(artifacts.stream_ndjson).expect("create stream.ndjson artifact");
    let before_rgba = capture_and_record_stage(
        backend,
        &mut stream_file,
        artifacts.before_png,
        "before",
        tree.view_revision,
        &before_snapshot,
    )
    .await;

    let receipt = session
        .perform(TargetedAction {
            target: ActionTarget::Named {
                window_name: "main".to_owned(),
                author_name: FIX_ISSUES_CONTROL.to_owned(),
            },
            action: ActionInput::Click,
            preserve_foreground: true,
        })
        .await
        .expect("click #fix-issues through InspectionSession");
    assert!(receipt.delivered_event_count > 0);
    assert!(receipt.view_revision > tree.view_revision);

    let after_snapshot = session
        .observe(observe_full_web_request("main"))
        .await
        .expect("observe updated DOM snapshot after #fix-issues");
    assert_passing_web_rules(&after_snapshot, settings);

    let after_rgba = capture_and_record_stage(
        backend,
        &mut stream_file,
        artifacts.after_png,
        "after",
        receipt.view_revision,
        &after_snapshot,
    )
    .await;
    stream_file.flush().expect("flush stream.ndjson");

    session.close().await.expect("close inspection session");

    (before_snapshot, after_snapshot, before_rgba, after_rgba)
}

#[test]
fn live_chromium_visible_web_app_validates_dom_snapshot_images_comp_diff_and_file_stream() {
    let launch_config = LaunchConfig::chromium()
        .headless(!foundation_browser::web::is_headful())
        .ctx(Ctx::host());

    if resolve_browser(&launch_config).is_err() {
        return;
    }

    let html_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples/inspect_validation/web/index.html")
        .canonicalize()
        .expect("visible web validation HTML file must exist");
    let html_url = format!("file://{}", html_path.display());

    let session_id = SessionId::new("live-visible-web-validation");
    let config = WebInspectionConfig::new(session_id.clone(), "main");
    let backend = WebInspectionBackend::launch(config, launch_config, Some(html_url))
        .expect("WebInspectionBackend must launch Chromium on validation app");
    let handler = Arc::new(SharedInspectionHandler::new(
        session_id,
        DriverLimits::default(),
        backend,
    ));

    let (session, runner) = in_process_session(Arc::clone(&handler));
    let runner_thread = thread::spawn(move || {
        futures_lite::future::block_on(runner.run());
    });

    let temp_dir = tempfile::tempdir().expect("create temporary artifact directory");
    let before_png = temp_dir.path().join("before.png");
    let after_png = temp_dir.path().join("after.png");
    let before_json = temp_dir.path().join("before_snapshot.json");
    let stream_ndjson = temp_dir.path().join("stream.ndjson");
    let artifacts = VisibleWebArtifacts {
        before_png: &before_png,
        after_png: &after_png,
        before_json: &before_json,
        stream_ndjson: &stream_ndjson,
    };
    let settings = RuleSettings::default();

    let (before_snapshot, after_snapshot, before_rgba, after_rgba) = futures_lite::future::block_on(
        run_visible_web_session(session, handler.backend(), &artifacts, &settings),
    );

    runner_thread
        .join()
        .expect("visible web validation runner thread must exit cleanly");
    assert!(handler.is_disconnected());

    verify_visual_diff_stream_and_replay(
        &artifacts,
        &before_rgba,
        &after_rgba,
        &before_snapshot,
        &after_snapshot,
        &settings,
    );
}

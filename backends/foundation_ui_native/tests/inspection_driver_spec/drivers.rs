//! Concrete in-process and external newline-delimited JSON (NDJSON) drivers.
//!
//! Both drivers route requests through [`SharedInspectionHandler`] against the
//! same deterministic host backend. Neither driver performs business assertions.

use core::future::Future;
use std::collections::VecDeque;
use std::io::{self, BufReader, Read, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};

use foundation_inspect::shared::{BodyCopy, Heading, SeparatorLimit, Snapshot, SNAPSHOT_VERSION};
use foundation_inspect::window::{Bounds, CoordinateSpace, Fact, Unavailable, WindowSource};
use foundation_ui::inspection::{
    in_process_session, serve_ndjson_session, ActionInput, ActionReceipt, ActionTarget,
    Capabilities, ControlAction, ControlHandle, ControlNode, ControlRole, ControlState,
    ControlTree, DriverError, DriverLimits, EvidenceFamily, ExternalTransportSession,
    InProcessSession, InspectionBackend, InspectionSession, ObservationRequest, Scope, SessionId,
    SharedInspectionHandler, TargetedAction, ViewRevision, PROTOCOL_VERSION,
};
use foundation_ui_native::inspection_activation::{
    has_inspection_driver_flag, resolve_inspection_launch_with_build, InspectionLaunchState,
};

use crate::protocol::{
    ActionOutcome, ActivationOutcome, DiscoveryObservation, InspectionDriverProtocol,
    SessionCloseOutcome, ViewPreset,
};

const FIX_ISSUES_CONTROL: &str = "fix-issues";
const SECRET_INPUT_CONTROL: &str = "api-secret";
const MISMATCH_CONTROL: &str = "status-badge";
const INITIAL_FOREGROUND_WINDOW: &str = "unrelated-foreground-window";
const INITIAL_POINTER_POSITION: (i32, i32) = (420, 310);

const RULE_SKIPPED_HEADING: &str = "skipped-heading";
const RULE_EM_DASH_OVERUSE: &str = "em-dash-overuse";

const FAILING_PROSE: &str =
    "Status — alpha — beta — gamma — delta — epsilon — zeta — eta — theta — iota — kappa.";
const CLEAN_PROSE: &str = "Status report is clear and uses standard punctuation.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BackendViewState {
    Failing,
    EditedClear,
    MissingEvidence,
}

struct HostState {
    view_state: BackendViewState,
    revision: ViewRevision,
    focused_control: Option<String>,
    focus_change_count: usize,
    foreground_window: String,
    system_pointer_position: (i32, i32),
    #[expect(
        dead_code,
        reason = "Stored on an unrelated window to verify discovery never leaks it"
    )]
    unrelated_window_secret: String,
}

/// Shared host state observed by one or more session backends.
struct SharedHost {
    window_name: String,
    allow_foreground_activation: bool,
    state: Mutex<HostState>,
}

impl SharedHost {
    fn new(
        window_name: impl Into<String>,
        preset: ViewPreset,
        allow_foreground_activation: bool,
        unrelated_secret: impl Into<String>,
    ) -> Self {
        let view_state = match preset {
            ViewPreset::Failing => BackendViewState::Failing,
            ViewPreset::MissingEvidence => BackendViewState::MissingEvidence,
        };
        Self {
            window_name: window_name.into(),
            allow_foreground_activation,
            state: Mutex::new(HostState {
                view_state,
                revision: ViewRevision::new(1),
                focused_control: None,
                focus_change_count: 0,
                foreground_window: INITIAL_FOREGROUND_WINDOW.to_owned(),
                system_pointer_position: INITIAL_POINTER_POSITION,
                unrelated_window_secret: unrelated_secret.into(),
            }),
        }
    }

    fn snapshot_host_metrics(&self) -> (usize, Option<String>, String, (i32, i32)) {
        let guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        (
            guard.focus_change_count,
            guard.focused_control.clone(),
            guard.foreground_window.clone(),
            guard.system_pointer_position,
        )
    }
}

struct ControlSpec<'a> {
    control_id: &'a str,
    author_name: &'a str,
    accessible_name: Option<&'a str>,
    role: ControlRole,
    declared_role: ControlRole,
    supported_actions: Vec<ControlAction>,
    accessibility_bounds: Fact<Bounds>,
    hit_bounds: Fact<Bounds>,
    redacted_value: bool,
}

/// Session-scoped backend bound to one [`SharedHost`].
struct SessionBackend {
    session_id: SessionId,
    host: Arc<SharedHost>,
    disconnect_calls: AtomicUsize,
}

impl SessionBackend {
    fn new(session_id: SessionId, host: Arc<SharedHost>) -> Self {
        Self {
            session_id,
            host,
            disconnect_calls: AtomicUsize::new(0),
        }
    }

    fn disconnect_count(&self) -> usize {
        self.disconnect_calls.load(Ordering::Acquire)
    }

    fn make_control(
        &self,
        revision: ViewRevision,
        focused: Option<&str>,
        spec: ControlSpec<'_>,
    ) -> ControlNode {
        ControlNode {
            handle: ControlHandle::new(
                self.session_id.clone(),
                self.host.window_name.clone(),
                revision,
                spec.control_id,
            ),
            parent: None,
            author_name: Some(spec.author_name.to_owned()),
            accessible_name: spec.accessible_name.map(str::to_owned),
            role: spec.role,
            declared_role: Some(spec.declared_role),
            supported_actions: spec.supported_actions,
            state: ControlState::default()
                .with_enabled(true)
                .with_focused(focused == Some(spec.author_name)),
            accessibility_bounds: spec.accessibility_bounds,
            hit_bounds: spec.hit_bounds,
            redacted_value: spec.redacted_value,
        }
    }

    fn build_controls(&self, revision: ViewRevision, focused: Option<&str>) -> Vec<ControlNode> {
        let title_bounds = Bounds {
            x: 24.0,
            y: 24.0,
            width: 320.0,
            height: 32.0,
        };
        let fix_accessibility_bounds = Bounds {
            x: 24.0,
            y: 120.0,
            width: 140.0,
            height: 36.0,
        };
        let fix_hit_bounds = Bounds {
            x: 20.0,
            y: 116.0,
            width: 148.0,
            height: 44.0,
        };
        let secret_bounds = Bounds {
            x: 24.0,
            y: 180.0,
            width: 240.0,
            height: 36.0,
        };
        let badge_bounds = Bounds {
            x: 24.0,
            y: 236.0,
            width: 120.0,
            height: 24.0,
        };

        // Keep unrelated window content out of the discovered control tree.
        vec![
            self.make_control(
                revision,
                focused,
                ControlSpec {
                    control_id: "ctrl-title",
                    author_name: "page-title",
                    accessible_name: Some("Validation App"),
                    role: ControlRole::Heading,
                    declared_role: ControlRole::Heading,
                    supported_actions: Vec::new(),
                    accessibility_bounds: Fact::Measured(title_bounds),
                    hit_bounds: Fact::Measured(title_bounds),
                    redacted_value: false,
                },
            ),
            self.make_control(
                revision,
                focused,
                ControlSpec {
                    control_id: "ctrl-fix-issues",
                    author_name: FIX_ISSUES_CONTROL,
                    accessible_name: Some("Fix issues"),
                    role: ControlRole::Button,
                    declared_role: ControlRole::Button,
                    supported_actions: vec![ControlAction::Click, ControlAction::Activate],
                    accessibility_bounds: Fact::Measured(fix_accessibility_bounds),
                    hit_bounds: Fact::Measured(fix_hit_bounds),
                    redacted_value: false,
                },
            ),
            self.make_control(
                revision,
                focused,
                ControlSpec {
                    control_id: "ctrl-api-secret",
                    author_name: SECRET_INPUT_CONTROL,
                    accessible_name: Some("API token"),
                    role: ControlRole::TextInput,
                    declared_role: ControlRole::TextInput,
                    supported_actions: vec![ControlAction::Click, ControlAction::TypeText],
                    accessibility_bounds: Fact::Measured(secret_bounds),
                    hit_bounds: Fact::Measured(secret_bounds),
                    redacted_value: true,
                },
            ),
            self.make_control(
                revision,
                focused,
                ControlSpec {
                    control_id: "ctrl-status-badge",
                    author_name: MISMATCH_CONTROL,
                    accessible_name: None,
                    role: ControlRole::Text,
                    declared_role: ControlRole::Button,
                    supported_actions: Vec::new(),
                    accessibility_bounds: Fact::Measured(badge_bounds),
                    hit_bounds: Fact::Unknown(Unavailable::HitBoundsNotReported),
                    redacted_value: false,
                },
            ),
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
        view_state: BackendViewState,
        target: String,
        revision: ViewRevision,
    ) -> Snapshot {
        let document = Some(format!("validation-rev-{revision}"));
        match view_state {
            BackendViewState::Failing => Snapshot {
                version: SNAPSHOT_VERSION,
                surface: "browser".to_owned(),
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
            BackendViewState::EditedClear => Snapshot {
                version: SNAPSHOT_VERSION,
                surface: "browser".to_owned(),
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
            BackendViewState::MissingEvidence => Snapshot {
                version: SNAPSHOT_VERSION,
                surface: "gpui".to_owned(),
                target,
                document,
                body_copy: Some(BodyCopy {
                    text: CLEAN_PROSE.to_owned(),
                    separator_count: 0,
                    separator_limits: vec![SeparatorLimit::ListItems],
                    truncated_reason: None,
                }),
                notes: vec![format!(
                    "Unavailable({:?}): surface omits numbered heading levels.",
                    Unavailable::HeadingLevelsNotReported
                )],
                ..Snapshot::default()
            },
        }
    }
}

impl InspectionBackend for SessionBackend {
    fn capabilities(&self) -> impl Future<Output = Result<Capabilities, DriverError>> + Send {
        let allow_foreground_activation = self.host.allow_foreground_activation;
        core::future::ready(Ok(Capabilities {
            protocol_version: PROTOCOL_VERSION,
            source: WindowSource::Web,
            supported_actions: vec![
                ControlAction::Click,
                ControlAction::Activate,
                ControlAction::TypeText,
            ],
            supported_observations: vec![EvidenceFamily::TextAndOrder, EvidenceFamily::Geometry],
            supports_foreground_activation: allow_foreground_activation,
            supports_hit_bounds: true,
            supports_focus_order: true,
            platform_notes: vec!["Deterministic specification driver host.".to_owned()],
        }))
    }

    fn discover(
        &self,
        scope: Scope,
    ) -> impl Future<Output = Result<ControlTree, DriverError>> + Send {
        if scope.window_name != self.host.window_name {
            return core::future::ready(Err(DriverError::TargetNotFound));
        }

        let guard = self
            .host
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let revision = guard.revision;
        let nodes = self.build_controls(revision, guard.focused_control.as_deref());
        drop(guard);

        let focus_order = nodes
            .iter()
            .filter(|node| !node.supported_actions.is_empty())
            .map(|node| node.handle.clone())
            .collect();

        core::future::ready(Ok(ControlTree {
            session_id: self.session_id.clone(),
            window_name: scope.window_name,
            view_revision: revision,
            coordinates: CoordinateSpace::CssPixels,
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

        let mut guard = self
            .host
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let change_note = if target_name == FIX_ISSUES_CONTROL {
            guard.view_state = BackendViewState::EditedClear;
            "transitioned validation view to edited-clear"
        } else {
            "delivered isolated control action"
        };
        if !action.preserve_foreground {
            guard.foreground_window.clone_from(&self.host.window_name);
        }
        guard.revision = guard.revision.next();
        let revision = guard.revision;
        drop(guard);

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
        if request.window_name != self.host.window_name {
            return core::future::ready(Err(DriverError::TargetNotFound));
        }

        let guard = self
            .host
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let view_state = guard.view_state;
        let revision = guard.revision;
        drop(guard);

        core::future::ready(Ok(Self::build_snapshot(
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

fn resolve_activation_state(build_enabled: bool, args: &[String]) -> ActivationOutcome {
    let launch_enabled = has_inspection_driver_flag(args);
    let launch_result = resolve_inspection_launch_with_build(build_enabled, launch_enabled);
    let open_channel_count =
        usize::from(matches!(launch_result, Ok(InspectionLaunchState::Active)));
    ActivationOutcome {
        launch_result,
        open_channel_count,
        listener_count: 0,
    }
}

struct InProcessHandle {
    handler: Arc<SharedInspectionHandler<SessionBackend>>,
    session: Option<InProcessSession>,
    runner_thread: Option<JoinHandle<()>>,
}

impl InProcessHandle {
    fn spawn(session_id: SessionId, host: Arc<SharedHost>) -> Self {
        let handler = Arc::new(SharedInspectionHandler::new(
            session_id.clone(),
            DriverLimits::default(),
            SessionBackend::new(session_id, host),
        ));
        let (session, runner) = in_process_session(Arc::clone(&handler));
        let runner_thread = thread::spawn(move || {
            futures_lite::future::block_on(runner.run());
        });
        Self {
            handler,
            session: Some(session),
            runner_thread: Some(runner_thread),
        }
    }

    async fn close_and_join(&mut self) -> Result<(), DriverError> {
        let result = match self.session.take() {
            Some(session) => session.close().await,
            None => Err(DriverError::Disconnected),
        };
        if let Some(handle) = self.runner_thread.take() {
            let _ = handle.join();
        }
        result
    }
}

/// Protocol driver that executes requests over [`InProcessSession`].
#[derive(Default)]
pub(crate) struct InProcessDriver {
    host: Option<Arc<SharedHost>>,
    primary: Option<InProcessHandle>,
    secondary: Option<InProcessHandle>,
}

impl InProcessDriver {
    fn host_metrics(&self) -> (usize, Option<String>, String, (i32, i32)) {
        self.host.as_ref().map_or_else(
            || {
                (
                    0,
                    None,
                    INITIAL_FOREGROUND_WINDOW.to_owned(),
                    INITIAL_POINTER_POSITION,
                )
            },
            |host| host.snapshot_host_metrics(),
        )
    }

    async fn run_action_on(
        handle_slot: Option<&InProcessHandle>,
        host: Option<&Arc<SharedHost>>,
        action: TargetedAction,
    ) -> ActionOutcome {
        let result = match handle_slot.and_then(|slot| slot.session.as_ref()) {
            Some(session) => session.perform(action).await,
            None => Err(DriverError::Disconnected),
        };
        let (focus_change_count, _, foreground_window, system_pointer_position) = host.map_or_else(
            || {
                (
                    0,
                    None,
                    INITIAL_FOREGROUND_WINDOW.to_owned(),
                    INITIAL_POINTER_POSITION,
                )
            },
            |shared| shared.snapshot_host_metrics(),
        );
        ActionOutcome {
            result,
            focus_change_count,
            foreground_window,
            system_pointer_position,
        }
    }
}

impl InspectionDriverProtocol for InProcessDriver {
    fn resolve_launch(
        &mut self,
        build_enabled: bool,
        args: &[String],
    ) -> impl Future<Output = ActivationOutcome> + Send {
        core::future::ready(resolve_activation_state(build_enabled, args))
    }

    async fn open_session(
        &mut self,
        session_id: &str,
        window_name: &str,
        preset: ViewPreset,
        allow_foreground_activation: bool,
        unrelated_secret: &str,
    ) -> Result<Capabilities, DriverError> {
        self.finish().await;
        let host = Arc::new(SharedHost::new(
            window_name,
            preset,
            allow_foreground_activation,
            unrelated_secret,
        ));
        let handle = InProcessHandle::spawn(SessionId::new(session_id), Arc::clone(&host));
        let capabilities = match handle.session.as_ref() {
            Some(session) => session.capabilities().await?,
            None => return Err(DriverError::Disconnected),
        };
        self.host = Some(host);
        self.primary = Some(handle);
        Ok(capabilities)
    }

    async fn open_second_session(&mut self, session_id: &str) -> Result<Capabilities, DriverError> {
        let Some(host) = self.host.as_ref().map(Arc::clone) else {
            return Err(DriverError::Disconnected);
        };
        let handle = InProcessHandle::spawn(SessionId::new(session_id), host);
        let capabilities = match handle.session.as_ref() {
            Some(session) => session.capabilities().await?,
            None => return Err(DriverError::Disconnected),
        };
        self.secondary = Some(handle);
        Ok(capabilities)
    }

    async fn discover_controls(
        &mut self,
        window_name: &str,
    ) -> Result<DiscoveryObservation, DriverError> {
        let session = self
            .primary
            .as_ref()
            .and_then(|slot| slot.session.as_ref())
            .ok_or(DriverError::Disconnected)?;
        let tree = session.discover(Scope::window(window_name)).await?;
        let (focus_change_count, focused_control, foreground_window, system_pointer_position) =
            self.host_metrics();
        Ok(DiscoveryObservation {
            tree,
            focus_change_count,
            focused_control,
            foreground_window,
            system_pointer_position,
        })
    }

    async fn perform_named_action(
        &mut self,
        window_name: &str,
        author_name: &str,
        input: ActionInput,
        preserve_foreground: bool,
    ) -> ActionOutcome {
        let action = TargetedAction {
            target: ActionTarget::Named {
                window_name: window_name.to_owned(),
                author_name: author_name.to_owned(),
            },
            action: input,
            preserve_foreground,
        };
        Self::run_action_on(self.primary.as_ref(), self.host.as_ref(), action).await
    }

    async fn perform_handle_action(
        &mut self,
        handle: ControlHandle,
        input: ActionInput,
        preserve_foreground: bool,
    ) -> ActionOutcome {
        let action = TargetedAction {
            target: ActionTarget::Handle { handle },
            action: input,
            preserve_foreground,
        };
        Self::run_action_on(self.primary.as_ref(), self.host.as_ref(), action).await
    }

    async fn perform_handle_action_on_second_session(
        &mut self,
        handle: ControlHandle,
        input: ActionInput,
        preserve_foreground: bool,
    ) -> ActionOutcome {
        let action = TargetedAction {
            target: ActionTarget::Handle { handle },
            action: input,
            preserve_foreground,
        };
        Self::run_action_on(self.secondary.as_ref(), self.host.as_ref(), action).await
    }

    async fn observe_view(&mut self, window_name: &str) -> Result<Snapshot, DriverError> {
        let session = self
            .primary
            .as_ref()
            .and_then(|slot| slot.session.as_ref())
            .ok_or(DriverError::Disconnected)?;
        session.observe(observe_text_request(window_name)).await
    }

    async fn close_active_session(&mut self) -> SessionCloseOutcome {
        let Some(mut primary) = self.primary.take() else {
            return SessionCloseOutcome {
                close_result: Err(DriverError::Disconnected),
                post_close_capabilities: Err(DriverError::Disconnected),
                disconnect_count: 0,
            };
        };
        let close_result = primary.close_and_join().await;
        let post_close_capabilities = primary.handler.capabilities().await;
        let disconnect_count = primary.handler.backend().disconnect_count();
        SessionCloseOutcome {
            close_result,
            post_close_capabilities,
            disconnect_count,
        }
    }

    async fn finish(&mut self) {
        if let Some(mut primary) = self.primary.take() {
            let _ = primary.close_and_join().await;
        }
        if let Some(mut secondary) = self.secondary.take() {
            let _ = secondary.close_and_join().await;
        }
        self.host = None;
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

struct NdjsonHandle {
    handler: Arc<SharedInspectionHandler<SessionBackend>>,
    session: Option<ExternalTransportSession<BufReader<PipeReader>, PipeWriter>>,
    server_thread: Option<JoinHandle<Result<(), DriverError>>>,
}

impl NdjsonHandle {
    fn spawn(session_id: SessionId, host: Arc<SharedHost>) -> Self {
        let handler = Arc::new(SharedInspectionHandler::new(
            session_id.clone(),
            DriverLimits::default(),
            SessionBackend::new(session_id, host),
        ));
        let (c2s_reader, c2s_writer) = memory_pipe();
        let (s2c_reader, s2c_writer) = memory_pipe();
        let server_handler = Arc::clone(&handler);
        let server_thread = thread::spawn(move || {
            futures_lite::future::block_on(serve_ndjson_session(
                server_handler,
                BufReader::new(c2s_reader),
                s2c_writer,
            ))
        });
        let session = ExternalTransportSession::new(
            BufReader::new(s2c_reader),
            c2s_writer,
            DriverLimits::default(),
        );
        Self {
            handler,
            session: Some(session),
            server_thread: Some(server_thread),
        }
    }

    async fn close_and_join(&mut self) -> Result<(), DriverError> {
        let close_result = match self.session.take() {
            Some(session) => session.close().await,
            None => Err(DriverError::Disconnected),
        };
        if let Some(handle) = self.server_thread.take() {
            match handle.join() {
                Ok(Ok(())) => {}
                Ok(Err(server_err)) => return Err(server_err),
                Err(_) => {
                    return Err(DriverError::Transport(
                        "external transport server thread panicked".to_owned(),
                    ));
                }
            }
        }
        close_result
    }
}

/// Protocol driver that executes requests over [`ExternalTransportSession`] NDJSON.
#[derive(Default)]
pub(crate) struct ExternalNdjsonDriver {
    host: Option<Arc<SharedHost>>,
    primary: Option<NdjsonHandle>,
    secondary: Option<NdjsonHandle>,
}

impl ExternalNdjsonDriver {
    fn host_metrics(&self) -> (usize, Option<String>, String, (i32, i32)) {
        self.host.as_ref().map_or_else(
            || {
                (
                    0,
                    None,
                    INITIAL_FOREGROUND_WINDOW.to_owned(),
                    INITIAL_POINTER_POSITION,
                )
            },
            |host| host.snapshot_host_metrics(),
        )
    }

    async fn run_action_on(
        handle_slot: Option<&NdjsonHandle>,
        host: Option<&Arc<SharedHost>>,
        action: TargetedAction,
    ) -> ActionOutcome {
        let result = match handle_slot.and_then(|slot| slot.session.as_ref()) {
            Some(session) => session.perform(action).await,
            None => Err(DriverError::Disconnected),
        };
        let (focus_change_count, _, foreground_window, system_pointer_position) = host.map_or_else(
            || {
                (
                    0,
                    None,
                    INITIAL_FOREGROUND_WINDOW.to_owned(),
                    INITIAL_POINTER_POSITION,
                )
            },
            |shared| shared.snapshot_host_metrics(),
        );
        ActionOutcome {
            result,
            focus_change_count,
            foreground_window,
            system_pointer_position,
        }
    }
}

impl InspectionDriverProtocol for ExternalNdjsonDriver {
    fn resolve_launch(
        &mut self,
        build_enabled: bool,
        args: &[String],
    ) -> impl Future<Output = ActivationOutcome> + Send {
        core::future::ready(resolve_activation_state(build_enabled, args))
    }

    async fn open_session(
        &mut self,
        session_id: &str,
        window_name: &str,
        preset: ViewPreset,
        allow_foreground_activation: bool,
        unrelated_secret: &str,
    ) -> Result<Capabilities, DriverError> {
        self.finish().await;
        let host = Arc::new(SharedHost::new(
            window_name,
            preset,
            allow_foreground_activation,
            unrelated_secret,
        ));
        let handle = NdjsonHandle::spawn(SessionId::new(session_id), Arc::clone(&host));
        let capabilities = match handle.session.as_ref() {
            Some(session) => session.capabilities().await?,
            None => return Err(DriverError::Disconnected),
        };
        self.host = Some(host);
        self.primary = Some(handle);
        Ok(capabilities)
    }

    async fn open_second_session(&mut self, session_id: &str) -> Result<Capabilities, DriverError> {
        let Some(host) = self.host.as_ref().map(Arc::clone) else {
            return Err(DriverError::Disconnected);
        };
        let handle = NdjsonHandle::spawn(SessionId::new(session_id), host);
        let capabilities = match handle.session.as_ref() {
            Some(session) => session.capabilities().await?,
            None => return Err(DriverError::Disconnected),
        };
        self.secondary = Some(handle);
        Ok(capabilities)
    }

    async fn discover_controls(
        &mut self,
        window_name: &str,
    ) -> Result<DiscoveryObservation, DriverError> {
        let session = self
            .primary
            .as_ref()
            .and_then(|slot| slot.session.as_ref())
            .ok_or(DriverError::Disconnected)?;
        let tree = session.discover(Scope::window(window_name)).await?;
        let (focus_change_count, focused_control, foreground_window, system_pointer_position) =
            self.host_metrics();
        Ok(DiscoveryObservation {
            tree,
            focus_change_count,
            focused_control,
            foreground_window,
            system_pointer_position,
        })
    }

    async fn perform_named_action(
        &mut self,
        window_name: &str,
        author_name: &str,
        input: ActionInput,
        preserve_foreground: bool,
    ) -> ActionOutcome {
        let action = TargetedAction {
            target: ActionTarget::Named {
                window_name: window_name.to_owned(),
                author_name: author_name.to_owned(),
            },
            action: input,
            preserve_foreground,
        };
        Self::run_action_on(self.primary.as_ref(), self.host.as_ref(), action).await
    }

    async fn perform_handle_action(
        &mut self,
        handle: ControlHandle,
        input: ActionInput,
        preserve_foreground: bool,
    ) -> ActionOutcome {
        let action = TargetedAction {
            target: ActionTarget::Handle { handle },
            action: input,
            preserve_foreground,
        };
        Self::run_action_on(self.primary.as_ref(), self.host.as_ref(), action).await
    }

    async fn perform_handle_action_on_second_session(
        &mut self,
        handle: ControlHandle,
        input: ActionInput,
        preserve_foreground: bool,
    ) -> ActionOutcome {
        let action = TargetedAction {
            target: ActionTarget::Handle { handle },
            action: input,
            preserve_foreground,
        };
        Self::run_action_on(self.secondary.as_ref(), self.host.as_ref(), action).await
    }

    async fn observe_view(&mut self, window_name: &str) -> Result<Snapshot, DriverError> {
        let session = self
            .primary
            .as_ref()
            .and_then(|slot| slot.session.as_ref())
            .ok_or(DriverError::Disconnected)?;
        session.observe(observe_text_request(window_name)).await
    }

    async fn close_active_session(&mut self) -> SessionCloseOutcome {
        let Some(mut primary) = self.primary.take() else {
            return SessionCloseOutcome {
                close_result: Err(DriverError::Disconnected),
                post_close_capabilities: Err(DriverError::Disconnected),
                disconnect_count: 0,
            };
        };
        let close_result = primary.close_and_join().await;
        let post_close_capabilities = primary.handler.capabilities().await;
        let disconnect_count = primary.handler.backend().disconnect_count();
        SessionCloseOutcome {
            close_result,
            post_close_capabilities,
            disconnect_count,
        }
    }

    async fn finish(&mut self) {
        if let Some(mut primary) = self.primary.take() {
            let _ = primary.close_and_join().await;
        }
        if let Some(mut secondary) = self.secondary.take() {
            let _ = secondary.close_and_join().await;
        }
        self.host = None;
    }
}

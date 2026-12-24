//! Integration tests for the shared inspection handler, bounded channel, and private transport.

use core::future::Future;
use std::io::{self, BufReader, Read, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

use foundation_inspect::shared::{Heading, Snapshot, SNAPSHOT_VERSION};
use foundation_inspect::window::{Bounds, CoordinateSpace, Fact, WindowSource};
use foundation_ui::inspection::{
    in_process_session, serve_ndjson_session, ActionInput, ActionReceipt, ActionTarget,
    Capabilities, ControlAction, ControlHandle, ControlNode, ControlRole, ControlState,
    ControlTree, DriverError, DriverLimits, EvidenceFamily, ExternalTransportSession,
    InspectionBackend, InspectionSession, ObservationRequest, Scope, SessionId,
    SharedInspectionHandler, TargetedAction, ViewRevision, PROTOCOL_VERSION,
};

#[derive(Clone)]
struct MockControl {
    id: String,
    author_name: String,
    accessible_name: Option<String>,
    role: ControlRole,
    enabled: bool,
    hidden: bool,
    actions: Vec<ControlAction>,
}

struct MockState {
    revision: ViewRevision,
    controls: Vec<MockControl>,
    click_count: u32,
}

struct MockBackend {
    session_id: SessionId,
    supports_foreground_activation: bool,
    state: Mutex<MockState>,
    disconnect_calls: AtomicUsize,
}

impl MockBackend {
    fn new(session_id: &str, supports_foreground_activation: bool) -> Self {
        Self {
            session_id: SessionId::new(session_id),
            supports_foreground_activation,
            state: Mutex::new(MockState {
                revision: ViewRevision::new(1),
                controls: vec![
                    MockControl {
                        id: "ctrl-import".to_owned(),
                        author_name: "import-button".to_owned(),
                        accessible_name: Some("Import".to_owned()),
                        role: ControlRole::Button,
                        enabled: true,
                        hidden: false,
                        actions: vec![ControlAction::Click, ControlAction::Activate],
                    },
                    MockControl {
                        id: "ctrl-disabled".to_owned(),
                        author_name: "disabled-button".to_owned(),
                        accessible_name: Some("Disabled".to_owned()),
                        role: ControlRole::Button,
                        enabled: false,
                        hidden: false,
                        actions: vec![ControlAction::Click],
                    },
                    MockControl {
                        id: "ctrl-hidden".to_owned(),
                        author_name: "hidden-button".to_owned(),
                        accessible_name: Some("Hidden".to_owned()),
                        role: ControlRole::Button,
                        enabled: true,
                        hidden: true,
                        actions: vec![ControlAction::Click],
                    },
                    MockControl {
                        id: "ctrl-dup-1".to_owned(),
                        author_name: "duplicate-item".to_owned(),
                        accessible_name: Some("Duplicate A".to_owned()),
                        role: ControlRole::ListItem,
                        enabled: true,
                        hidden: false,
                        actions: vec![ControlAction::Click],
                    },
                    MockControl {
                        id: "ctrl-dup-2".to_owned(),
                        author_name: "duplicate-item".to_owned(),
                        accessible_name: Some("Duplicate B".to_owned()),
                        role: ControlRole::ListItem,
                        enabled: true,
                        hidden: false,
                        actions: vec![ControlAction::Click],
                    },
                ],
                click_count: 0,
            }),
            disconnect_calls: AtomicUsize::new(0),
        }
    }

    fn disconnect_count(&self) -> usize {
        self.disconnect_calls.load(Ordering::Acquire)
    }
}

impl InspectionBackend for MockBackend {
    fn capabilities(&self) -> impl Future<Output = Result<Capabilities, DriverError>> + Send {
        core::future::ready(Ok(Capabilities {
            protocol_version: PROTOCOL_VERSION,
            source: WindowSource::Gpui,
            supported_actions: vec![
                ControlAction::Click,
                ControlAction::Focus,
                ControlAction::Activate,
            ],
            supported_observations: vec![EvidenceFamily::TextAndOrder, EvidenceFamily::Geometry],
            supports_foreground_activation: self.supports_foreground_activation,
            supports_hit_bounds: true,
            supports_focus_order: true,
            platform_notes: vec!["mock-host".to_owned()],
        }))
    }

    fn discover(
        &self,
        scope: Scope,
    ) -> impl Future<Output = Result<ControlTree, DriverError>> + Send {
        let state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let bounds = Bounds {
            x: 10.0,
            y: 20.0,
            width: 120.0,
            height: 36.0,
        };
        let nodes: Vec<ControlNode> = state
            .controls
            .iter()
            .filter(|control| scope.include_hidden || !control.hidden)
            .map(|control| ControlNode {
                handle: ControlHandle::new(
                    self.session_id.clone(),
                    scope.window_name.clone(),
                    state.revision,
                    control.id.clone(),
                ),
                parent: None,
                author_name: Some(control.author_name.clone()),
                accessible_name: control.accessible_name.clone(),
                role: control.role.clone(),
                declared_role: Some(control.role.clone()),
                supported_actions: control.actions.clone(),
                state: ControlState::default().with_enabled(control.enabled),
                accessibility_bounds: Fact::Measured(bounds),
                hit_bounds: Fact::Measured(bounds),
                redacted_value: false,
            })
            .collect();
        let focus_order = nodes.iter().map(|node| node.handle.clone()).collect();
        let revision = state.revision;
        drop(state);
        core::future::ready(Ok(ControlTree {
            session_id: self.session_id.clone(),
            window_name: scope.window_name,
            view_revision: revision,
            coordinates: CoordinateSpace::WindowPoints,
            scale_factor: 2.0,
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
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.click_count += 1;
        state.revision = state.revision.next();
        let click_count = state.click_count;
        let revision = state.revision;
        drop(state);
        core::future::ready(Ok(ActionReceipt {
            requested_action: action.action.kind(),
            resolved_target: resolved_target.handle.clone(),
            delivered_event_count: 1,
            observed_change: Some(format!("clicks={click_count}")),
            view_revision: revision,
            foreground_preserved: action.preserve_foreground,
        }))
    }

    fn observe(
        &self,
        request: ObservationRequest,
    ) -> impl Future<Output = Result<Snapshot, DriverError>> + Send {
        let state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let revision = state.revision;
        let click_count = state.click_count;
        drop(state);
        core::future::ready(Ok(Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "gpui".to_owned(),
            target: request.window_name,
            document: Some(format!("rev-{revision}")),
            headings: Some(vec![Heading {
                identity: "heading-main".to_owned(),
                level: 1,
                text: format!("Gallery ({click_count})"),
                footer: None,
                source_offset: None,
                line: None,
            }]),
            body_copy: None,
            containers: None,
            typography: None,
            geometry: None,
            notes: Vec::new(),
        }))
    }

    fn on_disconnect(&self) -> impl Future<Output = ()> + Send {
        self.disconnect_calls.fetch_add(1, Ordering::AcqRel);
        core::future::ready(())
    }
}

struct PipeBuffer {
    bytes: std::collections::VecDeque<u8>,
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
            bytes: std::collections::VecDeque::new(),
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

#[derive(Debug, PartialEq)]
struct RejectionErrors {
    session_mismatch: DriverError,
    missing: DriverError,
    ambiguous: DriverError,
    disabled: DriverError,
    hidden: DriverError,
    foreground_denied: DriverError,
    unsupported_action: DriverError,
    unsupported_observation: DriverError,
}

#[derive(Debug, PartialEq)]
struct ScenarioOutput {
    capabilities: Capabilities,
    initial_tree: ControlTree,
    receipt: ActionReceipt,
    snapshot: Snapshot,
    stale_error: DriverError,
    rejections: RejectionErrors,
}

fn named_click(author_name: &str) -> TargetedAction {
    TargetedAction {
        target: ActionTarget::Named {
            window_name: "gallery".to_owned(),
            author_name: author_name.to_owned(),
        },
        action: ActionInput::Click,
        preserve_foreground: true,
    }
}

async fn collect_rejection_errors<S: InspectionSession>(
    session: &S,
    import_handle: &ControlHandle,
    initial_revision: ViewRevision,
) -> RejectionErrors {
    let session_mismatch = session
        .perform(TargetedAction {
            target: ActionTarget::Handle {
                handle: ControlHandle::new(
                    SessionId::new("other-session"),
                    "gallery",
                    initial_revision,
                    "ctrl-import",
                ),
            },
            action: ActionInput::Click,
            preserve_foreground: true,
        })
        .await
        .expect_err("foreign session handle must fail");

    let missing = session
        .perform(named_click("does-not-exist"))
        .await
        .expect_err("missing control must fail");
    let ambiguous = session
        .perform(named_click("duplicate-item"))
        .await
        .expect_err("duplicate control must fail");
    let disabled = session
        .perform(named_click("disabled-button"))
        .await
        .expect_err("disabled control must fail");
    let hidden = session
        .perform(named_click("hidden-button"))
        .await
        .expect_err("hidden control must fail");

    let foreground_denied = session
        .perform(TargetedAction {
            target: ActionTarget::Handle {
                handle: import_handle.clone(),
            },
            action: ActionInput::Click,
            preserve_foreground: false,
        })
        .await
        .expect_err("foreground activation must be denied");

    let unsupported_action = session
        .perform(TargetedAction {
            target: ActionTarget::Handle {
                handle: import_handle.clone(),
            },
            action: ActionInput::Drag {
                delta_x: 10.0,
                delta_y: 0.0,
            },
            preserve_foreground: true,
        })
        .await
        .expect_err("unsupported action must fail");

    let unsupported_observation = session
        .observe(ObservationRequest {
            window_name: "gallery".to_owned(),
            rule_ids: vec!["contrast".to_owned()],
            evidence_families: vec![EvidenceFamily::Paint],
            capture_scope: None,
            limits: DriverLimits::default(),
            include_accessibility_tree: false,
        })
        .await
        .expect_err("unsupported observation family must fail");

    RejectionErrors {
        session_mismatch,
        missing,
        ambiguous,
        disabled,
        hidden,
        foreground_denied,
        unsupported_action,
        unsupported_observation,
    }
}

async fn run_shared_scenario<S: InspectionSession>(session: S) -> ScenarioOutput {
    let capabilities = session
        .capabilities()
        .await
        .expect("capabilities should succeed");
    let initial_tree = session
        .discover(Scope::window("gallery"))
        .await
        .expect("discover should succeed");
    let import_handle = initial_tree
        .nodes
        .iter()
        .find(|node| node.author_name.as_deref() == Some("import-button"))
        .expect("import-button should be discovered")
        .handle
        .clone();

    let rejections =
        collect_rejection_errors(&session, &import_handle, initial_tree.view_revision).await;

    let receipt = session
        .perform(TargetedAction {
            target: ActionTarget::Named {
                window_name: "gallery".to_owned(),
                author_name: "import-button".to_owned(),
            },
            action: ActionInput::Click,
            preserve_foreground: true,
        })
        .await
        .expect("named click should succeed");

    let stale_error = session
        .perform(TargetedAction {
            target: ActionTarget::Handle {
                handle: import_handle,
            },
            action: ActionInput::Click,
            preserve_foreground: true,
        })
        .await
        .expect_err("old view revision handle must fail as stale");

    let snapshot = session
        .observe(ObservationRequest {
            window_name: "gallery".to_owned(),
            rule_ids: vec!["heading-order".to_owned()],
            evidence_families: vec![EvidenceFamily::TextAndOrder],
            capture_scope: None,
            limits: DriverLimits::default(),
            include_accessibility_tree: false,
        })
        .await
        .expect("observe should succeed");

    session.close().await.expect("close should succeed");

    ScenarioOutput {
        capabilities,
        initial_tree,
        receipt,
        snapshot,
        stale_error,
        rejections,
    }
}

#[test]
fn in_process_and_external_transport_produce_identical_results() {
    let in_process_handler = Arc::new(SharedInspectionHandler::new(
        SessionId::new("session-shared"),
        DriverLimits::default(),
        MockBackend::new("session-shared", false),
    ));
    let (in_process_client, runner) = in_process_session(Arc::clone(&in_process_handler));
    let runner_thread = thread::spawn(move || {
        futures_lite::future::block_on(runner.run());
    });
    let in_process_output = futures_lite::future::block_on(run_shared_scenario(in_process_client));
    runner_thread
        .join()
        .expect("in-process runner thread should finish cleanly");

    let external_handler = Arc::new(SharedInspectionHandler::new(
        SessionId::new("session-shared"),
        DriverLimits::default(),
        MockBackend::new("session-shared", false),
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
    let external_output = futures_lite::future::block_on(run_shared_scenario(external_client));
    server_thread
        .join()
        .expect("external server thread should finish cleanly")
        .expect("external server should close without error");

    assert_eq!(in_process_output, external_output);
    assert_eq!(
        in_process_output.rejections.session_mismatch,
        DriverError::SessionMismatch
    );
    assert_eq!(in_process_output.stale_error, DriverError::StaleHandle);
    assert_eq!(
        in_process_output.rejections.missing,
        DriverError::TargetNotFound
    );
    assert_eq!(
        in_process_output.rejections.ambiguous,
        DriverError::AmbiguousTarget
    );
    assert_eq!(
        in_process_output.rejections.disabled,
        DriverError::TargetDisabled
    );
    assert_eq!(
        in_process_output.rejections.hidden,
        DriverError::TargetHidden
    );
    assert_eq!(
        in_process_output.rejections.foreground_denied,
        DriverError::ForegroundActivationDenied
    );
    assert_eq!(
        in_process_output.rejections.unsupported_action,
        DriverError::UnsupportedCapability
    );
    assert_eq!(
        in_process_output.rejections.unsupported_observation,
        DriverError::UnsupportedCapability
    );
    assert_eq!(in_process_handler.backend().disconnect_count(), 1);
    assert_eq!(external_handler.backend().disconnect_count(), 1);
}

#[test]
fn dropping_in_process_client_triggers_disconnect_cleanup_once() {
    let handler = Arc::new(SharedInspectionHandler::new(
        SessionId::new("session-drop"),
        DriverLimits::default(),
        MockBackend::new("session-drop", false),
    ));
    let (client, runner) = in_process_session(Arc::clone(&handler));
    let runner_thread = thread::spawn(move || {
        futures_lite::future::block_on(runner.run());
    });

    let caps = futures_lite::future::block_on(client.capabilities())
        .expect("capabilities before drop should succeed");
    assert_eq!(caps.protocol_version, PROTOCOL_VERSION);
    drop(client);

    runner_thread
        .join()
        .expect("runner should exit when client drops");
    assert!(handler.is_disconnected());
    assert_eq!(handler.backend().disconnect_count(), 1);
}

#[test]
fn external_transport_eof_triggers_disconnect_cleanup_once() {
    let handler = Arc::new(SharedInspectionHandler::new(
        SessionId::new("session-eof"),
        DriverLimits::default(),
        MockBackend::new("session-eof", false),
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

    let client = ExternalTransportSession::new(
        BufReader::new(s2c_reader),
        c2s_writer,
        DriverLimits::default(),
    );
    let caps = futures_lite::future::block_on(client.capabilities())
        .expect("capabilities before disconnect should succeed");
    assert_eq!(caps.protocol_version, PROTOCOL_VERSION);
    drop(client);

    server_thread
        .join()
        .expect("server thread should finish on EOF")
        .expect("EOF should end session cleanly");
    assert!(handler.is_disconnected());
    assert_eq!(handler.backend().disconnect_count(), 1);
}

#[test]
fn handler_enforces_queue_node_and_snapshot_limits() {
    let node_limited = SharedInspectionHandler::new(
        SessionId::new("session-limits"),
        DriverLimits::default().with_max_control_nodes(1),
        MockBackend::new("session-limits", false),
    );
    let node_error =
        futures_lite::future::block_on(node_limited.discover(Scope::window("gallery")))
            .expect_err("discover exceeding max_control_nodes must fail");
    assert_eq!(node_error, DriverError::LimitExceeded);

    let snapshot_limited = SharedInspectionHandler::new(
        SessionId::new("session-limits"),
        DriverLimits::default().with_max_snapshot_bytes(16),
        MockBackend::new("session-limits", false),
    );
    let snapshot_error =
        futures_lite::future::block_on(snapshot_limited.observe(ObservationRequest {
            window_name: "gallery".to_owned(),
            rule_ids: Vec::new(),
            evidence_families: vec![EvidenceFamily::TextAndOrder],
            capture_scope: None,
            limits: DriverLimits::default(),
            include_accessibility_tree: false,
        }))
        .expect_err("observe exceeding max_snapshot_bytes must fail");
    assert_eq!(snapshot_error, DriverError::LimitExceeded);

    let queue_limited = Arc::new(SharedInspectionHandler::new(
        SessionId::new("session-queue"),
        DriverLimits::default().with_max_queue_depth(0),
        MockBackend::new("session-queue", false),
    ));
    let (client, _runner) = in_process_session(queue_limited);
    let queue_error = futures_lite::future::block_on(client.capabilities())
        .expect_err("zero-capacity queue must reject send with LimitExceeded");
    assert_eq!(queue_error, DriverError::LimitExceeded);
}

#[cfg(unix)]
#[test]
fn unix_domain_socket_pair_runs_shared_scenario() {
    use std::os::unix::net::UnixStream;

    use foundation_ui::inspection::{external_unix_session, serve_unix_session};

    let (client_stream, server_stream) =
        UnixStream::pair().expect("private unix socket pair should open");
    let handler = Arc::new(SharedInspectionHandler::new(
        SessionId::new("session-unix"),
        DriverLimits::default(),
        MockBackend::new("session-unix", false),
    ));
    let server_handler = Arc::clone(&handler);
    let server_thread = thread::spawn(move || {
        futures_lite::future::block_on(serve_unix_session(server_handler, server_stream))
    });

    let client = external_unix_session(client_stream, DriverLimits::default())
        .expect("unix client should open");
    let output = futures_lite::future::block_on(run_shared_scenario(client));
    server_thread
        .join()
        .expect("unix server thread should join")
        .expect("unix server should close cleanly");

    assert_eq!(output.receipt.view_revision, ViewRevision::new(2));
    assert_eq!(handler.backend().disconnect_count(), 1);
}

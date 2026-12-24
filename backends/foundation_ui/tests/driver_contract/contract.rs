use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use foundation_inspect::shared::{Snapshot, SNAPSHOT_VERSION};
use foundation_inspect::window::{
    Bounds, CaptureScope, CoordinateSpace, Fact, Unavailable, WindowSource,
};
use foundation_ui::inspection::{
    has_inspection_driver_flag, resolve_activation, ActionInput, ActionReceipt, ActionTarget,
    ActivationOutcome, Capabilities, ControlAction, ControlHandle, ControlNode, ControlRole,
    ControlState, ControlTree, DriverActivation, DriverError, DriverLimits, EvidenceFamily,
    InspectionSession, KeyModifier, ObservationRequest, Scope, SemanticMismatchKind, SessionId,
    TargetedAction, ViewRevision, INSPECTION_DRIVER_FLAG, PROTOCOL_VERSION,
};

fn sample_handle(session: &str, window: &str, revision: u64, control_id: &str) -> ControlHandle {
    ControlHandle::new(
        SessionId::new(session),
        window,
        ViewRevision::new(revision),
        control_id,
    )
}

fn sample_bounds(x: f64, y: f64, width: f64, height: f64) -> Bounds {
    Bounds {
        x,
        y,
        width,
        height,
    }
}

fn poll_ready<F: Future>(future: F) -> F::Output {
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    let pinned = pin!(future);
    match pinned.poll(&mut cx) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("mock future must resolve immediately"),
    }
}

#[test]
fn resolves_all_four_activation_matrix_rows() {
    assert_eq!(
        resolve_activation(false, false),
        Ok(ActivationOutcome::Disabled)
    );
    assert_eq!(
        resolve_activation(false, true),
        Err(DriverError::FeatureUnavailable)
    );
    assert_eq!(
        resolve_activation(true, false),
        Ok(ActivationOutcome::Disabled)
    );
    assert_eq!(
        resolve_activation(true, true),
        Ok(ActivationOutcome::Active)
    );

    assert_eq!(
        DriverActivation::new(true, true).resolve(),
        Ok(ActivationOutcome::Active)
    );
    assert_eq!(
        DriverActivation::new(false, true).resolve(),
        Err(DriverError::FeatureUnavailable)
    );
}

#[test]
fn detects_inspection_driver_launch_flag_before_separator() {
    assert!(!has_inspection_driver_flag(["app", "--verbose"]));
    assert!(has_inspection_driver_flag(["app", INSPECTION_DRIVER_FLAG]));
    assert!(!has_inspection_driver_flag([
        "app",
        "--inspection-driver=true"
    ]));
    assert!(!has_inspection_driver_flag([
        "app",
        "--",
        INSPECTION_DRIVER_FLAG
    ]));

    let enabled = DriverActivation::from_args(true, ["app", INSPECTION_DRIVER_FLAG]);
    assert_eq!(enabled.resolve(), Ok(ActivationOutcome::Active));

    let unavailable = DriverActivation::from_args(false, ["app", INSPECTION_DRIVER_FLAG]);
    assert_eq!(unavailable.resolve(), Err(DriverError::FeatureUnavailable));
}

#[test]
fn rejects_cross_session_and_stale_view_handles() {
    let session = SessionId::new("session-a");
    let other_session = SessionId::new("session-b");
    let current_revision = ViewRevision::new(3);
    let handle = sample_handle("session-a", "gallery", 3, "import-button");

    assert_eq!(
        handle.validate(&session, "gallery", current_revision),
        Ok(())
    );
    assert_eq!(
        handle.validate(&other_session, "gallery", current_revision),
        Err(DriverError::SessionMismatch)
    );
    assert_eq!(
        handle.validate(&session, "gallery", current_revision.next()),
        Err(DriverError::StaleHandle)
    );
    assert_eq!(
        handle.validate(&session, "settings", current_revision),
        Err(DriverError::StaleHandle)
    );
}

#[test]
fn detects_semantic_mismatches_and_preserves_redacted_values() {
    let session = SessionId::new("session-1");
    let revision = ViewRevision::new(2);
    let role_mismatch_handle = sample_handle("session-1", "main", 2, "save-btn");
    let missing_name_handle = sample_handle("session-1", "main", 2, "secret-input");

    let mut tree = ControlTree {
        session_id: session.clone(),
        window_name: "main".into(),
        view_revision: revision,
        coordinates: CoordinateSpace::WindowPoints,
        scale_factor: 2.0,
        nodes: vec![
            ControlNode {
                handle: role_mismatch_handle.clone(),
                parent: None,
                author_name: Some("save-action".into()),
                accessible_name: Some("Save".into()),
                role: ControlRole::Group,
                declared_role: Some(ControlRole::Button),
                supported_actions: vec![ControlAction::Click, ControlAction::Activate],
                state: ControlState::default()
                    .with_enabled(true)
                    .with_focused(false),
                accessibility_bounds: Fact::Measured(sample_bounds(10.0, 20.0, 80.0, 32.0)),
                hit_bounds: Fact::Measured(sample_bounds(10.0, 20.0, 80.0, 32.0)),
                redacted_value: false,
            },
            ControlNode {
                handle: missing_name_handle.clone(),
                parent: None,
                author_name: Some("password-field".into()),
                accessible_name: Some("   ".into()),
                role: ControlRole::TextInput,
                declared_role: Some(ControlRole::TextInput),
                supported_actions: vec![ControlAction::Focus, ControlAction::TypeText],
                state: ControlState::default().with_enabled(true),
                accessibility_bounds: Fact::Measured(sample_bounds(10.0, 64.0, 200.0, 32.0)),
                hit_bounds: Fact::Unknown(Unavailable::HitBoundsNotReported),
                redacted_value: true,
            },
        ],
        focus_order: vec![role_mismatch_handle.clone(), missing_name_handle.clone()],
        active_descendant: None,
        semantic_mismatches: Vec::new(),
    };

    tree.refresh_semantic_mismatches();
    assert_eq!(tree.semantic_mismatches.len(), 2);
    assert_eq!(
        tree.semantic_mismatches[0].kind,
        SemanticMismatchKind::RoleMismatch
    );
    assert_eq!(
        tree.semantic_mismatches[0].declared_role,
        Some(ControlRole::Button)
    );
    assert_eq!(
        tree.semantic_mismatches[0].computed_role,
        ControlRole::Group
    );
    assert_eq!(
        tree.semantic_mismatches[1].kind,
        SemanticMismatchKind::MissingAccessibleName
    );
    assert_eq!(tree.semantic_mismatches[1].handle, missing_name_handle);
    assert!(tree.nodes[1].redacted_value);

    assert_eq!(
        tree.resolve_target(&ActionTarget::Named {
            window_name: "main".into(),
            author_name: "save-action".into(),
        })
        .unwrap()
        .handle,
        role_mismatch_handle
    );

    let duplicate_node = tree.nodes[0].clone();
    tree.nodes.push(duplicate_node);
    assert_eq!(
        tree.resolve_target(&ActionTarget::Named {
            window_name: "main".into(),
            author_name: "save-action".into(),
        }),
        Err(DriverError::AmbiguousTarget)
    );
}

#[test]
fn configures_driver_limits_and_enforces_bounds() {
    let defaults = DriverLimits::default();
    assert_eq!(defaults.max_queue_depth, 64);
    assert_eq!(defaults.max_control_nodes, 4_096);
    assert_eq!(defaults.max_snapshot_bytes, 4 * 1024 * 1024);
    assert_eq!(defaults.request_timeout_ms, 10_000);
    assert_eq!(defaults.max_concurrent_observations, 4);

    let custom = DriverLimits::default()
        .with_max_queue_depth(16)
        .with_max_control_nodes(128)
        .with_max_snapshot_bytes(65_536)
        .with_request_timeout_ms(2_500)
        .with_max_concurrent_observations(2);

    assert_eq!(custom.max_queue_depth, 16);
    assert_eq!(custom.max_control_nodes, 128);
    assert_eq!(custom.max_snapshot_bytes, 65_536);
    assert_eq!(custom.request_timeout_ms, 2_500);
    assert_eq!(custom.max_concurrent_observations, 2);

    assert_eq!(custom.check_control_nodes(128), Ok(()));
    assert_eq!(
        custom.check_control_nodes(129),
        Err(DriverError::LimitExceeded)
    );
    assert_eq!(custom.check_snapshot_bytes(65_536), Ok(()));
    assert_eq!(
        custom.check_snapshot_bytes(65_537),
        Err(DriverError::LimitExceeded)
    );
}

#[test]
fn round_trips_capabilities_scope_and_control_tree_as_json() {
    let capabilities = Capabilities {
        protocol_version: PROTOCOL_VERSION,
        source: WindowSource::Web,
        supported_actions: vec![
            ControlAction::Click,
            ControlAction::DoubleClick,
            ControlAction::SecondaryClick,
            ControlAction::Hover,
            ControlAction::Focus,
            ControlAction::TypeText,
            ControlAction::PressKey,
            ControlAction::Scroll,
            ControlAction::Drag,
            ControlAction::Toggle,
            ControlAction::Activate,
        ],
        supported_observations: vec![
            EvidenceFamily::TextAndOrder,
            EvidenceFamily::Typography,
            EvidenceFamily::Geometry,
            EvidenceFamily::Paint,
            EvidenceFamily::MotionAndEvents,
            EvidenceFamily::DesignTokens,
        ],
        supports_foreground_activation: false,
        supports_hit_bounds: true,
        supports_focus_order: true,
        platform_notes: vec!["Headless browser session.".into()],
    };
    let cap_json = serde_json::to_string(&capabilities).unwrap();
    let cap_decoded: Capabilities = serde_json::from_str(&cap_json).unwrap();
    assert_eq!(cap_decoded, capabilities);

    let handle = sample_handle("session-42", "gallery", 5, "filter-toggle");
    let scope = Scope {
        window_name: "gallery".into(),
        include_hidden: true,
        max_depth: Some(4),
        root_handle: Some(handle.clone()),
    };
    let scope_decoded: Scope =
        serde_json::from_str(&serde_json::to_string(&scope).unwrap()).unwrap();
    assert_eq!(scope_decoded, scope);

    let mut tree = ControlTree {
        session_id: SessionId::new("session-42"),
        window_name: "gallery".into(),
        view_revision: ViewRevision::new(5),
        coordinates: CoordinateSpace::CssPixels,
        scale_factor: 1.0,
        nodes: vec![ControlNode {
            handle: handle.clone(),
            parent: None,
            author_name: Some("filter-toggle".into()),
            accessible_name: Some("Show favorites".into()),
            role: ControlRole::Switch,
            declared_role: Some(ControlRole::Switch),
            supported_actions: vec![ControlAction::Toggle, ControlAction::Click],
            state: ControlState::default()
                .with_enabled(true)
                .with_checked(false)
                .with_focused(true),
            accessibility_bounds: Fact::Measured(sample_bounds(0.0, 0.0, 44.0, 24.0)),
            hit_bounds: Fact::Measured(sample_bounds(0.0, 0.0, 44.0, 24.0)),
            redacted_value: false,
        }],
        focus_order: vec![handle.clone()],
        active_descendant: Some(handle),
        semantic_mismatches: Vec::new(),
    };
    tree.refresh_semantic_mismatches();
    let tree_decoded: ControlTree =
        serde_json::from_str(&serde_json::to_string(&tree).unwrap()).unwrap();
    assert_eq!(tree_decoded, tree);
}

#[test]
fn round_trips_actions_observations_and_errors_as_json() {
    let handle = sample_handle("session-42", "gallery", 5, "filter-toggle");

    let action = TargetedAction {
        target: ActionTarget::Handle {
            handle: handle.clone(),
        },
        action: ActionInput::PressKey {
            key: "Space".into(),
            modifiers: vec![KeyModifier::Shift],
        },
        preserve_foreground: true,
    };
    assert_eq!(action.action.kind(), ControlAction::PressKey);
    let action_decoded: TargetedAction =
        serde_json::from_str(&serde_json::to_string(&action).unwrap()).unwrap();
    assert_eq!(action_decoded, action);

    let receipt = ActionReceipt {
        requested_action: ControlAction::Toggle,
        resolved_target: handle,
        delivered_event_count: 2,
        observed_change: Some("checked=true".into()),
        view_revision: ViewRevision::new(6),
        foreground_preserved: true,
    };
    let receipt_decoded: ActionReceipt =
        serde_json::from_str(&serde_json::to_string(&receipt).unwrap()).unwrap();
    assert_eq!(receipt_decoded, receipt);

    let observation = ObservationRequest {
        window_name: "gallery".into(),
        rule_ids: vec!["skipped-heading".into(), "em-dash-overuse".into()],
        evidence_families: vec![EvidenceFamily::TextAndOrder, EvidenceFamily::Geometry],
        capture_scope: Some(CaptureScope::SelectedWindow),
        limits: DriverLimits::default().with_request_timeout_ms(5_000),
        include_accessibility_tree: true,
    };
    let observation_decoded: ObservationRequest =
        serde_json::from_str(&serde_json::to_string(&observation).unwrap()).unwrap();
    assert_eq!(observation_decoded, observation);

    let errors = [
        DriverError::FeatureUnavailable,
        DriverError::SessionMismatch,
        DriverError::StaleHandle,
        DriverError::TargetNotFound,
        DriverError::AmbiguousTarget,
        DriverError::TargetDisabled,
        DriverError::TargetHidden,
        DriverError::UnsupportedCapability,
        DriverError::ForegroundActivationDenied,
        DriverError::Timeout,
        DriverError::Disconnected,
        DriverError::LimitExceeded,
        DriverError::Transport("socket closed".into()),
    ];
    for error in errors {
        let encoded = serde_json::to_string(&error).unwrap();
        let decoded: DriverError = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, error);
        assert_ne!(error.to_string(), "");
    }
}

struct MockSession {
    session_id: SessionId,
}

impl InspectionSession for MockSession {
    fn capabilities(&self) -> impl Future<Output = Result<Capabilities, DriverError>> + Send {
        std::future::ready(Ok(Capabilities {
            protocol_version: PROTOCOL_VERSION,
            source: WindowSource::Gpui,
            supported_actions: vec![ControlAction::Click],
            supported_observations: vec![EvidenceFamily::TextAndOrder],
            supports_foreground_activation: false,
            supports_hit_bounds: true,
            supports_focus_order: true,
            platform_notes: Vec::new(),
        }))
    }

    fn discover(
        &self,
        scope: Scope,
    ) -> impl Future<Output = Result<ControlTree, DriverError>> + Send {
        std::future::ready(Ok(ControlTree {
            session_id: self.session_id.clone(),
            window_name: scope.window_name,
            view_revision: ViewRevision::new(1),
            coordinates: CoordinateSpace::WindowPoints,
            scale_factor: 1.0,
            nodes: Vec::new(),
            focus_order: Vec::new(),
            active_descendant: None,
            semantic_mismatches: Vec::new(),
        }))
    }

    fn perform(
        &self,
        action: TargetedAction,
    ) -> impl Future<Output = Result<ActionReceipt, DriverError>> + Send {
        let resolved_target = match action.target {
            ActionTarget::Handle { handle } => handle,
            ActionTarget::Named {
                window_name,
                author_name,
            } => ControlHandle::new(
                self.session_id.clone(),
                window_name,
                ViewRevision::new(1),
                author_name,
            ),
        };
        std::future::ready(Ok(ActionReceipt {
            requested_action: action.action.kind(),
            resolved_target,
            delivered_event_count: 1,
            observed_change: Some("clicked".into()),
            view_revision: ViewRevision::new(2),
            foreground_preserved: action.preserve_foreground,
        }))
    }

    fn observe(
        &self,
        request: ObservationRequest,
    ) -> impl Future<Output = Result<Snapshot, DriverError>> + Send {
        std::future::ready(Ok(Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "gpui".into(),
            target: request.window_name.clone(),
            document: Some(request.window_name),
            headings: None,
            body_copy: None,
            containers: None,
            typography: None,
            geometry: None,
            notes: Vec::new(),
        }))
    }

    fn close(self) -> impl Future<Output = Result<(), DriverError>> + Send {
        std::future::ready(Ok(()))
    }
}

#[test]
fn drives_inspection_session_trait_without_async_runtime_dependency() {
    let session = MockSession {
        session_id: SessionId::new("mock-1"),
    };
    let caps = poll_ready(session.capabilities()).unwrap();
    assert_eq!(caps.protocol_version, PROTOCOL_VERSION);

    let tree = poll_ready(session.discover(Scope::window("gallery"))).unwrap();
    assert_eq!(tree.window_name, "gallery");

    let receipt = poll_ready(session.perform(TargetedAction {
        target: ActionTarget::Named {
            window_name: "gallery".into(),
            author_name: "import".into(),
        },
        action: ActionInput::Click,
        preserve_foreground: true,
    }))
    .unwrap();
    assert_eq!(receipt.delivered_event_count, 1);
    assert!(receipt.foreground_preserved);

    let snapshot = poll_ready(session.observe(ObservationRequest {
        window_name: "gallery".into(),
        rule_ids: vec!["skipped-heading".into()],
        evidence_families: vec![EvidenceFamily::TextAndOrder],
        capture_scope: None,
        limits: DriverLimits::default(),
        include_accessibility_tree: false,
    }))
    .unwrap();
    assert_eq!(snapshot.version, SNAPSHOT_VERSION);

    poll_ready(session.close()).unwrap();
}

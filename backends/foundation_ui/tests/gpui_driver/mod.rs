//! Contract and integration tests for the GPUI desktop inspection driver adapter.

use core::future::Future;
use std::collections::BTreeMap;
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc, Mutex,
};

use foundation_inspect::shared::SNAPSHOT_VERSION;
use foundation_inspect::window::{Bounds, CoordinateSpace, Fact, Unavailable, WindowSource};
use foundation_ui::gpui::inspection::driver::{
    convert_window_observation, convert_window_observation_to_facts,
    convert_window_observation_to_snapshot, default_coordinate_space, GpuiInspectionBackend,
    GpuiInspectionConfig, GpuiWindowInspector,
};
use foundation_ui::gpui::inspection::{
    CheckboxState, DesktopError, ElementBounds, ElementObservation, ElementRole, WindowObservation,
    WindowRequest, WindowStep,
};
use foundation_ui::inspection::{
    in_process_session, ActionInput, ActionTarget, ControlAction, ControlRole, DriverError,
    DriverLimits, EvidenceFamily, InspectionSession, ObservationRequest, Scope, SessionId,
    SharedInspectionHandler, TargetedAction, ViewRevision, PROTOCOL_VERSION,
};

struct MockInspectorState {
    window_id: u64,
    elements: BTreeMap<String, ElementObservation>,
    recorded_steps: Vec<WindowStep>,
    scroll_total: i32,
}

struct MockWindowInspector {
    state: Mutex<MockInspectorState>,
    observe_calls: AtomicUsize,
    disconnected: AtomicBool,
}

impl MockWindowInspector {
    fn sample() -> Self {
        let mut elements = BTreeMap::new();
        elements.insert(
            "title".to_owned(),
            ElementObservation {
                role: Some(ElementRole::Text),
                text: "Workspace Settings".to_owned(),
                bounds: Some(ElementBounds {
                    x: 16.0,
                    y: 20.0,
                    width: 240.0,
                    height: 28.0,
                }),
                border: None,
                state: None,
                enabled: Some(true),
            },
        );
        elements.insert(
            "username".to_owned(),
            ElementObservation {
                role: Some(ElementRole::TextField),
                text: String::new(),
                bounds: Some(ElementBounds {
                    x: 16.0,
                    y: 64.0,
                    width: 220.0,
                    height: 32.0,
                }),
                border: None,
                state: None,
                enabled: Some(true),
            },
        );
        elements.insert(
            "save-button".to_owned(),
            ElementObservation {
                role: Some(ElementRole::Button),
                text: "Save".to_owned(),
                bounds: Some(ElementBounds {
                    x: 16.0,
                    y: 112.0,
                    width: 96.0,
                    height: 32.0,
                }),
                border: None,
                state: None,
                enabled: Some(true),
            },
        );
        elements.insert(
            "agree-checkbox".to_owned(),
            ElementObservation {
                role: Some(ElementRole::Checkbox),
                text: "Accept Terms".to_owned(),
                bounds: None,
                border: None,
                state: Some(CheckboxState::Unchecked),
                enabled: Some(true),
            },
        );

        Self {
            state: Mutex::new(MockInspectorState {
                window_id: 42,
                elements,
                recorded_steps: Vec::new(),
                scroll_total: 0,
            }),
            observe_calls: AtomicUsize::new(0),
            disconnected: AtomicBool::new(false),
        }
    }

    fn recorded_steps(&self) -> Vec<WindowStep> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .recorded_steps
            .clone()
    }

    fn scroll_total(&self) -> i32 {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .scroll_total
    }

    fn is_disconnected(&self) -> bool {
        self.disconnected.load(Ordering::Acquire)
    }
}

impl GpuiWindowInspector for MockWindowInspector {
    fn observe(
        &self,
        request: WindowRequest,
    ) -> impl Future<Output = Result<WindowObservation, DesktopError>> + Send {
        self.observe_calls.fetch_add(1, Ordering::AcqRel);
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut focused_id: Option<String> = None;

        for step in request.steps {
            state.recorded_steps.push(step.clone());
            match step {
                WindowStep::Press { id } => {
                    focused_id = Some(id.clone());
                    if let Some(element) = state.elements.get_mut(&id) {
                        match element.role {
                            Some(ElementRole::Button) => {
                                "Saved".clone_into(&mut element.text);
                            }
                            Some(ElementRole::Checkbox) => {
                                element.state = match element.state {
                                    Some(CheckboxState::Checked) => Some(CheckboxState::Unchecked),
                                    _ => Some(CheckboxState::Checked),
                                };
                            }
                            _ => {}
                        }
                    } else {
                        return core::future::ready(Err(DesktopError::MissingElement(id)));
                    }
                }
                WindowStep::TypeText { text } => {
                    if let Some(target_id) = focused_id.as_deref() {
                        if let Some(element) = state.elements.get_mut(target_id) {
                            element.text = text;
                        }
                    }
                }
                WindowStep::Scroll { id, notches } => {
                    if !state.elements.contains_key(&id) {
                        return core::future::ready(Err(DesktopError::MissingElement(id)));
                    }
                    state.scroll_total += i32::from(notches);
                }
            }
        }

        let observation = WindowObservation {
            window: state.window_id,
            window_bounds: Some(ElementBounds {
                x: 0.0,
                y: 0.0,
                width: 800.0,
                height: 600.0,
            }),
            elements: state.elements.clone(),
        };
        drop(state);
        core::future::ready(Ok(observation))
    }

    fn disconnect(&self) -> impl Future<Output = ()> + Send {
        self.disconnected.store(true, Ordering::Release);
        core::future::ready(())
    }
}

fn sample_conversion_observation() -> WindowObservation {
    let mut elements = BTreeMap::new();
    elements.insert(
        "submit".to_owned(),
        ElementObservation {
            role: Some(ElementRole::Button),
            text: "Submit".to_owned(),
            bounds: Some(ElementBounds {
                x: 10.0,
                y: 20.0,
                width: 100.0,
                height: 36.0,
            }),
            border: None,
            state: None,
            enabled: Some(true),
        },
    );
    elements.insert(
        "consent".to_owned(),
        ElementObservation {
            role: Some(ElementRole::Checkbox),
            text: "Consent".to_owned(),
            bounds: None,
            border: None,
            state: Some(CheckboxState::Checked),
            enabled: Some(false),
        },
    );
    WindowObservation {
        window: 99,
        window_bounds: None,
        elements,
    }
}

#[test]
fn conversion_helpers_preserve_roles_bounds_and_coordinates() {
    let observation = sample_conversion_observation();

    let tree = convert_window_observation(
        &observation,
        SessionId::new("gpui-session-convert"),
        "main",
        ViewRevision::new(1),
        2.0,
        &Scope::window("main"),
    );

    #[cfg(target_os = "macos")]
    assert_eq!(tree.coordinates, CoordinateSpace::WindowPoints);
    #[cfg(not(target_os = "macos"))]
    assert_eq!(tree.coordinates, CoordinateSpace::WindowPixels);

    let submit = tree
        .nodes
        .iter()
        .find(|node| node.author_name.as_deref() == Some("submit"))
        .expect("submit button node");
    assert_eq!(submit.role, ControlRole::Button);
    assert_eq!(
        submit.accessibility_bounds,
        Fact::Measured(Bounds {
            x: 10.0,
            y: 20.0,
            width: 100.0,
            height: 36.0,
        })
    );
    assert_eq!(
        submit.hit_bounds,
        Fact::Unknown(Unavailable::HitBoundsNotReported)
    );

    let consent = tree
        .nodes
        .iter()
        .find(|node| node.author_name.as_deref() == Some("consent"))
        .expect("consent checkbox node");
    assert_eq!(consent.role, ControlRole::Checkbox);
    assert_eq!(consent.state.checked, Some(true));
    assert_eq!(consent.state.enabled, Some(false));
    assert_eq!(
        consent.accessibility_bounds,
        Fact::Unknown(Unavailable::BoundsNotReported)
    );
    assert_eq!(
        consent.hit_bounds,
        Fact::Unknown(Unavailable::HitBoundsNotReported)
    );
}

#[test]
fn snapshot_conversion_reports_unavailable_facts_without_fabricating() {
    let observation = sample_conversion_observation();

    let facts =
        convert_window_observation_to_facts(&observation, "main", default_coordinate_space());
    assert_eq!(
        facts.headings,
        Fact::Unknown(Unavailable::HeadingLevelsNotReported)
    );
    assert_eq!(
        facts.body_copy,
        Fact::Unknown(Unavailable::BodyCopyStructureNotReported)
    );

    let snapshot = convert_window_observation_to_snapshot(&observation, "main", true);
    assert_eq!(snapshot.version, SNAPSHOT_VERSION);
    assert_eq!(snapshot.surface, "gpui");
    assert_eq!(snapshot.target, "main");
    assert_eq!(snapshot.document.as_deref(), Some("99"));
    assert!(snapshot.headings.is_none());
    assert!(snapshot.body_copy.is_none());
    assert!(snapshot
        .notes
        .iter()
        .any(|note| note.contains("semantic heading levels")));
    assert!(snapshot
        .notes
        .iter()
        .any(|note| note.contains("HitBoundsNotReported")));
    assert!(snapshot
        .notes
        .iter()
        .any(|note| note.contains("BoundsNotReported")));
}

#[expect(
    clippy::too_many_lines,
    reason = "end-to-end session test exercises capabilities, discover, click, type, scroll, toggle, observe, foreground rejection, and disconnect in one flow"
)]
#[test]
fn gpui_backend_drives_mock_inspector_through_shared_handler_and_in_process_session() {
    let session_id = SessionId::new("gpui-session-1");
    let config = GpuiInspectionConfig::new(session_id.clone(), "main").with_window_id(42);
    let backend = GpuiInspectionBackend::new(config, MockWindowInspector::sample());
    let handler = Arc::new(SharedInspectionHandler::new(
        session_id,
        DriverLimits::default(),
        backend,
    ));
    let (session, runner) = in_process_session(Arc::clone(&handler));

    futures_lite::future::block_on(async {
        let client_future = async {
            let capabilities = session
                .capabilities()
                .await
                .expect("read gpui capabilities");
            assert_eq!(capabilities.protocol_version, PROTOCOL_VERSION);
            assert_eq!(capabilities.source, WindowSource::Gpui);
            assert!(!capabilities.supports_foreground_activation);
            assert!(!capabilities.supports_hit_bounds);
            assert!(!capabilities.supports_focus_order);
            assert!(capabilities
                .supported_actions
                .contains(&ControlAction::Click));
            assert!(capabilities
                .supported_actions
                .contains(&ControlAction::TypeText));
            assert!(capabilities
                .supported_actions
                .contains(&ControlAction::Scroll));
            assert!(capabilities
                .supported_actions
                .contains(&ControlAction::Toggle));

            // Discover controls without injecting any input steps.
            let tree = session
                .discover(Scope::window("main"))
                .await
                .expect("discover gpui controls");
            assert_eq!(tree.nodes.len(), 4);
            assert!(handler.backend().inspector().recorded_steps().is_empty());

            // Reject foreground activation when unsupported.
            let denied = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "save-button".to_owned(),
                    },
                    action: ActionInput::Click,
                    preserve_foreground: false,
                })
                .await;
            assert_eq!(denied, Err(DriverError::ForegroundActivationDenied));

            // Perform TypeText action on username field.
            let type_receipt = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "username".to_owned(),
                    },
                    action: ActionInput::TypeText {
                        text: "ada".to_owned(),
                    },
                    preserve_foreground: true,
                })
                .await
                .expect("type username");
            assert_eq!(type_receipt.requested_action, ControlAction::TypeText);
            assert_eq!(type_receipt.delivered_event_count, 3);
            assert!(type_receipt.foreground_preserved);
            assert!(type_receipt.view_revision > tree.view_revision);
            assert!(type_receipt
                .observed_change
                .as_deref()
                .is_some_and(|change| change.contains("ada")));

            // Perform Click action on save button.
            let click_receipt = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "save-button".to_owned(),
                    },
                    action: ActionInput::Click,
                    preserve_foreground: true,
                })
                .await
                .expect("click save button");
            assert_eq!(click_receipt.requested_action, ControlAction::Click);
            assert_eq!(click_receipt.delivered_event_count, 1);
            assert!(click_receipt.foreground_preserved);
            assert!(click_receipt.view_revision > type_receipt.view_revision);
            assert!(click_receipt
                .observed_change
                .as_deref()
                .is_some_and(|change| change.contains("Saved")));

            // Perform Toggle action on checkbox.
            let toggle_receipt = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "agree-checkbox".to_owned(),
                    },
                    action: ActionInput::Toggle,
                    preserve_foreground: true,
                })
                .await
                .expect("toggle checkbox");
            assert_eq!(toggle_receipt.requested_action, ControlAction::Toggle);
            assert!(toggle_receipt
                .observed_change
                .as_deref()
                .is_some_and(|change| change.contains("checked changed")));

            // Perform Scroll action on title container.
            let scroll_receipt = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "title".to_owned(),
                    },
                    action: ActionInput::Scroll {
                        delta_x: 0.0,
                        delta_y: 3.0,
                    },
                    preserve_foreground: true,
                })
                .await
                .expect("scroll title");
            assert_eq!(scroll_receipt.requested_action, ControlAction::Scroll);
            assert_eq!(scroll_receipt.delivered_event_count, 1);
            assert!(scroll_receipt.foreground_preserved);
            assert_eq!(handler.backend().inspector().scroll_total(), 3);

            // Observe snapshot and verify missing heading semantics remain explicit.
            let snapshot = session
                .observe(ObservationRequest {
                    window_name: "main".to_owned(),
                    rule_ids: Vec::new(),
                    evidence_families: vec![EvidenceFamily::TextAndOrder, EvidenceFamily::Geometry],
                    capture_scope: None,
                    limits: DriverLimits::default(),
                    include_accessibility_tree: true,
                })
                .await
                .expect("observe gpui snapshot");
            assert_eq!(snapshot.version, SNAPSHOT_VERSION);
            assert_eq!(snapshot.surface, "gpui");
            assert!(snapshot.headings.is_none());
            assert!(snapshot.body_copy.is_none());
            assert!(snapshot
                .notes
                .iter()
                .any(|note| note.contains("semantic heading levels")));
            assert!(snapshot
                .notes
                .iter()
                .any(|note| note.contains("HitBoundsNotReported")));

            // Close session and verify disconnect cleanup runs.
            session.close().await.expect("close gpui session");
            assert!(handler.is_disconnected());
            assert!(handler.backend().is_disconnected());
            assert!(handler.backend().inspector().is_disconnected());

            // Verify handler rejects calls after disconnect.
            assert_eq!(handler.capabilities().await, Err(DriverError::Disconnected));
        };

        futures_lite::future::zip(runner.run(), client_future).await;
    });
}

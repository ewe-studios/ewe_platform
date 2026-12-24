//! Contract and integration tests for the iOS and Android inspection backend adapters.

use core::future::Future;
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc, Mutex,
};

use foundation_inspect::shared::{Snapshot, SNAPSHOT_VERSION};
use foundation_inspect::window::{Bounds, CoordinateSpace, Fact, Unavailable, WindowSource};
use foundation_ui::inspection::android::{
    convert_android_report_to_facts, convert_android_report_to_snapshot, AndroidInspectionBackend,
    AndroidInspectionConfig,
};
use foundation_ui::inspection::ios::{
    convert_ios_report_to_facts, convert_ios_report_to_snapshot, IosInspectionBackend,
    IosInspectionConfig,
};
use foundation_ui::inspection::{
    in_process_session, ActionInput, ActionTarget, ControlAction, ControlRole, ControlState,
    DriverError, DriverLimits, EvidenceFamily, InspectionSession, MobileActionReceipt,
    MobileControlNodeReport, MobileControlReport, MobileDeviceBridge, ObservationRequest, Scope,
    SessionId, SharedInspectionHandler, TargetedAction, PROTOCOL_VERSION,
};

struct MockBridgeState {
    report: MobileControlReport,
    recorded_actions: Vec<(String, ControlAction)>,
    scroll_delta_y: f64,
}

struct MockMobileBridge {
    state: Mutex<MockBridgeState>,
    fetch_calls: AtomicUsize,
    disconnected: AtomicBool,
}

fn sample_node(
    id: &str,
    parent_id: Option<&str>,
    author_name: &str,
    accessible_name: &str,
    role: &str,
    declared_role: Option<ControlRole>,
    bounds: Option<Bounds>,
) -> MobileControlNodeReport {
    MobileControlNodeReport {
        id: id.to_owned(),
        parent_id: parent_id.map(str::to_owned),
        author_name: Some(author_name.to_owned()),
        accessible_name: Some(accessible_name.to_owned()),
        role: role.to_owned(),
        declared_role,
        state: ControlState::default().with_enabled(true),
        hidden: false,
        sensitive: false,
        bounds,
        hit_bounds: None,
        supported_actions: Vec::new(),
    }
}

const fn rect(x: f64, y: f64, width: f64, height: f64) -> Bounds {
    Bounds {
        x,
        y,
        width,
        height,
    }
}

impl MockMobileBridge {
    fn ios_sample() -> Self {
        let mut display_name = sample_node(
            "display-name",
            Some("scroll"),
            "display-name",
            "Display Name",
            "XCUIElementTypeTextField",
            Some(ControlRole::TextInput),
            Some(rect(16.0, 80.0, 358.0, 44.0)),
        );
        display_name.state = display_name.state.with_focused(false);

        let mut secret_pin = sample_node(
            "secret-pin",
            Some("scroll"),
            "secret-pin",
            "PIN",
            "XCUIElementTypeSecureTextField",
            Some(ControlRole::TextInput),
            None,
        );
        secret_pin.sensitive = true;

        let mut alerts_switch = sample_node(
            "alerts-switch",
            Some("scroll"),
            "alerts-switch",
            "Alerts",
            "XCUIElementTypeSwitch",
            Some(ControlRole::Switch),
            Some(rect(16.0, 140.0, 51.0, 31.0)),
        );
        alerts_switch.state = alerts_switch.state.with_checked(false);

        let mut hidden_banner = sample_node(
            "hidden-banner",
            Some("root"),
            "hidden-banner",
            "Hidden Banner",
            "XCUIElementTypeButton",
            None,
            None,
        );
        hidden_banner.hidden = true;

        let mut disabled_reset = sample_node(
            "disabled-reset",
            Some("scroll"),
            "disabled-reset",
            "Reset",
            "XCUIElementTypeButton",
            None,
            Some(rect(150.0, 200.0, 120.0, 44.0)),
        );
        disabled_reset.state = ControlState::default().with_enabled(false);

        Self::new(MobileControlReport {
            window: "ios-scene-main".to_owned(),
            scale_factor: 3.0,
            nodes: vec![
                sample_node(
                    "root",
                    None,
                    "settings-screen",
                    "Settings",
                    "XCUIElementTypeWindow",
                    Some(ControlRole::Window),
                    Some(rect(0.0, 0.0, 390.0, 844.0)),
                ),
                sample_node(
                    "scroll",
                    Some("root"),
                    "settings-scroll",
                    "Settings List",
                    "XCUIElementTypeScrollView",
                    None,
                    Some(rect(0.0, 44.0, 390.0, 760.0)),
                ),
                display_name,
                secret_pin,
                alerts_switch,
                sample_node(
                    "save-btn",
                    Some("scroll"),
                    "save-btn",
                    "Save",
                    "XCUIElementTypeButton",
                    Some(ControlRole::Button),
                    Some(rect(16.0, 200.0, 120.0, 44.0)),
                ),
                hidden_banner,
                disabled_reset,
            ],
            focus_order: vec![
                "display-name".to_owned(),
                "alerts-switch".to_owned(),
                "save-btn".to_owned(),
            ],
            active_descendant: Some("display-name".to_owned()),
        })
    }

    fn android_sample() -> Self {
        let mut sync_checkbox = sample_node(
            "sync-checkbox",
            Some("feed-scroll"),
            "sync-checkbox",
            "Auto Sync",
            "android.widget.CheckBox",
            Some(ControlRole::Checkbox),
            None,
        );
        sync_checkbox.state = sync_checkbox.state.with_checked(false);

        let mut hidden_toast = sample_node(
            "hidden-toast",
            Some("root"),
            "hidden-toast",
            "Toast",
            "android.widget.Button",
            None,
            None,
        );
        hidden_toast.hidden = true;

        Self::new(MobileControlReport {
            window: "android-activity-main".to_owned(),
            scale_factor: 2.75,
            nodes: vec![
                sample_node(
                    "root",
                    None,
                    "main-activity",
                    "Main Activity",
                    "android.view.Window",
                    Some(ControlRole::Window),
                    Some(Bounds {
                        x: 0.0,
                        y: 0.0,
                        width: 1080.0,
                        height: 2400.0,
                    }),
                ),
                sample_node(
                    "feed-scroll",
                    Some("root"),
                    "feed-scroll",
                    "Feed",
                    "android.widget.ScrollView",
                    None,
                    Some(Bounds {
                        x: 0.0,
                        y: 120.0,
                        width: 1080.0,
                        height: 2100.0,
                    }),
                ),
                sample_node(
                    "note-input",
                    Some("feed-scroll"),
                    "note-input",
                    "Note",
                    "android.widget.EditText",
                    Some(ControlRole::TextInput),
                    Some(Bounds {
                        x: 48.0,
                        y: 220.0,
                        width: 984.0,
                        height: 120.0,
                    }),
                ),
                sync_checkbox,
                sample_node(
                    "publish-button",
                    Some("feed-scroll"),
                    "publish-button",
                    "Publish",
                    "android.widget.Button",
                    Some(ControlRole::Button),
                    Some(Bounds {
                        x: 48.0,
                        y: 420.0,
                        width: 320.0,
                        height: 120.0,
                    }),
                ),
                hidden_toast,
            ],
            focus_order: vec![
                "note-input".to_owned(),
                "sync-checkbox".to_owned(),
                "publish-button".to_owned(),
            ],
            active_descendant: None,
        })
    }

    fn new(report: MobileControlReport) -> Self {
        Self {
            state: Mutex::new(MockBridgeState {
                report,
                recorded_actions: Vec::new(),
                scroll_delta_y: 0.0,
            }),
            fetch_calls: AtomicUsize::new(0),
            disconnected: AtomicBool::new(false),
        }
    }

    fn recorded_actions(&self) -> Vec<(String, ControlAction)> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .recorded_actions
            .clone()
    }

    fn scroll_delta_y(&self) -> f64 {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .scroll_delta_y
    }

    fn is_disconnected(&self) -> bool {
        self.disconnected.load(Ordering::Acquire)
    }
}

impl MobileDeviceBridge for MockMobileBridge {
    fn fetch_control_report(
        &self,
        _window_name: &str,
        _include_hidden: bool,
    ) -> impl Future<Output = Result<MobileControlReport, DriverError>> + Send {
        self.fetch_calls.fetch_add(1, Ordering::AcqRel);
        let report = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .report
            .clone();
        core::future::ready(Ok(report))
    }

    fn perform_action(
        &self,
        _window_name: &str,
        target_id: &str,
        action: &ActionInput,
        preserve_foreground: bool,
    ) -> impl Future<Output = Result<MobileActionReceipt, DriverError>> + Send {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state
            .recorded_actions
            .push((target_id.to_owned(), action.kind()));

        let Some(node) =
            state.report.nodes.iter_mut().find(|node| {
                node.author_name.as_deref() == Some(target_id) || node.id == target_id
            })
        else {
            return core::future::ready(Err(DriverError::TargetNotFound));
        };

        let (delivered_event_count, observed_change) = match action {
            ActionInput::Click => {
                node.accessible_name = Some("Clicked".to_owned());
                (1, Some(format!("clicked {target_id}")))
            }
            ActionInput::Activate => {
                node.accessible_name = Some("Activated".to_owned());
                (1, Some(format!("activated {target_id}")))
            }
            ActionInput::Toggle => {
                let next = !node.state.checked.unwrap_or(false);
                node.state.checked = Some(next);
                (1, Some(format!("toggled {target_id} to {next}")))
            }
            ActionInput::TypeText { text } => {
                node.accessible_name = Some(text.clone());
                let count = u32::try_from(text.chars().count()).unwrap_or(u32::MAX);
                (count, Some(format!("typed {text:?} into {target_id}")))
            }
            ActionInput::Scroll { delta_y, .. } => {
                let delta = *delta_y;
                state.scroll_delta_y += delta;
                (1, Some(format!("scrolled {target_id} by {delta}")))
            }
            _ => return core::future::ready(Err(DriverError::UnsupportedCapability)),
        };

        core::future::ready(Ok(MobileActionReceipt {
            delivered_event_count,
            observed_change,
            foreground_preserved: preserve_foreground,
        }))
    }

    fn disconnect(&self) -> impl Future<Output = ()> + Send {
        self.disconnected.store(true, Ordering::Release);
        core::future::ready(())
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "end-to-end iOS session test covers capabilities, discovery, actions, foreground rejection, snapshot replay, and disconnect"
)]
#[test]
fn ios_backend_drives_shared_handler_and_in_process_session() {
    let session_id = SessionId::new("ios-session-1");
    let config = IosInspectionConfig::new(session_id.clone(), "main");
    let backend = IosInspectionBackend::new(config, MockMobileBridge::ios_sample());
    let handler = Arc::new(SharedInspectionHandler::new(
        session_id,
        DriverLimits::default(),
        backend,
    ));
    let (session, runner) = in_process_session(Arc::clone(&handler));

    futures_lite::future::block_on(async {
        let client_future = async {
            let capabilities = session.capabilities().await.expect("read iOS capabilities");
            assert_eq!(capabilities.protocol_version, PROTOCOL_VERSION);
            assert_eq!(capabilities.source, WindowSource::Ios);
            assert!(!capabilities.supports_foreground_activation);
            assert!(!capabilities.supports_hit_bounds);
            for required in [
                ControlAction::Click,
                ControlAction::TypeText,
                ControlAction::Scroll,
                ControlAction::Toggle,
                ControlAction::Activate,
            ] {
                assert!(capabilities.supported_actions.contains(&required));
            }

            // Discover visible controls in WindowPoints.
            let tree = session
                .discover(Scope::window("main"))
                .await
                .expect("discover iOS controls");
            assert_eq!(tree.coordinates, CoordinateSpace::WindowPoints);
            assert!((tree.scale_factor - 3.0).abs() < f64::EPSILON);
            assert_eq!(tree.nodes.len(), 7);
            assert!(tree
                .nodes
                .iter()
                .all(|node| node.author_name.as_deref() != Some("hidden-banner")));

            let pin = tree
                .nodes
                .iter()
                .find(|node| node.author_name.as_deref() == Some("secret-pin"))
                .expect("secret pin node");
            assert_eq!(pin.role, ControlRole::TextInput);
            assert!(pin.redacted_value);
            assert_eq!(
                pin.accessibility_bounds,
                Fact::Unknown(Unavailable::BoundsNotReported)
            );
            assert_eq!(
                pin.hit_bounds,
                Fact::Unknown(Unavailable::HitBoundsNotReported)
            );

            // Reject foreground activation when unsupported.
            let denied = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "save-btn".to_owned(),
                    },
                    action: ActionInput::Click,
                    preserve_foreground: false,
                })
                .await;
            assert_eq!(denied, Err(DriverError::ForegroundActivationDenied));

            // Reject hidden and disabled targets.
            let hidden = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "hidden-banner".to_owned(),
                    },
                    action: ActionInput::Click,
                    preserve_foreground: true,
                })
                .await;
            assert_eq!(hidden, Err(DriverError::TargetHidden));

            let disabled = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "disabled-reset".to_owned(),
                    },
                    action: ActionInput::Click,
                    preserve_foreground: true,
                })
                .await;
            assert_eq!(disabled, Err(DriverError::TargetDisabled));

            // Perform TypeText, Toggle, Scroll, Click, and Activate actions.
            let type_receipt = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "display-name".to_owned(),
                    },
                    action: ActionInput::TypeText {
                        text: "Grace".to_owned(),
                    },
                    preserve_foreground: true,
                })
                .await
                .expect("type display name on iOS");
            assert_eq!(type_receipt.requested_action, ControlAction::TypeText);
            assert_eq!(type_receipt.delivered_event_count, 5);
            assert!(type_receipt.foreground_preserved);
            assert!(type_receipt.view_revision > tree.view_revision);

            let toggle_receipt = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "alerts-switch".to_owned(),
                    },
                    action: ActionInput::Toggle,
                    preserve_foreground: true,
                })
                .await
                .expect("toggle iOS switch");
            assert_eq!(toggle_receipt.requested_action, ControlAction::Toggle);
            assert!(toggle_receipt.view_revision > type_receipt.view_revision);

            let scroll_receipt = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "settings-scroll".to_owned(),
                    },
                    action: ActionInput::Scroll {
                        delta_x: 0.0,
                        delta_y: -120.0,
                    },
                    preserve_foreground: true,
                })
                .await
                .expect("scroll iOS container");
            assert_eq!(scroll_receipt.requested_action, ControlAction::Scroll);
            assert!((handler.backend().bridge().scroll_delta_y() + 120.0).abs() < f64::EPSILON);

            let click_receipt = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "save-btn".to_owned(),
                    },
                    action: ActionInput::Click,
                    preserve_foreground: true,
                })
                .await
                .expect("click iOS save button");
            assert_eq!(click_receipt.requested_action, ControlAction::Click);
            assert!(click_receipt.foreground_preserved);

            let activate_receipt = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "save-btn".to_owned(),
                    },
                    action: ActionInput::Activate,
                    preserve_foreground: true,
                })
                .await
                .expect("activate iOS save button");
            assert_eq!(activate_receipt.requested_action, ControlAction::Activate);
            assert_eq!(handler.backend().bridge().recorded_actions().len(), 5);

            // Observe snapshot and verify JSON replay and explicit Unavailable notes.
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
                .expect("observe iOS snapshot");
            assert_eq!(snapshot.version, SNAPSHOT_VERSION);
            assert_eq!(snapshot.surface, "ios");
            assert_eq!(snapshot.target, "main");
            assert_eq!(snapshot.document.as_deref(), Some("ios-scene-main"));
            assert!(snapshot.headings.is_none());
            assert!(snapshot.body_copy.is_none());
            assert!(snapshot
                .notes
                .iter()
                .any(|note| note.contains("HeadingLevelsNotReported")));
            assert!(snapshot
                .notes
                .iter()
                .any(|note| note.contains("HitBoundsNotReported")));
            assert!(snapshot
                .notes
                .iter()
                .any(|note| note.contains("BoundsNotReported")));

            let encoded = serde_json::to_string(&snapshot).expect("serialize iOS snapshot");
            let replayed: Snapshot =
                serde_json::from_str(&encoded).expect("deserialize iOS snapshot for replay");
            assert_eq!(replayed, snapshot);

            // Disconnect and verify cleanup runs.
            session.close().await.expect("close iOS session");
            assert!(handler.is_disconnected());
            assert!(handler.backend().is_disconnected());
            assert!(handler.backend().bridge().is_disconnected());
            assert_eq!(handler.capabilities().await, Err(DriverError::Disconnected));
        };

        futures_lite::future::zip(runner.run(), client_future).await;
    });
}

#[expect(
    clippy::too_many_lines,
    reason = "end-to-end Android session test covers capabilities, discovery, actions, foreground rejection, snapshot replay, and disconnect"
)]
#[test]
fn android_backend_drives_shared_handler_and_in_process_session() {
    let session_id = SessionId::new("android-session-1");
    let config = AndroidInspectionConfig::new(session_id.clone(), "main");
    let backend = AndroidInspectionBackend::new(config, MockMobileBridge::android_sample());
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
                .expect("read Android capabilities");
            assert_eq!(capabilities.protocol_version, PROTOCOL_VERSION);
            assert_eq!(capabilities.source, WindowSource::Android);
            assert!(!capabilities.supports_foreground_activation);
            assert!(!capabilities.supports_hit_bounds);
            for required in [
                ControlAction::Click,
                ControlAction::TypeText,
                ControlAction::Scroll,
                ControlAction::Toggle,
                ControlAction::Activate,
            ] {
                assert!(capabilities.supported_actions.contains(&required));
            }

            // Discover visible controls in WindowPixels.
            let tree = session
                .discover(Scope::window("main"))
                .await
                .expect("discover Android controls");
            assert_eq!(tree.coordinates, CoordinateSpace::WindowPixels);
            assert!((tree.scale_factor - 2.75).abs() < f64::EPSILON);
            assert_eq!(tree.nodes.len(), 5);

            // Reject foreground activation when unsupported.
            let denied = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "publish-button".to_owned(),
                    },
                    action: ActionInput::Click,
                    preserve_foreground: false,
                })
                .await;
            assert_eq!(denied, Err(DriverError::ForegroundActivationDenied));

            // Perform TypeText, Toggle, Scroll, Click, and Activate actions.
            let type_receipt = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "note-input".to_owned(),
                    },
                    action: ActionInput::TypeText {
                        text: "Ship it".to_owned(),
                    },
                    preserve_foreground: true,
                })
                .await
                .expect("type note on Android");
            assert_eq!(type_receipt.requested_action, ControlAction::TypeText);
            assert_eq!(type_receipt.delivered_event_count, 7);
            assert!(type_receipt.foreground_preserved);

            let toggle_receipt = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "sync-checkbox".to_owned(),
                    },
                    action: ActionInput::Toggle,
                    preserve_foreground: true,
                })
                .await
                .expect("toggle Android checkbox");
            assert_eq!(toggle_receipt.requested_action, ControlAction::Toggle);

            let scroll_receipt = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "feed-scroll".to_owned(),
                    },
                    action: ActionInput::Scroll {
                        delta_x: 0.0,
                        delta_y: 240.0,
                    },
                    preserve_foreground: true,
                })
                .await
                .expect("scroll Android feed");
            assert_eq!(scroll_receipt.requested_action, ControlAction::Scroll);
            assert!((handler.backend().bridge().scroll_delta_y() - 240.0).abs() < f64::EPSILON);

            let click_receipt = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "publish-button".to_owned(),
                    },
                    action: ActionInput::Click,
                    preserve_foreground: true,
                })
                .await
                .expect("click Android publish button");
            assert_eq!(click_receipt.requested_action, ControlAction::Click);

            let activate_receipt = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "publish-button".to_owned(),
                    },
                    action: ActionInput::Activate,
                    preserve_foreground: true,
                })
                .await
                .expect("activate Android publish button");
            assert_eq!(activate_receipt.requested_action, ControlAction::Activate);
            assert_eq!(handler.backend().bridge().recorded_actions().len(), 5);

            // Observe snapshot and verify JSON replay and explicit Unavailable notes.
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
                .expect("observe Android snapshot");
            assert_eq!(snapshot.version, SNAPSHOT_VERSION);
            assert_eq!(snapshot.surface, "android");
            assert_eq!(snapshot.target, "main");
            assert_eq!(snapshot.document.as_deref(), Some("android-activity-main"));
            assert!(snapshot.headings.is_none());
            assert!(snapshot.body_copy.is_none());
            assert!(snapshot
                .notes
                .iter()
                .any(|note| note.contains("HeadingLevelsNotReported")));
            assert!(snapshot
                .notes
                .iter()
                .any(|note| note.contains("HitBoundsNotReported")));
            assert!(snapshot
                .notes
                .iter()
                .any(|note| note.contains("BoundsNotReported")));

            let encoded = serde_json::to_string(&snapshot).expect("serialize Android snapshot");
            let replayed: Snapshot =
                serde_json::from_str(&encoded).expect("deserialize Android snapshot for replay");
            assert_eq!(replayed, snapshot);

            // Disconnect and verify cleanup runs.
            session.close().await.expect("close Android session");
            assert!(handler.is_disconnected());
            assert!(handler.backend().is_disconnected());
            assert!(handler.backend().bridge().is_disconnected());
            assert_eq!(handler.capabilities().await, Err(DriverError::Disconnected));
        };

        futures_lite::future::zip(runner.run(), client_future).await;
    });
}

#[test]
fn conversion_helpers_keep_mobile_facts_and_unavailability_explicit() {
    let ios_report = MockMobileBridge::ios_sample()
        .state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .report
        .clone();
    let ios_facts = convert_ios_report_to_facts(&ios_report, "ios-main");
    assert_eq!(ios_facts.source, WindowSource::Ios);
    assert_eq!(ios_facts.coordinates, CoordinateSpace::WindowPoints);
    assert_eq!(
        ios_facts.headings,
        Fact::Unknown(Unavailable::HeadingLevelsNotReported)
    );
    assert_eq!(
        ios_facts.body_copy,
        Fact::Unknown(Unavailable::BodyCopyStructureNotReported)
    );
    let ios_snapshot = convert_ios_report_to_snapshot(&ios_report, "ios-main", false);
    assert_eq!(ios_snapshot.surface, "ios");
    assert!(ios_snapshot
        .notes
        .iter()
        .any(|note| note.contains("HitBoundsNotReported")));

    let android_report = MockMobileBridge::android_sample()
        .state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .report
        .clone();
    let android_facts = convert_android_report_to_facts(&android_report, "android-main");
    assert_eq!(android_facts.source, WindowSource::Android);
    assert_eq!(android_facts.coordinates, CoordinateSpace::WindowPixels);
    assert_eq!(
        android_facts.headings,
        Fact::Unknown(Unavailable::HeadingLevelsNotReported)
    );
    let android_snapshot =
        convert_android_report_to_snapshot(&android_report, "android-main", false);
    assert_eq!(android_snapshot.surface, "android");
    assert!(android_snapshot
        .notes
        .iter()
        .any(|note| note.contains("HitBoundsNotReported")));
}

//! Integration and contract tests for the web inspection adapter.

use std::sync::Arc;

use foundation_browser::{
    resolve_browser, AccessibilityNode, AccessibilityState, AccessibilityTree, LaunchConfig, Rect,
};
use foundation_context::Ctx;
use foundation_inspect::shared::{evaluate, RuleSettings, Status, SNAPSHOT_VERSION};
use foundation_inspect::window::{Bounds, CoordinateSpace, Fact, Unavailable, WindowSource};
use foundation_ui::inspection::web::{
    convert_accessibility_tree, map_aria_role, WebInspectionBackend, WebInspectionConfig,
};
use foundation_ui::inspection::{
    in_process_session, ActionInput, ActionTarget, ControlAction, ControlHandle, ControlRole,
    DriverLimits, EvidenceFamily, InspectionSession, ObservationRequest, Scope,
    SemanticMismatchKind, SessionId, SharedInspectionHandler, TargetedAction, ViewRevision,
    PROTOCOL_VERSION,
};

fn ax_node(
    node_id: &str,
    parent_id: Option<&str>,
    backend_dom_node_id: i64,
    author_id: &str,
    role: &str,
    accessible_name: &str,
    state: AccessibilityState,
) -> AccessibilityNode {
    AccessibilityNode {
        node_id: node_id.to_owned(),
        parent_id: parent_id.map(ToOwned::to_owned),
        backend_dom_node_id: Some(backend_dom_node_id),
        author_id: Some(author_id.to_owned()),
        role: role.to_owned(),
        declared_role: None,
        accessible_name: accessible_name.to_owned(),
        value: None,
        state,
        bounds: None,
        redacted_value: false,
        focusable: false,
    }
}

const fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

fn sample_accessibility_tree() -> AccessibilityTree {
    let enabled = AccessibilityState {
        enabled: true,
        ..AccessibilityState::default()
    };

    let mut root = ax_node("root", None, 1, "app", "RootWebArea", "Demo App", enabled);
    root.bounds = Some(rect(0.0, 0.0, 1280.0, 800.0));

    let mut heading = ax_node(
        "heading-1",
        Some("root"),
        2,
        "title",
        "heading",
        "Account Settings",
        enabled,
    );
    heading.bounds = Some(rect(16.0, 24.0, 300.0, 36.0));

    let mut secret = ax_node(
        "secret-1",
        Some("root"),
        3,
        "secret",
        "textbox",
        "Password",
        AccessibilityState {
            focused: true,
            ..enabled
        },
    );
    secret.bounds = Some(rect(16.0, 72.0, 240.0, 32.0));
    secret.redacted_value = true;
    secret.focusable = true;

    let mut agree = ax_node(
        "agree-1",
        Some("root"),
        4,
        "agree",
        "checkbox",
        "Accept Terms",
        AccessibilityState {
            checked: Some(true),
            ..enabled
        },
    );
    agree.focusable = true;

    let hidden = ax_node(
        "hidden-1",
        Some("root"),
        5,
        "hidden-btn",
        "button",
        "Hidden",
        AccessibilityState {
            hidden: true,
            ..enabled
        },
    );

    let mut list = ax_node(
        "list-1",
        Some("root"),
        6,
        "menu",
        "listbox",
        "Options",
        AccessibilityState {
            expanded: Some(true),
            ..enabled
        },
    );
    list.declared_role = Some("listbox".to_owned());
    list.focusable = true;

    let mut option = ax_node(
        "opt-1",
        Some("list-1"),
        7,
        "option-a",
        "option",
        "Option A",
        AccessibilityState {
            selected: Some(true),
            ..enabled
        },
    );
    option.declared_role = Some("option".to_owned());
    option.focusable = true;

    AccessibilityTree {
        nodes: vec![root, heading, secret, agree, hidden, list, option],
        focus_order: vec![
            "secret-1".to_owned(),
            "agree-1".to_owned(),
            "list-1".to_owned(),
            "opt-1".to_owned(),
        ],
        active_descendant: Some("opt-1".to_owned()),
        truncated: false,
    }
}

#[test]
fn convert_accessibility_tree_maps_roles_states_bounds_focus_and_redaction() {
    let source = sample_accessibility_tree();
    let session = SessionId::new("web-session-1");
    let revision = ViewRevision::new(3);
    let scope = Scope::window("main");

    let tree = convert_accessibility_tree(&source, session.clone(), "main", revision, 2.0, &scope);

    assert_eq!(tree.session_id, session);
    assert_eq!(tree.window_name, "main");
    assert_eq!(tree.view_revision, revision);
    assert_eq!(tree.coordinates, CoordinateSpace::CssPixels);
    assert!((tree.scale_factor - 2.0).abs() < f64::EPSILON);
    assert_eq!(tree.semantic_mismatches, Vec::new());

    // Hidden controls stay excluded when include_hidden is false.
    assert!(tree
        .nodes
        .iter()
        .all(|node| node.author_name.as_deref() != Some("hidden-btn")));

    let heading = tree
        .nodes
        .iter()
        .find(|node| node.author_name.as_deref() == Some("title"))
        .expect("heading node");
    assert_eq!(heading.role, ControlRole::Heading);
    assert_eq!(heading.accessible_name.as_deref(), Some("Account Settings"));
    assert_eq!(
        heading.accessibility_bounds,
        Fact::Measured(Bounds {
            x: 16.0,
            y: 24.0,
            width: 300.0,
            height: 36.0,
        })
    );
    assert_eq!(
        heading.hit_bounds,
        Fact::Unknown(Unavailable::HitBoundsNotReported)
    );

    let secret = tree
        .nodes
        .iter()
        .find(|node| node.author_name.as_deref() == Some("secret"))
        .expect("password input node");
    assert_eq!(secret.role, ControlRole::TextInput);
    assert!(secret.redacted_value);
    assert_eq!(secret.state.focused, Some(true));
    assert_eq!(secret.state.enabled, Some(true));
    assert!(secret.supported_actions.contains(&ControlAction::TypeText));

    let agree = tree
        .nodes
        .iter()
        .find(|node| node.author_name.as_deref() == Some("agree"))
        .expect("checkbox node");
    assert_eq!(agree.role, ControlRole::Checkbox);
    assert_eq!(agree.state.checked, Some(true));
    assert_eq!(
        agree.accessibility_bounds,
        Fact::Unknown(Unavailable::BoundsNotReported)
    );
    assert!(agree.supported_actions.contains(&ControlAction::Toggle));

    let expected_active = ControlHandle::new(session.clone(), "main", revision, "opt-1");
    assert_eq!(tree.active_descendant, Some(expected_active));
    assert_eq!(tree.focus_order.len(), 4);

    // Enabling include_hidden restores the hidden button.
    let mut with_hidden = Scope::window("main");
    with_hidden.include_hidden = true;
    let hidden_tree = convert_accessibility_tree(
        &source,
        session.clone(),
        "main",
        revision,
        2.0,
        &with_hidden,
    );
    assert!(hidden_tree
        .nodes
        .iter()
        .any(|node| node.author_name.as_deref() == Some("hidden-btn")));

    // Subtree scoping restricts results to descendants of list-1.
    let mut subtree_scope = Scope::window("main");
    subtree_scope.root_handle = Some(ControlHandle::new(
        session.clone(),
        "main",
        revision,
        "list-1",
    ));
    let subtree =
        convert_accessibility_tree(&source, session, "main", revision, 1.0, &subtree_scope);
    let subtree_ids: Vec<&str> = subtree
        .nodes
        .iter()
        .map(|node| node.handle.control_id.as_str())
        .collect();
    assert_eq!(subtree_ids, vec!["list-1", "opt-1"]);
}

#[test]
fn convert_accessibility_tree_detects_semantic_mismatches() {
    let source = AccessibilityTree {
        nodes: vec![
            AccessibilityNode {
                node_id: "mismatch-role".to_owned(),
                parent_id: None,
                backend_dom_node_id: Some(10),
                author_id: Some("fake-button".to_owned()),
                role: "link".to_owned(),
                declared_role: Some("button".to_owned()),
                accessible_name: "Continue".to_owned(),
                value: None,
                state: AccessibilityState {
                    enabled: true,
                    ..AccessibilityState::default()
                },
                bounds: None,
                redacted_value: false,
                focusable: true,
            },
            AccessibilityNode {
                node_id: "missing-name".to_owned(),
                parent_id: None,
                backend_dom_node_id: Some(11),
                author_id: Some("icon-btn".to_owned()),
                role: "button".to_owned(),
                declared_role: Some("button".to_owned()),
                accessible_name: "   ".to_owned(),
                value: None,
                state: AccessibilityState {
                    enabled: true,
                    ..AccessibilityState::default()
                },
                bounds: None,
                redacted_value: false,
                focusable: true,
            },
        ],
        focus_order: Vec::new(),
        active_descendant: None,
        truncated: false,
    };

    let tree = convert_accessibility_tree(
        &source,
        SessionId::new("web-session-mismatch"),
        "main",
        ViewRevision::new(1),
        1.0,
        &Scope::window("main"),
    );

    assert_eq!(tree.semantic_mismatches.len(), 2);
    assert!(tree.semantic_mismatches.iter().any(|mismatch| {
        mismatch.handle.control_id == "mismatch-role"
            && mismatch.kind == SemanticMismatchKind::RoleMismatch
            && mismatch.declared_role == Some(ControlRole::Button)
            && mismatch.computed_role == ControlRole::Link
    }));
    assert!(tree.semantic_mismatches.iter().any(|mismatch| {
        mismatch.handle.control_id == "missing-name"
            && mismatch.kind == SemanticMismatchKind::MissingAccessibleName
    }));
}

#[test]
fn map_aria_role_covers_standard_and_custom_roles() {
    assert_eq!(map_aria_role("RootWebArea"), ControlRole::Window);
    assert_eq!(map_aria_role("button"), ControlRole::Button);
    assert_eq!(map_aria_role("StaticText"), ControlRole::Text);
    assert_eq!(map_aria_role("textbox"), ControlRole::TextInput);
    assert_eq!(map_aria_role(" "), ControlRole::Unknown);
    assert_eq!(
        map_aria_role("treegrid-custom"),
        ControlRole::Custom("treegrid-custom".to_owned())
    );
}

#[expect(
    clippy::too_many_lines,
    reason = "end-to-end Chromium integration test verifies discover, perform, observe, and close in one session"
)]
#[test]
fn live_chromium_web_inspection_session_discovers_performs_and_observes() {
    let launch_config = LaunchConfig::chromium()
        .headless(!foundation_browser::web::is_headful())
        .ctx(Ctx::host());

    if resolve_browser(&launch_config).is_err() {
        return;
    }

    let html_url = "data:text/html,\
        <!doctype html><html><body>\
        <h1 id='title'>Account Settings</h1>\
        <input id='username' aria-label='Username' value=''>\
        <input id='secret' type='password' aria-label='Password' value='s3cr3t-value'>\
        <button id='save' onclick=\"document.getElementById('status').textContent = 'Saved ' + document.getElementById('username').value;\">Save Changes</button>\
        <p id='status'>Idle</p>\
        </body></html>";

    let session_id = SessionId::new("live-web-session");
    let config = WebInspectionConfig::new(session_id.clone(), "main");
    let backend = WebInspectionBackend::launch(config, launch_config, Some(html_url.to_owned()))
        .expect("launch web inspection backend");
    let handler = Arc::new(SharedInspectionHandler::new(
        session_id,
        DriverLimits::default(),
        backend,
    ));
    let (session, runner) = in_process_session(Arc::clone(&handler));

    futures_lite::future::block_on(async {
        let client_future = async {
            let capabilities = session.capabilities().await.expect("read web capabilities");
            assert_eq!(capabilities.protocol_version, PROTOCOL_VERSION);
            assert_eq!(capabilities.source, WindowSource::Web);
            assert!(!capabilities.supports_foreground_activation);
            assert!(!capabilities.supports_hit_bounds);
            assert!(capabilities.supports_focus_order);

            // Focus the username field and verify discovery preserves focus.
            handler
                .backend()
                .eval("document.getElementById('username').focus()")
                .await
                .expect("focus username input");
            assert_eq!(
                handler
                    .backend()
                    .eval("document.activeElement.id")
                    .await
                    .expect("read activeElement before discover")
                    .as_str(),
                Some("username")
            );

            let tree = session
                .discover(Scope::window("main"))
                .await
                .expect("discover web controls");
            assert_eq!(tree.coordinates, CoordinateSpace::CssPixels);

            assert_eq!(
                handler
                    .backend()
                    .eval("document.activeElement.id")
                    .await
                    .expect("read activeElement after discover")
                    .as_str(),
                Some("username")
            );

            let secret = tree
                .nodes
                .iter()
                .find(|node| node.author_name.as_deref() == Some("secret"))
                .expect("password node");
            assert!(secret.redacted_value);

            let save = tree
                .nodes
                .iter()
                .find(|node| node.author_name.as_deref() == Some("save"))
                .expect("save button");
            assert_eq!(save.role, ControlRole::Button);
            assert!(matches!(save.accessibility_bounds, Fact::Measured(_)));
            assert_eq!(
                save.hit_bounds,
                Fact::Unknown(Unavailable::HitBoundsNotReported)
            );
            assert!(tree.focus_order.contains(&save.handle));

            // Type into the username input and click the save button.
            let type_receipt = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "username".to_owned(),
                    },
                    action: ActionInput::TypeText {
                        text: "alice".to_owned(),
                    },
                    preserve_foreground: true,
                })
                .await
                .expect("type username");
            assert!(type_receipt.foreground_preserved);
            assert_eq!(type_receipt.delivered_event_count, 5);
            assert!(type_receipt.view_revision > tree.view_revision);

            let click_receipt = session
                .perform(TargetedAction {
                    target: ActionTarget::Named {
                        window_name: "main".to_owned(),
                        author_name: "save".to_owned(),
                    },
                    action: ActionInput::Click,
                    preserve_foreground: true,
                })
                .await
                .expect("click save button");
            assert!(click_receipt.foreground_preserved);
            assert_eq!(click_receipt.delivered_event_count, 1);
            assert!(click_receipt.view_revision > type_receipt.view_revision);

            // Observe the updated document snapshot.
            let snapshot = session
                .observe(ObservationRequest {
                    window_name: "main".to_owned(),
                    rule_ids: Vec::new(),
                    evidence_families: vec![EvidenceFamily::TextAndOrder],
                    capture_scope: None,
                    limits: DriverLimits::default(),
                    include_accessibility_tree: true,
                })
                .await
                .expect("observe web snapshot");
            assert_eq!(snapshot.version, SNAPSHOT_VERSION);
            assert_eq!(snapshot.surface, "browser");
            assert_eq!(snapshot.target, "main");
            let heading_check = evaluate("skipped-heading", &snapshot, &RuleSettings::default());
            assert_ne!(heading_check.status, Status::NotApplicable);
            assert_eq!(heading_check.status, Status::Pass);
            let em_dash_check = evaluate("em-dash-overuse", &snapshot, &RuleSettings::default());
            assert_ne!(em_dash_check.status, Status::NotApplicable);
            assert_eq!(em_dash_check.status, Status::Pass);
            let headings = snapshot.headings.expect("web headings");
            assert_eq!(headings.len(), 1);
            assert_eq!(headings[0].text, "Account Settings");
            assert_eq!(headings[0].level, 1);
            let body_copy = snapshot.body_copy.expect("web body copy");
            assert!(
                body_copy.text.contains("Saved alice"),
                "expected updated status text, got: {}",
                body_copy.text
            );

            session.close().await.expect("close web inspection session");
            assert!(handler.is_disconnected());
        };

        futures_lite::future::zip(runner.run(), client_future).await;
    });
}

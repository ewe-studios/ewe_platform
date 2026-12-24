//! Integration and contract tests for the web inspection adapter.

use std::collections::BTreeMap;
use std::sync::Arc;

use foundation_browser::{
    resolve_browser, AccessibilityNode, AccessibilityState, AccessibilityTree, LaunchConfig, Rect,
    SnapshotDom, SnapshotElement, SnapshotElementMetrics,
};
use foundation_context::Ctx;
use foundation_inspect::shared::{evaluate, RuleSettings, Status, SNAPSHOT_VERSION};
use foundation_inspect::window::{Bounds, CoordinateSpace, Fact, Unavailable, WindowSource};
use foundation_ui::inspection::web::{
    convert_accessibility_tree, map_aria_role, snapshot_from_dom, WebInspectionBackend,
    WebInspectionConfig,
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

fn dom_element(id: u32, tag: &str, parent_id: Option<u32>, own_text: &str) -> SnapshotElement {
    SnapshotElement {
        id,
        tag: tag.to_owned(),
        namespace: "http://www.w3.org/1999/xhtml".to_owned(),
        parent_id,
        own_text: own_text.to_owned(),
        visible: Some(true),
        ..SnapshotElement::default()
    }
}

fn styles_map(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
    entries
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

fn sample_rich_snapshot_dom() -> SnapshotDom {
    let mut html_el = dom_element(1, "html", None, "");
    html_el.child_ids = vec![2];
    html_el.metrics = SnapshotElementMetrics {
        scroll_width: 1400.0,
        ..SnapshotElementMetrics::default()
    };
    html_el.styles = styles_map(&[("overflowX", "hidden")]);

    let mut body_el = dom_element(2, "body", Some(1), "");
    body_el.child_ids = vec![3, 4, 5, 6, 7, 8, 9];

    let mut h1 = dom_element(3, "h1", Some(2), "Primary Heading");
    h1.attributes.push(("id".to_owned(), "hero-h1".to_owned()));
    h1.rect = Some(rect(24.0, 20.0, 600.0, 64.0));
    h1.styles = styles_map(&[
        ("fontFamily", "\"Inter\", sans-serif"),
        ("fontSize", "36px"),
        ("fontWeight", "700"),
        ("fontStyle", "normal"),
    ]);

    let mut hidden_h2 = dom_element(4, "h2", Some(2), "Hidden Level");
    hidden_h2.styles = styles_map(&[("display", "none")]);

    let mut h3 = dom_element(5, "h3", Some(2), "Skipped Section");
    h3.rect = Some(rect(24.0, 120.0, 400.0, 32.0));
    h3.styles = styles_map(&[
        ("fontFamily", "\"Inter\", sans-serif"),
        ("fontSize", "24px"),
        ("fontWeight", "600"),
    ]);

    let mut mockup_box = dom_element(6, "div", Some(2), "");
    mockup_box
        .attributes
        .push(("class".to_owned(), "device-mockup".to_owned()));
    mockup_box.child_ids = vec![10];

    let mockup_h4 = dom_element(10, "h4", Some(6), "Mockup Title");

    let mut footer = dom_element(7, "footer", Some(2), "");
    footer
        .attributes
        .push(("id".to_owned(), "site-footer".to_owned()));
    footer.child_ids = vec![11];

    let footer_h4 = dom_element(11, "h4", Some(7), "Footer Links");

    let mut tiny_p = dom_element(
        8,
        "p",
        Some(2),
        "This body paragraph is rendered below the twelve pixel reading floor.",
    );
    tiny_p.attributes.push(("id".to_owned(), "fine".to_owned()));
    tiny_p.rect = Some(rect(24.0, 180.0, 320.0, 48.0));
    tiny_p.styles = styles_map(&[
        ("fontFamily", "\"Inter\", sans-serif"),
        ("fontSize", "10px"),
        ("fontWeight", "400"),
        ("lineHeight", "12px"),
        ("letterSpacing", "-1.2px"),
        ("textTransform", "uppercase"),
        ("textAlign", "justify"),
        ("paddingTop", "12px"),
    ]);

    let mut list_item = dom_element(9, "li", Some(2), "Latency — low overhead for local checks");
    list_item.rect = Some(rect(24.0, 240.0, 320.0, 24.0));

    SnapshotDom {
        version: 1,
        hostname: "example.test".to_owned(),
        inner_width: 1280.0,
        inner_height: 800.0,
        scroll_y: 40.0,
        document_element_id: Some(1),
        body_id: Some(2),
        body_inner_text: Some(
            "One — two — three — four — five — six — seven — eight — nine — ten.".to_owned(),
        ),
        elements: vec![
            html_el, body_el, h1, hidden_h2, h3, mockup_box, mockup_h4, footer, footer_h4, tiny_p,
            list_item,
        ],
        truncated: false,
        truncation_reason: None,
        ..SnapshotDom::default()
    }
}

#[test]
fn snapshot_from_dom_extracts_headings_body_typography_and_geometry() {
    let dom = sample_rich_snapshot_dom();

    let snapshot = snapshot_from_dom(&dom, "main");
    assert_eq!(snapshot.version, SNAPSHOT_VERSION);
    assert_eq!(snapshot.surface, "browser");
    assert_eq!(snapshot.target, "main");
    assert_eq!(snapshot.document.as_deref(), Some("example.test"));
    assert_eq!(snapshot.notes, Vec::<String>::new());

    let headings = snapshot.headings.as_ref().expect("headings");
    assert_eq!(headings.len(), 3);
    assert_eq!(headings[0].identity, "hero-h1");
    assert_eq!(headings[0].level, 1);
    assert_eq!(headings[1].level, 3);
    assert_eq!(headings[1].footer, None);
    assert_eq!(headings[2].level, 4);
    assert_eq!(headings[2].footer.as_deref(), Some("site-footer"));

    let body_copy = snapshot.body_copy.as_ref().expect("body copy");
    assert_eq!(body_copy.separator_count, 1);
    assert_eq!(body_copy.truncated_reason, None);

    let typography = snapshot.typography.as_deref().expect("typography");
    assert_eq!(typography.hostname.as_deref(), Some("example.test"));
    assert_ne!(typography.micro_text.as_deref().unwrap_or_default(), []);
    assert_ne!(typography.tracking.as_deref().unwrap_or_default(), []);
    assert_ne!(typography.leading.as_deref().unwrap_or_default(), []);
    assert_ne!(typography.casing.as_deref().unwrap_or_default(), []);
    assert_ne!(typography.justified.as_deref().unwrap_or_default(), []);

    let geometry = snapshot.geometry.as_deref().expect("geometry");
    assert_eq!(geometry.viewport_width_px, Some(1280.0));
    assert_eq!(geometry.viewport_height_px, Some(800.0));
    assert_eq!(geometry.scroll_y_px, Some(40.0));
    assert_eq!(geometry.prose_edges.as_ref().map(Vec::len), Some(2));
    let overflow = geometry.page_overflow.as_ref().expect("page overflow");
    assert!((overflow.overflow_px - 120.0).abs() < f64::EPSILON);
    assert!(overflow.is_cut_off);

    let settings = RuleSettings::default();
    assert_eq!(
        evaluate("skipped-heading", &snapshot, &settings).status,
        Status::Fail
    );
    assert_eq!(
        evaluate("em-dash-overuse", &snapshot, &settings).status,
        Status::Advisory
    );
    assert_eq!(
        evaluate("tiny-text", &snapshot, &settings).status,
        Status::Fail
    );
}

#[test]
fn snapshot_from_dom_preserves_truncation_without_false_passes() {
    let dom = SnapshotDom {
        version: 1,
        hostname: "example.test".to_owned(),
        inner_width: 1280.0,
        inner_height: 800.0,
        body_inner_text: Some("Short clean text.".to_owned()),
        elements: vec![dom_element(1, "h1", None, "Title")],
        truncated: true,
        truncation_reason: Some("element cap reached".to_owned()),
        ..SnapshotDom::default()
    };

    let snapshot = snapshot_from_dom(&dom, "main");
    assert!(snapshot
        .notes
        .iter()
        .any(|note| note.contains("element cap reached")));
    assert!(snapshot.headings.is_none());
    assert_eq!(
        snapshot
            .body_copy
            .as_ref()
            .and_then(|copy| copy.truncated_reason.as_deref()),
        Some("element cap reached")
    );
    assert_eq!(
        snapshot
            .typography
            .as_deref()
            .and_then(|typography| typography.truncated_reason.as_deref()),
        Some("element cap reached")
    );
    assert_eq!(
        snapshot
            .geometry
            .as_deref()
            .and_then(|geometry| geometry.truncated_reason.as_deref()),
        Some("element cap reached")
    );

    let settings = RuleSettings::default();
    assert_eq!(
        evaluate("skipped-heading", &snapshot, &settings).status,
        Status::Unknown
    );
    assert_eq!(
        evaluate("em-dash-overuse", &snapshot, &settings).status,
        Status::Unknown
    );
    assert_eq!(
        evaluate("tiny-text", &snapshot, &settings).status,
        Status::Unknown
    );
    assert_eq!(
        evaluate("body-text-viewport-edge", &snapshot, &settings).status,
        Status::Unknown
    );
}

#[test]
fn live_chromium_snapshot_dom_evaluates_headings_em_dashes_and_tiny_text() {
    let launch_config = LaunchConfig::chromium()
        .headless(!foundation_browser::web::is_headful())
        .ctx(Ctx::host());

    if resolve_browser(&launch_config).is_err() {
        return;
    }

    let html_url = "data:text/html;charset=utf-8,\
        <!doctype html><html><body style='margin:24px;font-family:sans-serif;'>\
        <h1 id='title'>Main Title</h1>\
        <h3 id='skipped'>Skipped Heading Level</h3>\
        <p id='dashes'>Alpha %E2%80%94 beta %E2%80%94 gamma %E2%80%94 delta %E2%80%94 epsilon %E2%80%94 zeta %E2%80%94 eta %E2%80%94 theta %E2%80%94 iota.</p>\
        <p id='tiny' style='font-size:10px;'>This paragraph is intentionally rendered below twelve pixels for tiny text detection.</p>\
        </body></html>";

    let session_id = SessionId::new("live-snapshot-dom-rules");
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
            let snapshot = session
                .observe(ObservationRequest {
                    window_name: "main".to_owned(),
                    rule_ids: Vec::new(),
                    evidence_families: vec![
                        EvidenceFamily::TextAndOrder,
                        EvidenceFamily::Typography,
                        EvidenceFamily::Geometry,
                    ],
                    capture_scope: None,
                    limits: DriverLimits::default(),
                    include_accessibility_tree: false,
                })
                .await
                .expect("observe rich web snapshot");

            let settings = RuleSettings::default();
            let heading_check = evaluate("skipped-heading", &snapshot, &settings);
            assert_eq!(heading_check.status, Status::Fail);

            let em_dash_check = evaluate("em-dash-overuse", &snapshot, &settings);
            assert_eq!(em_dash_check.status, Status::Advisory);

            let tiny_text_check = evaluate("tiny-text", &snapshot, &settings);
            assert_eq!(tiny_text_check.status, Status::Fail);

            let geometry = snapshot.geometry.as_deref().expect("live geometry");
            assert!(geometry.viewport_width_px.is_some_and(|w| w > 0.0));
            assert!(geometry.viewport_height_px.is_some_and(|h| h > 0.0));
            assert_ne!(geometry.prose_edges.as_deref().unwrap_or_default(), []);

            session.close().await.expect("close web inspection session");
        };

        futures_lite::future::zip(runner.run(), client_future).await;
    });
}

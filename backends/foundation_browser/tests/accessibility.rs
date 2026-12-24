//! Contract and live browser tests for Chrome `DevTools` Protocol (CDP) accessibility discovery.

use std::collections::HashMap;

use foundation_browser::{
    extract_dom_metadata, parse_cdp_ax_tree, AccessibilityLimits, BrowserError, DomNodeMetadata,
    Rect,
};
use serde_json::json;

#[test]
fn accessibility_limits_defaults_and_overrides() {
    let defaults = AccessibilityLimits::default();
    assert_eq!(defaults.max_nodes, 4_096);
    assert_eq!(defaults.max_depth, 64);

    let custom = AccessibilityLimits::new()
        .with_max_nodes(128)
        .with_max_depth(8);
    assert_eq!(custom.max_nodes, 128);
    assert_eq!(custom.max_depth, 8);
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "integration contract test verifies one complete CDP payload end to end"
)]
fn parse_cdp_ax_tree_extracts_hierarchy_states_focus_order_and_redaction() {
    let dom_doc = json!({
        "root": {
            "nodeType": 9,
            "children": [
                {
                    "nodeType": 1,
                    "backendNodeId": 100,
                    "attributes": ["id", "app-root"],
                    "children": [
                        {
                            "nodeType": 1,
                            "backendNodeId": 101,
                            "attributes": ["id", "save-btn", "role", "button", "tabindex", "0"]
                        },
                        {
                            "nodeType": 1,
                            "backendNodeId": 102,
                            "attributes": ["id", "secret-input", "type", "password", "tabindex", "1"]
                        },
                        {
                            "nodeType": 1,
                            "backendNodeId": 103,
                            "attributes": ["id", "notes-input", "type", "text"]
                        },
                        {
                            "nodeType": 1,
                            "backendNodeId": 104,
                            "attributes": ["id", "agree-check", "type", "checkbox"]
                        },
                        {
                            "nodeType": 1,
                            "backendNodeId": 105,
                            "attributes": ["id", "menu-box", "role", "listbox"]
                        },
                        {
                            "nodeType": 1,
                            "backendNodeId": 106,
                            "attributes": ["id", "opt-2", "role", "option"]
                        },
                        {
                            "nodeType": 1,
                            "backendNodeId": 107,
                            "attributes": ["id", "disabled-btn"]
                        },
                        {
                            "nodeType": 1,
                            "backendNodeId": 108,
                            "attributes": ["id", "hidden-btn"]
                        }
                    ]
                }
            ]
        }
    });

    let mut dom_meta = extract_dom_metadata(&dom_doc);
    if let Some(meta) = dom_meta.get_mut(&101) {
        meta.bounds = Some(Rect {
            x: 10.0,
            y: 20.0,
            width: 80.0,
            height: 32.0,
        });
    }

    let cdp_payload = json!({
        "nodes": [
            {
                "nodeId": "1",
                "ignored": false,
                "role": { "type": "role", "value": "RootWebArea" },
                "name": { "type": "computedString", "value": "Demo Page" },
                "backendDOMNodeId": 100,
                "childIds": ["2", "3", "4", "5", "6", "8", "9"]
            },
            {
                "nodeId": "2",
                "parentId": "1",
                "ignored": false,
                "role": { "type": "role", "value": "button" },
                "name": { "type": "computedString", "value": "Save" },
                "backendDOMNodeId": 101,
                "properties": [
                    { "name": "focusable", "value": { "type": "boolean", "value": true } },
                    { "name": "expanded", "value": { "type": "booleanOrUndefined", "value": false } }
                ]
            },
            {
                "nodeId": "3",
                "parentId": "1",
                "ignored": false,
                "role": { "type": "role", "value": "textbox" },
                "name": { "type": "computedString", "value": "Password" },
                "value": { "type": "string", "value": "super-secret" },
                "backendDOMNodeId": 102,
                "properties": [
                    { "name": "focusable", "value": { "type": "boolean", "value": true } }
                ]
            },
            {
                "nodeId": "4",
                "parentId": "1",
                "ignored": false,
                "role": { "type": "role", "value": "textbox" },
                "name": { "type": "computedString", "value": "Notes" },
                "value": { "type": "string", "value": "hello" },
                "backendDOMNodeId": 103,
                "properties": [
                    { "name": "focusable", "value": { "type": "boolean", "value": true } }
                ]
            },
            {
                "nodeId": "5",
                "parentId": "1",
                "ignored": false,
                "role": { "type": "role", "value": "checkbox" },
                "name": { "type": "computedString", "value": "Agree" },
                "backendDOMNodeId": 104,
                "properties": [
                    { "name": "focusable", "value": { "type": "boolean", "value": true } },
                    { "name": "checked", "value": { "type": "tristate", "value": "true" } }
                ]
            },
            {
                "nodeId": "6",
                "parentId": "1",
                "ignored": false,
                "role": { "type": "role", "value": "listbox" },
                "name": { "type": "computedString", "value": "Choices" },
                "backendDOMNodeId": 105,
                "childIds": ["7"],
                "properties": [
                    { "name": "focusable", "value": { "type": "boolean", "value": true } },
                    { "name": "focused", "value": { "type": "boolean", "value": true } },
                    {
                        "name": "activedescendant",
                        "value": {
                            "type": "idref",
                            "relatedNodes": [{ "backendDOMNodeId": 106, "idref": "opt-2" }]
                        }
                    }
                ]
            },
            {
                "nodeId": "7",
                "parentId": "6",
                "ignored": false,
                "role": { "type": "role", "value": "option" },
                "name": { "type": "computedString", "value": "Second" },
                "backendDOMNodeId": 106,
                "properties": [
                    { "name": "selected", "value": { "type": "boolean", "value": true } }
                ]
            },
            {
                "nodeId": "8",
                "parentId": "1",
                "ignored": false,
                "role": { "type": "role", "value": "button" },
                "name": { "type": "computedString", "value": "Disabled" },
                "backendDOMNodeId": 107,
                "properties": [
                    { "name": "focusable", "value": { "type": "boolean", "value": true } },
                    { "name": "disabled", "value": { "type": "boolean", "value": true } }
                ]
            },
            {
                "nodeId": "9",
                "parentId": "1",
                "ignored": false,
                "role": { "type": "role", "value": "button" },
                "name": { "type": "computedString", "value": "Hidden" },
                "backendDOMNodeId": 108,
                "properties": [
                    { "name": "focusable", "value": { "type": "boolean", "value": true } },
                    { "name": "hidden", "value": { "type": "boolean", "value": true } }
                ]
            }
        ]
    });

    let tree = parse_cdp_ax_tree(&cdp_payload, &dom_meta, &AccessibilityLimits::default())
        .expect("parse CDP accessibility tree");

    assert!(!tree.truncated);
    assert_eq!(tree.nodes.len(), 9);
    assert_eq!(tree.active_descendant.as_deref(), Some("7"));

    // Positive tabindex ("3" with tabindex=1) precedes sequential focusable controls.
    // Disabled ("8") and hidden ("9") controls are excluded from focus order.
    assert_eq!(tree.focus_order, vec!["3", "2", "4", "5", "6"]);

    let save = tree
        .nodes
        .iter()
        .find(|n| n.node_id == "2")
        .expect("save button");
    assert_eq!(save.parent_id.as_deref(), Some("1"));
    assert_eq!(save.author_id.as_deref(), Some("save-btn"));
    assert_eq!(save.role, "button");
    assert_eq!(save.declared_role.as_deref(), Some("button"));
    assert_eq!(save.accessible_name, "Save");
    assert!(save.state.enabled);
    assert!(!save.state.disabled);
    assert_eq!(save.state.expanded, Some(false));
    assert_eq!(
        save.bounds,
        Some(Rect {
            x: 10.0,
            y: 20.0,
            width: 80.0,
            height: 32.0,
        })
    );

    let password = tree
        .nodes
        .iter()
        .find(|n| n.node_id == "3")
        .expect("password input");
    assert!(password.redacted_value, "password input must be redacted");
    assert_eq!(
        password.value, None,
        "password value must never be returned"
    );
    assert_eq!(password.accessible_name, "Password");

    let notes = tree
        .nodes
        .iter()
        .find(|n| n.node_id == "4")
        .expect("notes input");
    assert!(!notes.redacted_value);
    assert_eq!(notes.value.as_deref(), Some("hello"));

    let agree = tree
        .nodes
        .iter()
        .find(|n| n.node_id == "5")
        .expect("agree checkbox");
    assert_eq!(agree.state.checked, Some(true));

    let option = tree
        .nodes
        .iter()
        .find(|n| n.node_id == "7")
        .expect("selected option");
    assert_eq!(option.parent_id.as_deref(), Some("6"));
    assert_eq!(option.state.selected, Some(true));

    let disabled = tree
        .nodes
        .iter()
        .find(|n| n.node_id == "8")
        .expect("disabled button");
    assert!(!disabled.state.enabled);
    assert!(disabled.state.disabled);

    let hidden = tree
        .nodes
        .iter()
        .find(|n| n.node_id == "9")
        .expect("hidden button");
    assert!(hidden.state.hidden);
}

#[test]
fn parse_cdp_ax_tree_enforces_max_nodes_and_max_depth() {
    let payload = json!({
        "nodes": [
            {
                "nodeId": "root",
                "role": { "value": "RootWebArea" },
                "name": { "value": "Root" },
                "childIds": ["child-1", "child-2"]
            },
            {
                "nodeId": "child-1",
                "parentId": "root",
                "role": { "value": "group" },
                "name": { "value": "Group 1" },
                "childIds": ["grandchild-1"]
            },
            {
                "nodeId": "grandchild-1",
                "parentId": "child-1",
                "role": { "value": "button" },
                "name": { "value": "Deep Button" }
            },
            {
                "nodeId": "child-2",
                "parentId": "root",
                "role": { "value": "button" },
                "name": { "value": "Second Child" }
            }
        ]
    });

    let empty_meta: HashMap<i64, DomNodeMetadata> = HashMap::new();

    // Limit depth to 1: root (depth 0) + child-1 (depth 1) + child-2 (depth 1), skipping grandchild-1 (depth 2).
    let depth_limited = parse_cdp_ax_tree(
        &payload,
        &empty_meta,
        &AccessibilityLimits::new().with_max_depth(1),
    )
    .expect("parse depth-limited tree");
    assert!(depth_limited.truncated);
    let ids: Vec<&str> = depth_limited
        .nodes
        .iter()
        .map(|n| n.node_id.as_str())
        .collect();
    assert_eq!(ids, vec!["root", "child-1", "child-2"]);

    // Limit nodes to 2: root + child-1 only.
    let node_limited = parse_cdp_ax_tree(
        &payload,
        &empty_meta,
        &AccessibilityLimits::new().with_max_nodes(2),
    )
    .expect("parse node-limited tree");
    assert!(node_limited.truncated);
    let ids: Vec<&str> = node_limited
        .nodes
        .iter()
        .map(|n| n.node_id.as_str())
        .collect();
    assert_eq!(ids, vec!["root", "child-1"]);
}

#[test]
fn parse_cdp_ax_tree_rejects_missing_nodes_array() {
    let err = parse_cdp_ax_tree(&json!({}), &HashMap::new(), &AccessibilityLimits::default())
        .expect_err("missing nodes array must error");
    assert!(matches!(err, BrowserError::Protocol { .. }));
}

#[cfg(feature = "browser-tests")]
#[test]
fn live_chromium_observe_accessibility_preserves_focus_and_redacts_password() {
    use foundation_browser::{BrowserDriver, LaunchConfig};
    use foundation_context::Ctx;

    let driver = BrowserDriver::launch(
        LaunchConfig::chromium()
            .headless(!foundation_browser::web::is_headful())
            .ctx(Ctx::host()),
    )
    .expect("launch Chromium");
    let page = driver.new_page().expect("attach a page");
    page.goto(
        "data:text/html,\
         <h1 id='title'>Account Settings</h1>\
         <input id='username' aria-label='Username' value='alice'>\
         <input id='secret' type='password' aria-label='Password' value='s3cr3t-value'>\
         <button id='save'>Save Changes</button>",
    )
    .expect("navigate to accessibility fixture");

    // Focus the username input before discovery and verify discovery does not change focus.
    page.eval("document.getElementById('username').focus()")
        .expect("focus username input");
    assert_eq!(
        page.eval("document.activeElement.id")
            .expect("read activeElement before")
            .as_str(),
        Some("username")
    );

    let tree = page
        .observe_accessibility(&AccessibilityLimits::default())
        .expect("observe accessibility tree");

    // Focus must remain unchanged after discovery.
    assert_eq!(
        page.eval("document.activeElement.id")
            .expect("read activeElement after")
            .as_str(),
        Some("username")
    );

    let heading = tree
        .nodes
        .iter()
        .find(|n| n.author_id.as_deref() == Some("title"))
        .expect("heading node");
    assert_eq!(heading.role, "heading");
    assert_eq!(heading.accessible_name, "Account Settings");
    assert!(
        heading.bounds.is_some(),
        "visible heading should have bounds"
    );

    let username = tree
        .nodes
        .iter()
        .find(|n| n.author_id.as_deref() == Some("username"))
        .expect("username input node");
    assert!(username.state.focused);
    assert!(!username.redacted_value);

    let password = tree
        .nodes
        .iter()
        .find(|n| n.author_id.as_deref() == Some("secret"))
        .expect("password input node");
    assert!(password.redacted_value, "password input must be redacted");
    assert_eq!(password.value, None);
    assert_eq!(password.accessible_name, "Password");

    let save = tree
        .nodes
        .iter()
        .find(|n| n.author_id.as_deref() == Some("save"))
        .expect("save button node");
    assert_eq!(save.role, "button");
    assert_eq!(save.accessible_name, "Save Changes");
    assert!(save.focusable);
    assert!(save.bounds.is_some(), "visible button should have bounds");
    assert!(
        tree.focus_order.contains(&save.node_id),
        "save button must appear in focus order"
    );
}

//! Verify Toolbar, `NativeMenu`, `Settings`, and `AppMenuBar` on real stateless signed wire sessions.

use std::collections::BTreeMap;

use foundation_core::valtron::valtron_test;
use foundation_ui_native::EventInput;
use foundation_ui_wire::{
    read_frame, reference::RefStore, writer::ClientCaps, ErrorCode, MountSurface, Platform,
    WireLimits,
};
use serde_json::Value;

use super::{
    error_code, named, named_action_at, signed_action, Connection, Panel, SessionConfig,
    SessionServer,
};

struct Session {
    panel: Panel,
    frames: Vec<Vec<u8>>,
}

impl Session {
    async fn open(name: &str) -> Self {
        let panel = Panel::open(name).await;
        let frames = vec![panel.frame.clone()];
        Self { panel, frames }
    }

    fn signed_input(&self, name: &str) -> EventInput {
        let control = named(&self.panel.view, name);
        let target_id = u32::try_from(control["id"].as_u64().unwrap()).unwrap();
        let snapshot: Value = serde_json::from_str(&self.panel.view.snapshot_json()).unwrap();
        let nodes = snapshot["nodes"].as_array().unwrap();
        let mut parent_of = BTreeMap::new();
        for node in nodes {
            let pid = u32::try_from(node["id"].as_u64().unwrap()).unwrap();
            if let Some(children) = node["children"].as_array() {
                for child in children {
                    if let Some(cid) = child.as_u64().and_then(|v| u32::try_from(v).ok()) {
                        parent_of.insert(cid, pid);
                    }
                }
            }
        }
        let mut candidates = vec![target_id];
        let mut current = target_id;
        while let Some(&parent) = parent_of.get(&current) {
            candidates.push(parent);
            current = parent;
        }
        for frame_bytes in self.frames.iter().rev() {
            let frame = read_frame(frame_bytes, &WireLimits::default()).unwrap();
            let messages = frame.kind_as_frame_message().unwrap().messages().unwrap();
            for &candidate in &candidates {
                if let Some(state) = messages
                    .iter()
                    .filter_map(|message| message.operation()?.ui_as_place()?.operations())
                    .flat_map(|operations| operations.iter())
                    .filter_map(|operation| operation.ui_as_attach_state())
                    .find(|state| state.root_node() == candidate)
                {
                    let mut event = EventInput::receiving_view();
                    event.node_id = target_id;
                    event.state = state.state().unwrap().bytes().to_vec();
                    return event;
                }
            }
        }
        panic!("Attach the signed document to {name} or an ancestor");
    }

    async fn dispatch(&mut self, name: &str, event_name: &str, value: &str, checked: bool) {
        let control = named(&self.panel.view, name);
        let key = match event_name {
            "change" => "CHANGE",
            "submit" => "SUBMIT",
            _ => "TAP",
        };
        let reference = control["actions"][key]
            .as_str()
            .unwrap_or_else(|| panic!("Missing {key} action on {name}"));
        let mut event = self.signed_input(name);
        event.event_name = event_name.into();
        event.value = value.into();
        event.checked = checked;
        let reply = self
            .panel
            .server
            .dispatch_request(&self.panel.connection, signed_action(reference, event))
            .await;
        assert!(
            self.panel.view.receive(&reply),
            "Apply {event_name} on {name}"
        );
        self.frames.push(reply);
    }

    async fn tap(&mut self, name: &str) {
        let value = named(&self.panel.view, name)["props"]["VALUE"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        self.dispatch(name, "tap", &value, false).await;
    }

    async fn change(&mut self, name: &str, value: &str, checked: bool) {
        self.dispatch(name, "change", value, checked).await;
    }
}

#[valtron_test]
async fn signed_toolbar_preserves_independent_formatting_pickers_and_search() {
    let mut session = Session::open("Toolbar").await;
    assert_eq!(named(&session.panel.view, "panel-title")["text"], "Toolbar");
    assert_eq!(
        named(&session.panel.view, "toolbar-bold")["props"]["CHECKED"],
        "true"
    );
    assert_eq!(
        named(&session.panel.view, "toolbar-font-label")["text"],
        "Inter"
    );
    assert_eq!(
        named(&session.panel.view, "toolbar-market-label")["text"],
        "All markets"
    );

    session.change("toolbar-italic", "true", true).await;
    assert_eq!(
        named(&session.panel.view, "toolbar-bold")["props"]["CHECKED"],
        "true"
    );
    assert_eq!(
        named(&session.panel.view, "toolbar-italic")["props"]["CHECKED"],
        "true"
    );

    session.tap("toolbar-font-trigger").await;
    session.tap("toolbar-font-georgia").await;
    assert_eq!(
        named(&session.panel.view, "toolbar-font-label")["text"],
        "Georgia"
    );

    session.tap("toolbar-market-trigger").await;
    session.tap("toolbar-market-hk").await;
    assert_eq!(
        named(&session.panel.view, "toolbar-market-label")["text"],
        "Hong Kong"
    );

    session.change("toolbar-search", "AAPL", false).await;
    assert_eq!(
        named(&session.panel.view, "toolbar-search")["props"]["VALUE"],
        "AAPL"
    );

    session.tap("toolbar-size").await;
    session.tap("toolbar-size-xsmall").await;
    assert_eq!(
        named(&session.panel.view, "toolbar-size")["text"],
        "Size: XSmall"
    );
    assert_eq!(
        named(&session.panel.view, "toolbar-font-label")["text"],
        "Georgia"
    );
    assert_eq!(
        named(&session.panel.view, "toolbar-market-label")["text"],
        "Hong Kong"
    );
}

#[valtron_test]
async fn signed_native_menu_shares_word_wrap_and_keeps_disabled_item_inert() {
    let mut session = Session::open("NativeMenu").await;
    assert_eq!(
        named(&session.panel.view, "panel-title")["text"],
        "NativeMenu"
    );

    session.tap("nm-dropdown-trigger").await;
    assert_eq!(
        named(&session.panel.view, "nm-item-disabled-item")["props"]["ENABLED"],
        "false"
    );
    assert!(named(&session.panel.view, "nm-item-disabled-item")["actions"]["TAP"].is_null());
    assert_eq!(
        named(&session.panel.view, "nm-item-word-wrap-check")["props"]["SOURCE"],
        "/explorer-media/check.svg"
    );

    session.tap("nm-item-word-wrap").await;
    let closed: Value = serde_json::from_str(&session.panel.view.snapshot_json()).unwrap();
    assert!(closed["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .all(|node| node["props"]["ID"] != "nm-popup"));

    session.tap("nm-builder-trigger").await;
    let reopened: Value = serde_json::from_str(&session.panel.view.snapshot_json()).unwrap();
    assert!(reopened["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .all(|node| node["props"]["ID"] != "nm-item-word-wrap-check"));

    session.tap("nm-item-open-recent").await;
    session.tap("nm-item-more").await;
    assert_eq!(
        named(&session.panel.view, "nm-item-project-c-label")["text"],
        "project-c"
    );
    session.tap("nm-item-project-c").await;
}

#[valtron_test]
async fn signed_settings_navigates_searches_edits_and_resets() {
    let mut session = Session::open("Settings").await;
    assert_eq!(
        named(&session.panel.view, "panel-title")["text"],
        "Settings"
    );
    assert_eq!(
        named(&session.panel.view, "settings-showing-status")["text"],
        "Showing: General"
    );
    assert_eq!(
        named(&session.panel.view, "settings-group-variant-trigger")["text"],
        "Outline"
    );
    assert_eq!(
        named(&session.panel.view, "settings-font-size")["props"]["VALUE"],
        "14"
    );

    session.tap("settings-open-general-font").await;
    session.tap("settings-font-size-increase").await;
    assert_eq!(
        named(&session.panel.view, "settings-font-size")["props"]["VALUE"],
        "15"
    );

    session.tap("settings-search-update").await;
    assert_eq!(
        named(&session.panel.view, "settings-showing-status")["text"],
        "Showing: Software Update"
    );
    assert_eq!(
        named(&session.panel.view, "settings-enable-notifications")["props"]["CHECKED"],
        "true"
    );
    assert_eq!(
        named(&session.panel.view, "settings-updates-auto-update")["props"]["CHECKED"],
        "true"
    );

    session
        .change("settings-updates-auto-update", "false", false)
        .await;
    assert_eq!(
        named(&session.panel.view, "settings-updates-auto-update")["props"]["CHECKED"],
        "false"
    );
    assert_eq!(
        named(&session.panel.view, "settings-enable-notifications")["props"]["CHECKED"],
        "true"
    );

    session.tap("settings-reset-all").await;
    assert_eq!(
        named(&session.panel.view, "settings-updates-auto-update")["props"]["CHECKED"],
        "true"
    );

    session.change("settings-search", "", false).await;
    assert_eq!(
        named(&session.panel.view, "settings-showing-status")["text"],
        "Showing: General"
    );
    assert_eq!(
        named(&session.panel.view, "settings-font-size")["props"]["VALUE"],
        "15"
    );
}

#[valtron_test]
async fn signed_app_menu_bar_updates_locale_theme_and_catalog_section() {
    let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
    let connection = Connection::stateless(
        ClientCaps::native_current(Platform::Desktop),
        MountSurface::Native,
        7,
    );
    let mut view = RefStore::new();
    let catalog = server
        .dispatch(&connection, "server:component_catalog", None)
        .await;
    assert!(view.receive(&catalog));

    let docs = named(&view, "app-menu-documentation");
    assert_eq!(docs["props"]["ENABLED"], "false");
    assert!(docs["actions"]["TAP"].is_null());

    let french = named_action_at(&server, &connection, &view, "app-menu-language-fr").await;
    assert!(view.receive(&french));
    assert_eq!(
        named(&view, "app-menu-language-fr")["props"]["CHECKED"],
        "true"
    );
    assert_eq!(named(&view, "component-catalog")["props"]["LANG"], "fr");

    let dark = named_action_at(&server, &connection, &view, "app-menu-appearance-dark").await;
    assert!(view.receive(&dark));
    assert_eq!(
        named(&view, "app-menu-appearance-dark")["props"]["CHECKED"],
        "true"
    );
    assert_eq!(
        named(&view, "app-menu-language-fr")["props"]["CHECKED"],
        "true"
    );
    assert_eq!(named(&view, "component-catalog")["props"]["LANG"], "fr");
    let shell_classes = named(&view, "component-catalog")["props"]["UTILITY_CLASSES"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(shell_classes
        .split_whitespace()
        .any(|c| c == "gallery-opposite"));

    let stories = named_action_at(&server, &connection, &view, "catalog-stories").await;
    assert!(view.receive(&stories));
    assert_eq!(named(&view, "catalog-stories")["props"]["CHECKED"], "true");
    assert_eq!(named(&view, "catalog-stories")["text"], "Scénarios");

    let open = named_action_at(&server, &connection, &view, "app-menu-open").await;
    assert!(view.receive(&open));
    assert_eq!(
        named(&view, "catalog-components")["props"]["CHECKED"],
        "true"
    );
    assert_eq!(named(&view, "catalog-components")["text"], "Composants");

    // Tampered signed state on an Explorer panel fails with StateRejected.
    let other = Session::open("Settings").await;
    let mut bad = other.signed_input("settings-open-general-font");
    bad.event_name = "tap".into();
    bad.value = "settings-open-general-font".into();
    bad.state[0] ^= 0xff;
    let action = named(&other.panel.view, "settings-open-general-font")["actions"]["TAP"]
        .as_str()
        .unwrap()
        .to_owned();
    let rejected = other
        .panel
        .server
        .dispatch_request(&other.panel.connection, signed_action(&action, bad))
        .await;
    assert_eq!(error_code(&rejected), ErrorCode::StateRejected);
    let invalid = server
        .dispatch(&connection, "server:app_menu_open", Some((1, "invalid")))
        .await;
    assert_eq!(error_code(&invalid), ErrorCode::InvalidInput);
}

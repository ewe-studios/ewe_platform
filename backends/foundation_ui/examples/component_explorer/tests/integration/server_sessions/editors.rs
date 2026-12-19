//! Check the editor documents that the server sends after each signed action.

use super::{
    named, named_action_at, signed_action, signed_field_input, signed_panel_tap, ClientCaps,
    Connection, MountSurface, Platform, RefStore, SessionConfig, SessionServer,
};
use foundation_core::valtron::valtron_test;
use serde_json::Value;

struct Panel {
    server: SessionServer,
    connection: Connection,
    view: RefStore,
    frame: Vec<u8>,
}

impl Panel {
    async fn open(name: &str) -> Self {
        let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
        let connection = Connection::stateless(
            ClientCaps::native_current(Platform::Desktop),
            MountSurface::Native,
            7,
        );
        let mut view = RefStore::new();
        assert!(view.receive(
            &server
                .dispatch(&connection, "server:component_catalog", None)
                .await
        ));
        let frame = named_action_at(&server, &connection, &view, name).await;
        assert!(view.receive(&frame));
        Self {
            server,
            connection,
            view,
            frame,
        }
    }

    async fn tap(&mut self, name: &str) {
        self.frame = signed_panel_tap(
            &self.server,
            &self.connection,
            &self.frame,
            &self.view,
            name,
        )
        .await;
        assert!(self.view.receive(&self.frame), "Apply {name}");
    }
}

#[valtron_test]
async fn signed_editor_keeps_the_edited_buffer_across_font_and_tab_changes() {
    let mut panel = Panel::open("Editor").await;
    let code = include_str!("../../acceptance/controls/editor/code.txt");
    let field = named(&panel.view, "editor-content");
    assert_eq!(field["props"]["VALUE"], code);
    let edited = code.replace("progress: 72.", "progress: 84.");
    assert_ne!(edited, code);
    let mut event = signed_field_input(&panel.frame, &panel.view, "editor-content");
    event.event_name = "change".into();
    event.value = edited.clone();
    let action = field["actions"]["CHANGE"].as_str().unwrap();
    let refresh = panel
        .server
        .dispatch_request(&panel.connection, signed_action(action, event))
        .await;
    // A field refresh keeps the original signed toolbar controls mounted.
    assert!(panel.view.receive(&refresh));
    assert_eq!(
        named(&panel.view, "editor-content")["props"]["VALUE"],
        edited
    );
    panel.tap("editor-options").await;
    panel.tap("editor-font-size-16").await;
    panel.tap("editor-decorations").await;
    assert_eq!(
        named(&panel.view, "editor-decoration-content")["kind"],
        "TEXTAREA"
    );
    panel.tap("editor-completions").await;
    assert_eq!(
        named(&panel.view, "editor-completion-content")["kind"],
        "TEXTAREA"
    );
    panel.tap("editor-code").await;
    let restored = named(&panel.view, "editor-content");
    assert_eq!(restored["props"]["VALUE"], edited);
    assert!(restored["props"]["UTILITY_CLASSES"]
        .as_str()
        .unwrap()
        .split_whitespace()
        .any(|class| class == "editor-font-16"));
}

fn check_revisions(view: &RefStore, original_order: [usize; 3]) {
    let snapshot: Value = serde_json::from_str(&view.snapshot_json()).unwrap();
    assert_eq!(snapshot["reports"], serde_json::json!([]));
    let nodes = snapshot["nodes"].as_array().unwrap();
    let row_node = |suffix: &str| {
        let name = format!("editor-diff-revision-{suffix}");
        nodes
            .iter()
            .find(|node| node["props"]["ID"] == name)
            .unwrap_or_else(|| panic!("Find {name}"))
    };
    for (side, source, mark) in [
        (
            "before",
            include_str!("../../acceptance/controls/editor_diff/original.txt"),
            "minus",
        ),
        (
            "after",
            include_str!("../../acceptance/controls/editor_diff/modified.txt"),
            "plus",
        ),
    ] {
        for (index, line) in source.lines().enumerate() {
            let text = row_node(&format!("{side}-{index}"));
            assert_eq!(text["text"], line, "{side} line {}", index + 1);
            assert!(text["actions"]["CHANGE"].is_null());
            let icon = row_node(&format!("{side}-icon-{index}"));
            let changed = [10, 38, 44, 51].contains(&(index + 1));
            assert_eq!(icon["props"]["SOURCE"].as_str(), changed.then_some(mark));
        }
    }
    let parts =
        ["before-9", "line-number-9", "before-icon-9"].map(|suffix| &row_node(suffix)["id"]);
    let order = original_order.map(|index| parts[index]);
    assert_eq!(
        row_node("before-cell-9")["children"],
        serde_json::json!(order)
    );
}

#[valtron_test]
async fn signed_editor_diff_moves_the_gutters_without_changing_either_revision() {
    let mut panel = Panel::open("EditorDiff").await;
    check_revisions(&panel.view, [0, 1, 2]);
    for (option, order) in [
        ("editor-diff-gutters-left", [2, 1, 0]),
        ("editor-diff-icons-before", [1, 2, 0]),
        ("editor-diff-gutters-center", [0, 2, 1]),
    ] {
        panel.tap("editor-diff-options").await;
        panel.tap(option).await;
        check_revisions(&panel.view, order);
    }
}

//! Check Sidebar routes, options and retained workspace state.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use super::{explorer, type_into};

async fn detail(server: bool) -> HeadlessDesktop {
    let mut host = explorer(server).await;
    assert!(host.enter_named("catalog-components"));
    assert!(host.enter_named("Sidebar"));
    host.redraw();
    host
}

fn reveal(host: &mut HeadlessDesktop, name: &str) {
    let viewport = host.named_bounds("panel-detail-scroll").unwrap();
    let item = host
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Find {name}"));
    if item.top() < viewport.top() || item.bottom() > viewport.bottom() {
        host.scroll_event(ScrollEvent {
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - item.center().y)),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        host.redraw();
    }
    let shown = host.named_bounds(name).unwrap();
    assert!(
        shown.top() >= viewport.top() && shown.bottom() <= viewport.bottom(),
        "Show {name}"
    );
}

fn click(host: &mut HeadlessDesktop, name: &str) {
    reveal(host, name);
    let point = host.named_bounds(name).unwrap().center();
    host.pointer_press(point);
    host.pointer_release(point);
    host.redraw();
}

fn enter(host: &mut HeadlessDesktop, name: &str) {
    assert!(host.enter_named(name), "Activate {name}");
    host.redraw();
}

fn text(host: &mut HeadlessDesktop, name: &str, expected: &str) {
    assert_eq!(host.named_text(name).as_deref(), Some(expected), "{name}");
}

fn accessible(
    host: &HeadlessDesktop,
    role: &str,
    label: &str,
    state: &str,
    expected: serde_json::Value,
) {
    let tree: serde_json::Value =
        serde_json::from_str(&host.current_accessibility_tree().unwrap()).unwrap();
    let count = tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .map(|node| &node["aria"])
        .filter(|aria| aria["role"] == role && aria["label"] == label && aria[state] == expected)
        .count();
    assert_eq!(count, 1, "{role} {label} {state} {expected}");
}

fn selected(host: &mut HeadlessDesktop, id: &str, label: &str) {
    text(host, "sidebar-current", label);
    assert_eq!(host.selected_flag(id), Some(true), "{id}");
    accessible(host, "Button", label, "toggled", "True".into());
}

#[valtron_test]
async fn sidebar_nested_selection_survives_collapse_preview_and_return() {
    for server in [false, true] {
        let mut host = explorer(server).await;
        enter(&mut host, "catalog-components");
        type_into(&mut host, "component-search", "sidebar");
        enter(&mut host, "gallery-sidebar-notes");
        enter(&mut host, "Sidebar");
        selected(&mut host, "sidebar-notes", "Research notes");
        assert!(host.focus_named("sidebar-home"));
        assert_eq!(host.focused_name().as_deref(), Some("sidebar-home"));
        selected(&mut host, "sidebar-notes", "Research notes");
        text(&mut host, "sidebar-parent", "Research project");
        click(&mut host, "sidebar-toggle");
        assert!(host.named_bounds("sidebar-header").is_none());
        selected(&mut host, "sidebar-notes", "Research notes");
        enter(&mut host, "sidebar-mode");
        assert!(host.named_bounds("sidebar-notes").is_none());
        text(&mut host, "sidebar-current", "Research notes");
        enter(&mut host, "sidebar-toggle");
        selected(&mut host, "sidebar-notes", "Research notes");
        enter(&mut host, "panel-back");
        text(&mut host, "gallery-sidebar-current", "Research notes");
        enter(&mut host, "Sidebar");
        selected(&mut host, "sidebar-notes", "Research notes");
        enter(&mut host, "sidebar-parent");
        text(&mut host, "sidebar-current", "Research project");
        enter(&mut host, "sidebar-root");
        selected(&mut host, "sidebar-home", "Home");
    }
}

#[valtron_test]
async fn sidebar_placement_and_modes_keep_the_active_route_reachable() {
    for server in [false, true] {
        for (width, height) in [(1320., 1000.), (640., 760.)] {
            let mut host = detail(server).await;
            host.resize(size(px(width), px(height)));
            host.redraw();
            click(&mut host, "sidebar-notes");
            for right in [false, true] {
                if right {
                    enter(&mut host, "sidebar-right");
                }
                let rail = host
                    .named_bounds("sidebar-sample")
                    .expect("Find Sidebar navigation");
                let content = host
                    .named_bounds("sidebar-content")
                    .expect("Find Sidebar workspace content");
                assert!(if right {
                    rail.left() >= content.right()
                } else {
                    rail.right() <= content.left()
                });
                assert!(rail.left() >= px(0.) && rail.right() <= px(width));
                enter(&mut host, "sidebar-fixed");
                assert!(host.named_bounds("sidebar-toggle").is_none());
                selected(&mut host, "sidebar-notes", "Research notes");
                enter(&mut host, "sidebar-icon");
                click(&mut host, "sidebar-toggle");
                assert_eq!(host.selected_flag("sidebar-toggle"), Some(false));
                assert!(host.focus_named("sidebar-notes"));
                enter(&mut host, "sidebar-toggle");
                selected(&mut host, "sidebar-notes", "Research notes");
            }
            enter(&mut host, "sidebar-reset");
            selected(&mut host, "sidebar-home", "Home");
            assert_eq!(host.selected_flag("sidebar-right"), Some(false));
        }
    }
}

#[valtron_test]
async fn sidebar_platform_routes_and_locked_items() {
    for server in [false, true] {
        let mut host = detail(server).await;
        enter(&mut host, "sidebar-click-open");
        for (route, title, children) in [
            (
                "models",
                "Models",
                &[("genesis", "Genesis"), ("explorer", "Explorer")][..],
            ),
            (
                "documentation",
                "Documentation",
                &[
                    ("introduction", "Introduction"),
                    ("get-started", "Get Started"),
                    ("tutorial", "Tutorial"),
                    ("changelog", "Changelog"),
                ],
            ),
            (
                "settings",
                "Settings",
                &[
                    ("general", "General"),
                    ("team", "Team"),
                    ("billing", "Billing"),
                    ("limits", "Limits"),
                ],
            ),
            (
                "playground",
                "Playground",
                &[
                    ("history", "History"),
                    ("starred", "Starred"),
                    ("playground-settings", "Settings"),
                ],
            ),
        ] {
            let id = format!("sidebar-{route}");
            enter(&mut host, &id);
            selected(&mut host, &id, title);
            for (key, label) in children {
                let child = format!("sidebar-{key}");
                enter(&mut host, &child);
                selected(&mut host, &child, label);
                text(&mut host, "sidebar-parent", title);
                assert_eq!(host.selected_flag(&id), Some(false));
            }
            if route == "models" {
                for disabled in ["sidebar-quantum", "sidebar-travel"] {
                    click(&mut host, disabled);
                    assert!(!host.focus_named(disabled));
                    assert!(!host.invoke_named(disabled));
                    selected(&mut host, "sidebar-explorer", "Explorer");
                }
            }
        }
        enter(&mut host, "sidebar-sales");
        selected(&mut host, "sidebar-sales", "Sales and Marketing");
    }
}

#[valtron_test]
async fn sidebar_dynamic_children_and_switch_keep_independent_state() {
    for server in [false, true] {
        let mut host = detail(server).await;
        assert!(host.named_bounds("sidebar-child-a").is_none());
        click(&mut host, "sidebar-dynamic");
        for (id, label) in [
            ("sidebar-child-a", "Child A"),
            ("sidebar-child-b", "Child B"),
        ] {
            enter(&mut host, id);
            selected(&mut host, id, label);
            text(&mut host, "sidebar-parent", "Design Engineering");
        }
        click(&mut host, "sidebar-notifications");
        accessible(&host, "Switch", "Notifications", "toggled", "True".into());
        selected(&mut host, "sidebar-child-b", "Child B");
        assert!(host.focus_named("sidebar-notifications"));
        host.press_key("space");
        host.redraw();
        assert_eq!(host.checked_flag("sidebar-notifications"), Some(false));
        enter(&mut host, "sidebar-dynamic");
        assert!(host.named_bounds("sidebar-child-b").is_none());
        selected(&mut host, "sidebar-design", "Design Engineering");
    }
}

#[valtron_test]
async fn sidebar_project_prompt_creates_one_named_route() {
    for server in [false, true] {
        let mut host = detail(server).await;
        click(&mut host, "sidebar-new-project");
        assert!(!host.invoke_named("sidebar-create"));
        enter(&mut host, "sidebar-cancel");
        assert!(host.named_bounds("sidebar-project-name").is_none());
        enter(&mut host, "sidebar-new-project");
        type_into(&mut host, "sidebar-project-name", "atlas");
        enter(&mut host, "sidebar-create");
        selected(&mut host, "sidebar-created-0", "atlas");
        assert!(host.named_bounds("sidebar-created-1").is_none());
        enter(&mut host, "sidebar-home");
        click(&mut host, "sidebar-created-0");
        selected(&mut host, "sidebar-created-0", "atlas");
        enter(&mut host, "sidebar-reset");
        assert!(host.named_bounds("sidebar-created-0").is_none());
    }
}

#[valtron_test]
async fn sidebar_workspace_summary_and_company_choices() {
    for server in [false, true] {
        let mut host = detail(server).await;
        for (name, value) in [
            ("projects", "12"),
            ("members", "28"),
            ("completed", "84%"),
            ("review", "Design review completed"),
            ("brief", "Project brief updated"),
            ("joined", "Maya joined the workspace"),
        ] {
            text(&mut host, &format!("sidebar-summary-{name}"), value);
        }
        enter(&mut host, "sidebar-company");
        for (id, label) in [
            ("twitter", "Twitter Inc."),
            ("meta", "Meta Platforms"),
            ("google", "Google Inc."),
        ] {
            text(&mut host, &format!("sidebar-{id}"), label);
        }
        enter(&mut host, "sidebar-meta");
        text(&mut host, "sidebar-company", "Meta Platforms");
    }
}

#[valtron_test]
async fn sidebar_disclosure_is_independent_of_selection_until_click_to_open() {
    for server in [false, true] {
        let mut host = detail(server).await;
        enter(&mut host, "sidebar-models");
        selected(&mut host, "sidebar-models", "Models");
        assert!(host.named_bounds("sidebar-genesis").is_none());
        click(&mut host, "sidebar-expand-models");
        assert!(host.focus_named("sidebar-genesis"));
        enter(&mut host, "sidebar-genesis");
        enter(&mut host, "sidebar-expand-models");
        assert!(host.named_bounds("sidebar-genesis").is_none());
        text(&mut host, "sidebar-current", "Genesis");
        enter(&mut host, "sidebar-click-open");
        enter(&mut host, "sidebar-models");
        assert!(host.focus_named("sidebar-genesis"));
        enter(&mut host, "sidebar-toggle");
        assert!(host.named_bounds("sidebar-expand-models").is_none());
        assert!(host.named_bounds("sidebar-notifications").is_none());
        assert!(host.focus_named("sidebar-genesis"));
        enter(&mut host, "sidebar-toggle");
        assert!(host.focus_named("sidebar-expand-models"));
        assert!(host.focus_named("sidebar-notifications"));
    }
}

#[valtron_test]
async fn sidebar_context_commands_keep_the_route() {
    for server in [false, true] {
        let mut host = detail(server).await;
        for (name, expected) in [
            ("sidebar-playground", "About"),
            ("sidebar-history", "This is a label"),
        ] {
            assert!(host.focus_named(name));
            host.press_key("shift-f10");
            host.redraw();
            text(&mut host, "sidebar-context-item", expected);
            enter(&mut host, "sidebar-dismiss");
            assert!(host.named_bounds("sidebar-context-item").is_none());
            selected(&mut host, "sidebar-home", "Home");
        }
    }
}

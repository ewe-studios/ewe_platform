//! Check the reference examples through the desktop event and accessibility paths.

use foundation_core::valtron::valtron_test;
use foundation_ui::components::Button;
use foundation_ui_native::{
    desktop::{px, size, DesktopView, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action,
    action::{ActionError, ActionRegistry, ActionResult, Context, Interaction},
    view::full_view,
};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use super::{explorer, type_into};

async fn detail(server: bool) -> HeadlessDesktop {
    let mut host = explorer(server).await;
    assert!(host.enter_named("catalog-components"));
    assert!(host.enter_named("Checkbox"));
    host.redraw();
    host
}

fn click(host: &mut HeadlessDesktop, name: &str) {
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
        assert_ne!(host.named_bounds(name), Some(item), "Scroll to {name}");
    }
    let shown = host.named_bounds(name).unwrap();
    assert!(
        shown.top() >= viewport.top() && shown.bottom() <= viewport.bottom(),
        "Show {name}: {shown:?}"
    );
    let mut point = shown.center();
    if host.named_text(name).is_some_and(|text| !text.is_empty()) {
        // Hit the label past the indicator and its leading padding.
        point.x = shown.right() - px(16.);
    }
    assert!(viewport.contains(&point), "Reach {name}");
    host.pointer_press(point);
    host.pointer_release(point);
    host.redraw();
}

fn space(host: &mut HeadlessDesktop, name: &str) {
    assert!(host.focus_named(name), "Focus {name}");
    host.press_key("space");
    host.redraw();
}

fn count(host: &mut HeadlessDesktop, expected: usize) {
    assert_eq!(
        host.named_text("checkbox-activation-count"),
        Some(format!("Checkbox activations: {expected}"))
    );
}

fn accessible(host: &mut HeadlessDesktop, name: &str, label: &str, state: &str, disabled: bool) {
    let tree: serde_json::Value =
        serde_json::from_str(&host.current_accessibility_tree().unwrap()).unwrap();
    let aria = tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .map(|node| &node["aria"])
        .find(|aria| aria["label"] == label && aria["role"] == "CheckBox")
        .unwrap_or_else(|| panic!("Find accessible checkbox {label}"));
    if cfg!(target_os = "macos") && state == "Mixed" {
        assert_eq!(aria["numeric_value"], 2.0);
    } else {
        assert_eq!(aria["toggled"], state, "{label}");
    }
    assert_eq!(
        host.checkbox_accessibility_disabled(name),
        Some(disabled),
        "{label}"
    );
}

// WHY: Each choice must change independently, including a box without a visible label.
// WHAT: Toggle each choice by pointer and Space. Check its name, state and accepted count.
#[valtron_test]
async fn independent_options_accept_one_action_per_input() {
    let options = [
        ("checkbox-updates", "Product updates", false),
        ("checkbox-remember", "Remember this device", true),
        ("checkbox-unlabelled", "Select item", false),
        ("checkbox-automatic", "Automatic updates", false),
        (
            "checkbox-notify",
            "Notify me when a new device signs in to my account",
            false,
        ),
        ("checkbox-terms", "Accept the terms", false),
    ];
    for server in [false, true] {
        let mut host = detail(server).await;
        for (index, (name, label, initial)) in options.into_iter().enumerate() {
            assert_eq!(host.checked_flag(name), Some(initial), "{name}");
            if name == "checkbox-unlabelled" {
                assert!(host.named_text(name).unwrap_or_default().is_empty());
            } else {
                assert_eq!(host.named_text(name).as_deref(), Some(label));
            }
            click(&mut host, name);
            accessible(
                &mut host,
                name,
                label,
                if initial { "False" } else { "True" },
                false,
            );
            count(&mut host, index * 2 + 1);
            for (other, _, value) in options {
                assert_eq!(
                    host.checked_flag(other),
                    Some(value ^ (name == other)),
                    "{other}"
                );
            }
            space(&mut host, name);
            assert_eq!(host.checked_flag(name), Some(initial));
            count(&mut host, index * 2 + 2);
        }
        assert_eq!(
            host.named_text("checkbox-automatic-help").as_deref(),
            Some("Download updates when the application is idle.")
        );
        assert_eq!(
            [
                "checkbox-terms-before",
                "checkbox-terms-link",
                "checkbox-terms-after"
            ]
            .map(|id| host.named_text(id).unwrap())
            .join(" "),
            "Read the terms of service before continuing."
        );
        for (width, height) in [(640., 760.), (1320., 1000.)] {
            host.resize(size(px(width), px(height)));
            let panel = host.named_bounds("panel-content").unwrap();
            for (name, _, _) in options {
                let bounds = host.named_bounds(name).unwrap();
                assert!(
                    bounds.left() >= panel.left() && bounds.right() <= panel.right(),
                    "{name}"
                );
            }
        }
    }
}

// WHY: Selecting all project files must leave the workflow selection intact.
// WHAT: Check every child, each parent state, the preview and reset in both modes.
#[valtron_test]
async fn project_files_and_workflow_keep_independent_mixed_states() {
    for server in [false, true] {
        let mut host = explorer(server).await;
        assert!(host.enter_named("catalog-components"));
        type_into(&mut host, "component-search", "check");
        space(&mut host, "gallery-checkbox-notes");
        assert!(host.enter_named("Checkbox"));
        accessible(&mut host, "checkbox-all", "All files", "Mixed", false);
        let files = ["checkbox-readme", "checkbox-cargo", "checkbox-main"];
        for (index, (name, state, values)) in [
            ("checkbox-project", "True", [true; 3]),
            ("checkbox-project", "False", [false; 3]),
            (files[1], "Mixed", [false, true, false]),
            (files[2], "Mixed", [false, true, true]),
            (files[0], "True", [true; 3]),
        ]
        .into_iter()
        .enumerate()
        {
            if index % 2 == 0 {
                click(&mut host, name);
            } else {
                space(&mut host, name);
            }
            accessible(
                &mut host,
                "checkbox-project",
                "All project files",
                state,
                false,
            );
            for (id, value) in files.into_iter().zip(values) {
                assert_eq!(host.checked_flag(id), Some(value), "{id}");
            }
            count(&mut host, index + 2);
        }
        assert!(host.enter_named("panel-back"));
        assert_eq!(host.checked_flag("gallery-checkbox-notes"), Some(true));
        assert_eq!(host.checked_flag("gallery-checkbox-photos"), Some(false));
        assert!(host.enter_named("Checkbox"));
        assert!(host.enter_named("checkbox-reset"));
        count(&mut host, 0);
        for (id, value) in files.into_iter().zip([true, false, false]) {
            assert_eq!(host.checked_flag(id), Some(value));
        }
        accessible(
            &mut host,
            "checkbox-project",
            "All project files",
            "Mixed",
            false,
        );
        assert_eq!(host.checked_flag("checkbox-notes"), Some(false));
    }
}

// WHY: Locked choices must stay readable without dispatching a change.
// WHAT: Attempt pointer and keyboard activation on each disabled state.
#[valtron_test]
async fn disabled_choices_preserve_both_values_without_actions() {
    for server in [false, true] {
        let mut host = detail(server).await;
        for (name, label, value) in [
            ("checkbox-disabled-on", "Checked", true),
            ("checkbox-disabled-off", "Unchecked", false),
            ("checkbox-locked", "Locked file", true),
        ] {
            click(&mut host, name);
            assert!(!host.enter_named(name));
            assert_eq!(host.checked_flag(name), Some(value));
            accessible(
                &mut host,
                name,
                label,
                if value { "True" } else { "False" },
                true,
            );
            count(&mut host, 0);
        }
    }
}

// WHY: A size change must affect the indicator without changing selection.
// WHAT: Measure the four desktop sizes on a box without text. Check reset and the accepted count.
#[valtron_test]
async fn size_options_resize_the_indicator_without_toggling_it() {
    for server in [false, true] {
        let mut host = detail(server).await;
        let name = "checkbox-unlabelled";
        let medium = host
            .named_bounds(name)
            .expect("Measure the default size")
            .size;
        space(&mut host, name);
        for (choice, delta) in [
            ("checkbox-size-small", -4.),
            ("checkbox-size-medium", 0.),
            ("checkbox-size-large", 4.),
            ("checkbox-size-xsmall", -8.),
        ] {
            assert!(host.enter_named(choice), "{choice}");
            host.redraw();
            assert_eq!(host.selected_flag(choice), Some(true));
            let measured = host.named_bounds(name).unwrap().size;
            assert_eq!(measured.width, medium.width + px(delta), "{choice}");
            assert_eq!(measured.height, medium.height + px(delta), "{choice}");
            assert_eq!(host.checked_flag(name), Some(true));
            count(&mut host, 1);
        }
        assert!(host.enter_named("checkbox-reset"));
        assert_eq!(host.named_bounds(name).unwrap().size, medium);
        assert_eq!(host.checked_flag(name), Some(false));
    }
}

// WHY: Reading the terms must never accept them.
// WHAT: Activate the separate link with a pointer and Enter. Keep the checkbox and action count unchanged.
#[valtron_test]
async fn terms_link_is_independent_of_acceptance() {
    for server in [false, true] {
        let mut host = detail(server).await;
        let name = "checkbox-terms-link";
        let tree: serde_json::Value =
            serde_json::from_str(&host.current_accessibility_tree().unwrap()).unwrap();
        let links = tree["nodes"]
            .as_object()
            .unwrap()
            .values()
            .map(|node| &node["aria"])
            .filter(|aria| aria["role"] == "Link" && aria["label"] == "terms of service")
            .count();
        assert_eq!(links, 1);
        assert!(host.take_link_requests().is_empty());
        click(&mut host, name);
        assert_eq!(host.take_link_requests(), ["https://github.com"]);
        assert_eq!(host.checked_flag("checkbox-terms"), Some(false));
        count(&mut host, 0);
        space(&mut host, "checkbox-terms");
        assert!(host.enter_named(name));
        host.redraw();
        assert_eq!(host.take_link_requests(), ["https://github.com"]);
        assert_eq!(host.checked_flag("checkbox-terms"), Some(true));
        count(&mut host, 1);
    }
}

#[action(host)]
async fn link_fixture(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    render_link_fixture(ctx)
}

fn render_link_fixture(ctx: &Context) -> ActionResult {
    let link = |name: &'static str, key: &'static str, enabled| {
        Button::new(name, "Terms", "host:link_response")
            .as_link(key)
            .render(enabled)
    };
    let unknown = link("unknown", "https://example.org", true);
    let other = link("other", "terms", true);
    let disabled = link("disabled", "terms", false);
    let rejected = link("rejected", "declined", true);
    let content = foundation_ui_runtime::html! {
        <Stack align="start">{unknown}{other}{disabled}{rejected}</Stack>
    };
    full_view(ctx, ctx.receiver(), &content, None::<&()>)
}

#[action(host)]
async fn link_response(ctx: &Context, event: Interaction<()>) -> ActionResult {
    if event.input_value == "declined" {
        return Err(foundation_errstacks::ErrorTrace::new(ActionError::new(
            foundation_ui_wire::ErrorCode::InvalidInput,
            "The application rejects the link",
        )));
    }
    render_link_fixture(ctx)
}

// WHY: A view cannot choose a destination or bypass a rejected action.
// WHAT: Check an unknown key, an unregistered control, a disabled link and an application rejection.
#[valtron_test]
async fn links_require_registration_and_a_successful_action() {
    let ctx = foundation_core::env::host();
    ctx.store(foundation_ui_runtime::view::ViewIds::default());
    let mut actions = ActionRegistry::new();
    actions.register(link_fixture).unwrap();
    actions.register(link_response).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:link_fixture".into())
        .await
        .unwrap();
    let mut launch = component_explorer::desktop_assets::launch_assets();
    for name in ["unknown", "disabled"] {
        launch = launch.with_external_link(name, "terms", "https://github.com");
    }
    launch = launch.with_external_link("rejected", "declined", "https://github.com");
    let mut host = HeadlessDesktop::open_with_launch(
        view,
        Some(core),
        size(px(480.), px(480.)),
        component_explorer::desktop_assets::native_theme().unwrap(),
        &launch,
        true,
    );
    let point = host.named_bounds("disabled").unwrap().center();
    host.pointer_press(point);
    host.pointer_release(point);
    assert!(!host.enter_named("disabled"));
    assert!(host.take_link_requests().is_empty());
    for name in ["unknown", "other", "rejected"] {
        assert!(host.enter_named(name));
        host.redraw();
        assert!(host.take_link_requests().is_empty(), "{name}");
        assert_eq!(host.surface_error().is_some(), name == "rejected");
    }
    assert!(host.surface_error().is_some());
}

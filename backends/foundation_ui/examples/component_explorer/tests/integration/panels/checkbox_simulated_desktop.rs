//! Check Checkbox renderer geometry and desktop link dispatch.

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

use crate::simulated_checkbox::{click, open_detail, space};

#[valtron_test]
async fn independent_options_fit_the_panel_at_both_window_sizes() {
    let options = [
        "checkbox-updates",
        "checkbox-remember",
        "checkbox-unlabelled",
        "checkbox-automatic",
        "checkbox-notify",
        "checkbox-terms",
    ];
    for server in [false, true] {
        let mut host = open_detail(server).await;
        for name in options {
            click(&mut host, name);
            space(&mut host, name);
        }
        for (width, height) in [(640., 760.), (1320., 1000.)] {
            host.resize(size(px(width), px(height)));
            let panel = host
                .named_bounds("panel-content")
                .expect("Measure the panel");
            for name in options {
                let bounds = host.named_bounds(name).expect("Measure the option");
                assert!(
                    bounds.left() >= panel.left() && bounds.right() <= panel.right(),
                    "Keep {name} within the panel at {width} by {height}"
                );
            }
        }
    }
}

#[valtron_test]
async fn size_options_resize_the_indicator_and_reset_restores_its_dimensions() {
    for server in [false, true] {
        let mut host = open_detail(server).await;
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
            assert!(host.enter_named(choice), "Select {choice}");
            host.redraw();
            let measured = host.named_bounds(name).expect("Measure the indicator").size;
            assert_eq!(measured.width, medium.width + px(delta), "{choice}");
            assert_eq!(measured.height, medium.height + px(delta), "{choice}");
        }
        assert!(host.enter_named("checkbox-reset"), "Reset the example");
        assert_eq!(
            host.named_bounds(name)
                .expect("Measure the reset indicator")
                .size,
            medium
        );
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
    assert_eq!(host.take_link_requests(), [] as [std::string::String; 0]);
    for name in ["unknown", "other", "rejected"] {
        assert!(host.enter_named(name));
        host.redraw();
        assert!(host.take_link_requests().is_empty(), "{name}");
        assert_eq!(host.surface_error().is_some(), name == "rejected");
    }
    assert!(host.surface_error().is_some());
}

//! Check the two independent Radio groups on desktop.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::{explorer, type_into};

async fn detail(server: bool) -> HeadlessDesktop {
    let mut host = explorer(server).await;
    assert!(host.enter_named("catalog-components"));
    assert!(host.enter_named("Radio"));
    host.redraw();
    assert_eq!(host.surface_error(), None, "Open Radio");
    host
}

fn click(host: &mut HeadlessDesktop, name: &str) {
    let point = host
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Find {name}"))
        .center();
    host.pointer_press(point);
    host.pointer_release(point);
    host.redraw();
}

fn selection(host: &mut HeadlessDesktop, delivery: &str, billing: &str) {
    assert_eq!(host.surface_error(), None, "Display Radio selections");
    let tree: serde_json::Value =
        serde_json::from_str(&host.current_accessibility_tree().unwrap()).unwrap();
    let nodes = tree["nodes"].as_object().unwrap();
    for (name, label) in [
        ("radio-standard", "Standard delivery"),
        ("radio-express", "Express delivery"),
        ("radio-pickup", "Store pickup"),
        ("radio-monthly", "Monthly"),
        ("radio-yearly", "Yearly"),
        ("radio-lifetime", "Lifetime"),
    ] {
        assert_eq!(
            host.checked_control_accessibility_disabled(name),
            Some(name == "radio-pickup"),
            "{name}"
        );
        let checked = name == delivery || name == billing;
        assert_eq!(host.checked_flag(name), Some(checked), "{name}");
        let mut matches = nodes
            .values()
            .map(|node| &node["aria"])
            .filter(|aria| aria["role"] == "RadioButton" && aria["label"] == label);
        let aria = matches.next().unwrap_or_else(|| panic!("Find {label}"));
        assert_eq!(
            aria["toggled"],
            if checked { "True" } else { "False" },
            "{label}"
        );
        assert!(matches.next().is_none(), "Expose {label} once");
    }
}

#[valtron_test]
async fn pickup_keeps_express_and_billing_changes_independently() {
    for server in [false, true] {
        let mut host = detail(server).await;
        selection(&mut host, "radio-standard", "radio-yearly");
        for (id, text) in [
            (
                "radio-standard-description",
                "Arrives in 3–5 business days.",
            ),
            (
                "radio-express-description",
                "Arrives the next business day.",
            ),
            ("radio-pickup-description", "Unavailable for this order."),
        ] {
            assert_eq!(host.named_text(id).as_deref(), Some(text));
            let bounds = host.named_bounds(id).unwrap();
            assert!(bounds.size.width > px(0.) && bounds.size.height > px(0.));
        }
        click(&mut host, "radio-express");
        selection(&mut host, "radio-express", "radio-yearly");
        click(&mut host, "radio-pickup");
        assert!(!host.enter_named("radio-pickup"));
        selection(&mut host, "radio-express", "radio-yearly");
        for name in ["radio-monthly", "radio-lifetime", "radio-yearly"] {
            click(&mut host, name);
            selection(&mut host, "radio-express", name);
        }
        click(&mut host, "radio-standard");
        selection(&mut host, "radio-standard", "radio-yearly");
    }
}

#[valtron_test]
async fn tab_returns_to_the_selected_option_and_arrows_skip_pickup() {
    for server in [false, true] {
        let mut host = detail(server).await;
        assert!(host.focus_named("radio-standard"));
        for (key, target) in [
            ("down", "radio-express"),
            ("tab", "radio-yearly"),
            ("right", "radio-lifetime"),
            ("shift-tab", "radio-express"),
            ("down", "radio-standard"),
            ("up", "radio-express"),
        ] {
            host.press_key(key);
            host.redraw();
            assert_eq!(host.focused_name().as_deref(), Some(target), "{key}");
        }
        selection(&mut host, "radio-express", "radio-lifetime");
    }
}

#[valtron_test]
async fn sizes_apply_to_both_groups_and_keep_their_selections() {
    for server in [false, true] {
        let mut host = detail(server).await;
        assert_eq!(host.selected_flag("radio-size-medium"), Some(true));
        for name in ["radio-express", "radio-monthly"] {
            assert!(host.enter_named(name));
        }
        for width in [640., 1320.] {
            host.resize(size(
                px(width),
                px(if width < 1000. { 760. } else { 1000. }),
            ));

            for variant in ["xsmall", "small", "medium", "large"] {
                let id = format!("radio-size-{variant}");
                assert!(host.enter_named(&id));
                host.redraw();
                assert_eq!(host.selected_flag(&id), Some(true));
                selection(&mut host, "radio-express", "radio-monthly");
                let panel = host.named_bounds("panel-content").unwrap();
                let [a, b, c, d, e, f] = [
                    "radio-standard",
                    "radio-express",
                    "radio-pickup",
                    "radio-monthly",
                    "radio-yearly",
                    "radio-lifetime",
                ]
                .map(|name| host.named_bounds(name).unwrap());
                assert!(a.bottom() <= b.top() && b.bottom() <= c.top());
                assert!(d.right() <= e.left() && e.right() <= f.left());
                assert_eq!(d.top(), f.top());
                assert!(d.left() >= panel.left() && f.right() <= panel.right());
                let diameter = match variant {
                    "xsmall" => 12.,
                    "small" => 14.,
                    "medium" => 16.,
                    _ => 18.,
                };
                let scale = host.scale_factor();
                let quads = host.painted_quads();
                for bounds in [a, b, c, d, e, f] {
                    let expected =
                        gpui::Bounds::new(bounds.origin, size(px(diameter), px(diameter)))
                            .scale(scale);
                    assert!(
                        quads
                            .iter()
                            .any(|quad| bounds.scale(scale).contains(&quad.bounds.center())
                                && quad.bounds.size == expected.size),
                        "Measure {variant} indicator in {bounds:?}"
                    );
                }
            }
        }
    }
}

#[valtron_test]
async fn preview_and_detail_share_choices_until_reset() {
    for server in [false, true] {
        let mut host = explorer(server).await;
        assert!(host.enter_named("catalog-components"));
        type_into(&mut host, "component-search", "radio");
        assert!(host.enter_named("gallery-radio-express"));
        assert!(host.enter_named("Radio"));
        selection(&mut host, "radio-express", "radio-yearly");
        assert!(host.enter_named("radio-monthly"));
        assert!(host.enter_named("panel-back"));
        host.redraw();
        assert_eq!(host.focused_name().as_deref(), Some("Radio"));
        assert_eq!(host.checked_flag("gallery-radio-express"), Some(true));
        assert!(host.enter_named("Radio"));
        selection(&mut host, "radio-express", "radio-monthly");
        assert!(host.enter_named("radio-reset"));
        host.redraw();
        selection(&mut host, "radio-standard", "radio-yearly");
    }
}

use foundation_ui::components::Radio;
use foundation_ui_native::{desktop::DesktopView, NativeCore, NativePlatform};
use foundation_ui_runtime::{
    action,
    action::{ActionRegistry, ActionResult, Context, Interaction},
    view::{full_view, ViewIds},
};

#[derive(Clone, Copy, Debug)]
enum Contents {
    Plain,
    Description,
    Duplicate,
    Control,
}

#[action(host)]
async fn radio_fixture(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let contents = *ctx.get::<Contents>().unwrap().as_ref();
    let radio = Radio::new("delivery", "Delivery", "standard", "host:radio_fixture");
    let mut view = match contents {
        Contents::Description | Contents::Duplicate => radio.with_description("Tomorrow"),
        _ => radio,
    }
    .render(true, true);
    match contents {
        Contents::Duplicate => view.children.push(foundation_ui_runtime::html! {
            <Text id="extra">{"More"}</Text>
        }),
        Contents::Control => view.children.push(foundation_ui_runtime::html! {
            <Button id="nested">{"Choose"}</Button>
        }),
        _ => {}
    }
    full_view(ctx, ctx.receiver(), &view, None::<&()>)
}

#[valtron_test]
async fn desktop_accepts_only_one_optional_radio_description() {
    for contents in [
        Contents::Plain,
        Contents::Duplicate,
        Contents::Control,
        Contents::Description,
    ] {
        let ctx = foundation_core::env::host();
        ctx.store(ViewIds::default());
        ctx.store(contents);
        let mut actions = ActionRegistry::new();
        actions.register(radio_fixture).unwrap();
        let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
        let result = DesktopView::from_action(&core, "host:radio_fixture".into()).await;
        if matches!(contents, Contents::Duplicate | Contents::Control) {
            assert!(result.is_err(), "Reject {contents:?}");
            continue;
        }
        let view = result.unwrap();
        assert_eq!(view.root().name(), Some("delivery"));
        assert!(view.root().is_checked());
        let children = view.root().children();
        if matches!(contents, Contents::Plain) {
            assert!(children.is_empty());
        } else {
            assert_eq!(children.len(), 1);
            assert_eq!(children[0].name(), Some("delivery-description"));
            assert_eq!(children[0].text(), Some("Tomorrow"));
        }
    }
}

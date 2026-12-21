//! Check desktop radio layout, paint and child validation.

use crate::simulated_radio::open;
use foundation_core::valtron::valtron_test;
use foundation_ui::components::Radio;
use foundation_ui_native::{
    desktop::{px, size, DesktopView},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action,
    action::{ActionRegistry, ActionResult, Context, Interaction},
    view::{full_view, ViewIds},
};

#[valtron_test]
async fn radio_groups_keep_their_layout_and_paint_at_each_size() {
    for server in [false, true] {
        let mut host = open(server).await;
        assert!(host.enter_named("catalog-components"));
        assert!(host.enter_named("Radio"));
        host.redraw();
        assert_eq!(host.surface_error(), None, "Open Radio");
        for name in ["radio-express", "radio-monthly"] {
            assert!(host.enter_named(name));
        }
        for (width, height) in [(640., 760.), (1320., 1000.)] {
            host.resize(size(px(width), px(height)));

            for variant in ["xsmall", "small", "medium", "large"] {
                let id = format!("radio-size-{variant}");
                assert!(host.enter_named(&id));
                host.redraw();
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

//! Verify that desktop `DrawingSurface` nodes accept change action bindings.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::{desktop::DesktopView, NativeCore, NativePlatform};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    view::{index_content, template_types::Html, RenderPlatform, ViewIds},
};
use foundation_ui_wire::{
    drawing::{Drawing, DrawingCommand, DrawingFit, DrawingMark},
    NodeKind,
};

const WHEEL_ACTION: &str = "host:desktop_drawing_wheel";

struct DrawingWheel;

#[foundation_ui_runtime::view_defaults(name = "desktop_drawing_wheel")]
impl RenderPlatform for DrawingWheel {
    async fn web(&self, ctx: &Context, _event: Interaction<()>) -> ActionResult {
        let drawing = Drawing {
            fit: DrawingFit::Stretch,
            marks: vec![DrawingMark {
                name: String::from("wheel-dot"),
                color: 0xFFFF_FFFF,
                stroke_width: 0.0,
                commands: vec![
                    DrawingCommand::Move([0.2, 0.2]),
                    DrawingCommand::Line([0.8, 0.2]),
                    DrawingCommand::Line([0.8, 0.8]),
                    DrawingCommand::Close,
                ],
            }],
        };
        let wheel = Html::view_element(
            "DrawingSurface",
            vec![
                ("id".into(), "color-sheet-inline-wheel".into()),
                ("class".into(), "color-sheet-wheel".into()),
                ("a11y_label".into(), "Color wheel".into()),
                ("width".into(), "180".into()),
                ("height".into(), "180".into()),
                ("value".into(), "12,81".into()),
                ("ewe:on:change".into(), WHEEL_ACTION.into()),
                ("drawing".into(), drawing.to_attribute().into()),
            ],
            false,
        );
        index_content(ctx, foundation_ui_runtime::html! { <Stack>{wheel}</Stack> }).await
    }
}

#[valtron_test]
async fn drawing_surface_accepts_change_action_binding_on_desktop() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    let mut actions = ActionRegistry::new();
    actions.register(DrawingWheel).expect("Register wheel view");
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, WHEEL_ACTION.into())
        .await
        .expect("DrawingSurface with ewe:on:change must decode cleanly on desktop");
    let [wheel] = view.root().children() else {
        panic!("Expected one DrawingSurface child");
    };
    assert_eq!(wheel.kind(), NodeKind::DRAWING_SURFACE);
    assert_eq!(wheel.name(), Some("color-sheet-inline-wheel"));
    assert_eq!(wheel.value(), Some("12,81"));
    assert_eq!(wheel.change_action(), Some(WHEEL_ACTION));
    let (action, input) = wheel
        .change_value_action("210,75".to_owned())
        .expect("Build change event for DrawingSurface");
    assert_eq!(action, WHEEL_ACTION);
    assert_eq!(input.event_name, "change");
    assert_eq!(input.value, "210,75");
}

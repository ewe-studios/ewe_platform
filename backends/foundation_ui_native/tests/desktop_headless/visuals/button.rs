//! Check keyboard, loading and pressed states through native desktop input.

use std::sync::atomic::{AtomicUsize, Ordering};

use foundation_core::valtron::valtron_test;
use foundation_ui::components::Button;
use foundation_ui_native::{
    desktop::{px, size, DesktopView, GeneratedTheme, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action,
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, ViewIds},
};

#[action(host)]
async fn save_fixture(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let pending = event.input_value == "save";
    let finished = event.input_value == "finish";
    if pending {
        ctx.get::<AtomicUsize>()
            .unwrap()
            .fetch_add(1, Ordering::Relaxed);
    }
    let status = if pending {
        "Saving"
    } else if finished {
        "Saved"
    } else {
        "Ready"
    };
    let save = Button::new("save", "Save", "host:save_fixture")
        .with_value("save")
        .render(!pending);
    let finish = Button::new("finish", "Finish", "host:save_fixture")
        .with_value("finish")
        .render(pending);
    index_content(
        ctx,
        html! {<Stack>{save}{finish}<Text id="status">{status}</Text></Stack>},
    )
    .await
}

#[valtron_test]
async fn pending_save_keeps_focus_and_rejects_repeated_activation_until_completion() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(AtomicUsize::new(0));
    let mut actions = ActionRegistry::new();
    actions.register(save_fixture).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:save_fixture".into())
        .await
        .unwrap();
    let count = core.host_context().get::<AtomicUsize>().unwrap();
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(360.), px(280.)));
    assert!(host.enter_named("save"));
    host.redraw();
    assert_eq!(host.named_text("status").as_deref(), Some("Saving"));
    assert_eq!(host.focused_name().as_deref(), Some("save"));
    host.press_key("space");
    assert!(!host.invoke_named("save"));
    assert_eq!(count.load(Ordering::Relaxed), 1);
    host.press_key("tab");
    assert_eq!(host.focused_name().as_deref(), Some("finish"));
    assert!(!host.focus_named("save"));
    host.press_key("enter");
    host.redraw();
    assert_eq!(host.named_text("status").as_deref(), Some("Saved"));
    assert_eq!(count.load(Ordering::Relaxed), 1);
    assert!(host.focus_named("save"));
}

#[valtron_test]
async fn pressing_a_passive_button_removes_its_shadow_until_release() {
    let button = Button::passive("press", "Press me")
        .with_utility_classes("raised")
        .render(true);
    let (core, view) = super::mount(html! {<Stack>{button}</Stack>}).await;
    let theme = GeneratedTheme::from_static("", &[])
        .with_native_manifest(
            r##"{
      "raised":{"press-shadow":["true","true"],"active-background":["#aabbcc","#aabbcc"]}
    }"##,
        )
        .unwrap();
    let mut host =
        HeadlessDesktop::open_with_theme(view, Some(core), size(px(360.), px(280.)), theme);
    assert!(host.focus_named("press"));
    let center = host.named_bounds("press").unwrap().center();
    let shadows = host.painted_shadows().len();
    assert!(shadows > 0);
    let colors = |host: &mut HeadlessDesktop| {
        host.painted_quads()
            .into_iter()
            .map(|quad| quad.background)
            .collect::<Vec<_>>()
    };
    let before = colors(&mut host);
    host.pointer_press(center);
    assert_eq!(host.painted_shadows().len(), 0);
    assert_ne!(colors(&mut host), before);
    host.pointer_release(center);
    assert_eq!(host.painted_shadows().len(), shadows);
    assert!(!host.invoke_named("press"));
}

#[valtron_test]
async fn joined_controls_keep_one_border_and_only_the_outer_corners() {
    for (axis, edges) in [
        (
            "horizontal",
            ["joined-left", "joined-center", "joined-right"],
        ),
        ("vertical", ["joined-top", "joined-middle", "joined-bottom"]),
    ] {
        let parts = edges.map(|edge| {
            Button::passive(edge, "A")
                .with_selected(true)
                .with_utility_classes(format!("frame selected-face {edge}"))
                .render(true)
        });
        let (core, view) = super::mount(
            html! {<Stack axis={axis} spacing="0">{parts.into_iter().collect::<Vec<_>>()}</Stack>},
        )
        .await;
        let theme = GeneratedTheme::from_static("", &[])
            .with_native_manifest(
                r##"{
            "frame":{"keep-button-palette":["true","true"],"border-width":["1","1"],"border-radius":["6","6"],"background":["#eef3ff","#eef3ff"]}
        }"##,
            )
            .unwrap();
        let mut host =
            HeadlessDesktop::open_with_theme(view, Some(core), size(px(360.), px(280.)), theme);
        let scale = host.scale_factor();
        let quads = host.painted_quads();
        for (index, edge) in edges.iter().enumerate() {
            let bounds = host.named_bounds(edge).unwrap().scale(scale);
            let zero = px(0.).scale(scale);
            let one = px(1.).scale(scale);
            let mut strips = quads
                .iter()
                .filter(|quad| quad.bounds == bounds && quad.border_color.a > 0.);
            let face = strips.next().expect("Paint the button");
            if index == 1 {
                // GPUI paints square borders as rectangles clipped to each visible edge.
                let masks = std::iter::once(face)
                    .chain(strips)
                    .map(|quad| quad.content_mask.bounds)
                    .filter(|mask| !mask.is_empty())
                    .collect::<Vec<_>>();
                assert_eq!(masks.len(), 3);
                assert!(masks
                    .iter()
                    .any(|m| m.bottom() == bounds.bottom() && m.size.height == one));
                assert!(masks
                    .iter()
                    .any(|m| m.right() == bounds.right() && m.size.width == one));
                assert_eq!(
                    masks
                        .iter()
                        .any(|m| m.top() == bounds.top() && m.size.height == one),
                    axis == "horizontal"
                );
                assert_eq!(
                    masks
                        .iter()
                        .any(|m| m.left() == bounds.left() && m.size.width == one),
                    axis == "vertical"
                );
                assert_eq!(face.corner_radii, gpui::Corners::default());
                continue;
            }
            let widths = face.border_widths;
            let shared = if index == 0 { one } else { zero };
            assert_eq!(widths.left, if axis == "horizontal" { shared } else { one });
            assert_eq!(widths.top, if axis == "vertical" { shared } else { one });
            assert_eq!(widths.right, one);
            assert_eq!(widths.bottom, one);
            assert_eq!(face.corner_radii.top_left > zero, index == 0);
            assert_eq!(face.corner_radii.bottom_right > zero, index == 2);
        }
    }
}

#[valtron_test]
async fn progress_uses_the_theme_ink_without_changing_track_opacity() {
    use foundation_ui::components::visuals::Icon;
    use foundation_ui_wire::drawing::{DrawingCommand, DrawingMark};

    for mode in ["light", "dark"] {
        let glyphs = ["primary", "default"].map(|key| {
            let marks = [("track", 0x33), ("fill", 0xff)].map(|(name, color)| DrawingMark {
                name: name.into(),
                color,
                stroke_width: 0.1,
                commands: vec![
                    DrawingCommand::Move([0.25, 0.5]),
                    DrawingCommand::Line([0.75, 0.5]),
                ],
            });
            Icon::new(key, "")
                .with_utility_classes(key)
                .render_inline(marks.into())
                .unwrap()
        });
        let (core, view) = super::mount(
            html! {<Stack class={mode}>{glyphs.into_iter().collect::<Vec<_>>()}</Stack>},
        )
        .await;
        let theme = GeneratedTheme::from_static("", &[])
            .with_native_manifest(
                r##"{
            "light":{"window-appearance":["system","opposite"]},
            "dark":{"window-appearance":["opposite","system"]},
            "primary":{"drawing-color":["#fafafa","#171717"]},
            "default":{"drawing-color":["#171717","#f5f5f5"]}
        }"##,
            )
            .unwrap();
        let mut host =
            HeadlessDesktop::open_with_theme(view, Some(core), size(px(320.), px(180.)), theme);
        assert_eq!(host.is_dark(), mode == "dark");
        let colors = if mode == "dark" {
            [0x1717_1700, 0xf5f5_f500]
        } else {
            [0xfafa_fa00, 0x1717_1700]
        };
        for (key, color) in ["primary", "default"].into_iter().zip(colors) {
            assert_eq!(host.plot_mark_color(key, "track"), Some(color | 0x33));
            assert_eq!(host.plot_mark_color(key, "fill"), Some(color | 0xff));
        }
    }
}

//! Verify focused search and text inputs paint a blinking caret on desktop.

use std::{sync::Arc, time::Duration};

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{Button, TextInput};
use foundation_ui_native::{
    desktop::{px, size, DesktopView, GeneratedTheme, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, RenderPlatform, ViewIds},
};
use foundation_ui_wire::{OwnedFrame, WireLimits};

struct CaretFixture;

#[foundation_ui_runtime::view_defaults(name = "desktop_input_caret_fixture")]
impl RenderPlatform for CaretFixture {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let search = TextInput::new("search-box", "Search components")
            .with_search_icon()
            .with_placeholder("Find a component")
            .with_utility_classes("search-style")
            .render("");
        let plain = TextInput::new("plain-box", "Plain input")
            .with_placeholder("Type here")
            .with_utility_classes("plain-style")
            .render("");
        let button = Button::new("blur-target", "Blur target", "host:desktop_input_caret_fixture")
            .render(true);
        index_content(
            ctx,
            html! {
                <Stack id="caret-root" padding="20" spacing="12">
                    {search}
                    {plain}
                    {button}
                </Stack>
            },
        )
        .await
    }
}

fn build_fixture() -> (Arc<NativeCore>, DesktopView, GeneratedTheme) {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    let mut actions = ActionRegistry::new();
    actions
        .register(CaretFixture)
        .expect("Register caret fixture");
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let bytes = foundation_core::valtron::block_on_future_scoped(core.open_index::<CaretFixture>())
        .expect("Open caret fixture");
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Verify caret frame");
    let view = DesktopView::from_frame(&frame, &limits).expect("Mount caret view");
    let theme = GeneratedTheme::from_static("", &[])
        .with_native_manifest(
            r##"{
                "search-style": {
                    "fill-width": ["true", "true"],
                    "height": ["48", "48"],
                    "padding-horizontal": ["16", "16"],
                    "border-width": ["1", "1"],
                    "border-color": ["#d9e0eb", "#27272a"],
                    "border-radius": ["12", "12"],
                    "background": ["#ffffff", "#18181b"],
                    "color": ["#17243b", "#f1f4fb"],
                    "placeholder-color": ["#495975", "#c6d0e4"],
                    "font-size": ["16", "16"],
                    "search-icon": ["true", "true"]
                },
                "plain-style": {
                    "fill-width": ["true", "true"],
                    "height": ["36", "36"],
                    "padding-horizontal": ["10", "10"],
                    "border-width": ["1", "1"],
                    "border-color": ["#d9e0eb", "#27272a"],
                    "border-radius": ["6", "6"],
                    "background": ["#ffffff", "#18181b"],
                    "color": ["#0a0a0a", "#fafafa"],
                    "placeholder-color": ["#737373", "#a3a3a3"],
                    "font-size": ["14", "14"]
                }
            }"##,
        )
        .expect("Compile caret test theme");
    (core, view, theme)
}

fn find_caret_quads(
    host: &mut HeadlessDesktop,
    field_name: &str,
    expected_rgb: u32,
) -> Vec<gpui::Bounds<gpui::ScaledPixels>> {
    let field = host.named_bounds(field_name).expect("Field bounds exist");
    let scale = host.scale_factor();
    let scaled_field = field.scale(scale);
    let min_width = px(1.0);
    let max_width = px(2.0).scale(scale);
    let min_height = px(8.0).scale(scale);
    let color: gpui::Background = gpui::rgb(expected_rgb).into();
    host.painted_quads()
        .into_iter()
        .filter(|quad| {
            scaled_field.contains(&quad.bounds.center())
                && quad.background == color
                && quad.bounds.size.width >= min_width.scale(1.0)
                && quad.bounds.size.width <= max_width
                && quad.bounds.size.height >= min_height
        })
        .map(|quad| quad.bounds)
        .collect()
}

// WHY: Focused search and text inputs must paint a crisp blinking caret at the active cursor position.
// WHAT: Verify empty placeholder carets, post-typing movement, 500ms blink toggles, reduce-motion steadiness, and unfocused silence.
#[valtron_test]
async fn focused_search_and_text_inputs_paint_and_blink_caret() {
    let (core, view, theme) = build_fixture();
    let mut host =
        HeadlessDesktop::open_with_theme(view, Some(core), size(px(480.), px(320.)), theme);

    let search_color = if host.is_dark() { 0x00f1_f4fb } else { 0x0017_243b };
    let plain_color = if host.is_dark() { 0x00fa_fafa } else { 0x000a_0a0a };

    assert!(host.focus_named("search-box"));
    let search_bounds = host.named_bounds("search-box").unwrap();
    let scale = host.scale_factor();
    let initial_carets = find_caret_quads(&mut host, "search-box", search_color);
    assert_eq!(
        initial_carets.len(),
        1,
        "Empty focused search input must paint one caret quad"
    );
    let empty_caret_x = initial_carets[0].origin.x;
    assert!(
        empty_caret_x > (search_bounds.origin.x + px(28.0)).scale(scale),
        "Caret must start after leading search icon and padding, got {empty_caret_x:?}"
    );

    host.advance_animation(Duration::from_millis(500));
    assert!(
        find_caret_quads(&mut host, "search-box", search_color).is_empty(),
        "Caret must hide at the 500ms blink interval"
    );

    host.advance_animation(Duration::from_millis(500));
    assert_eq!(
        find_caret_quads(&mut host, "search-box", search_color).len(),
        1,
        "Caret must reappear at the 1000ms blink interval"
    );

    host.advance_animation(Duration::from_millis(500));
    assert!(
        find_caret_quads(&mut host, "search-box", search_color).is_empty(),
        "Caret must hide again at the 1500ms blink interval"
    );

    for key in ["b", "u", "t", "t", "o", "n"] {
        host.press_key(key);
    }
    let typed_carets = find_caret_quads(&mut host, "search-box", search_color);
    assert_eq!(
        typed_carets.len(),
        1,
        "Keystrokes must immediately show the caret"
    );
    assert!(
        typed_carets[0].origin.x > empty_caret_x,
        "Caret must advance right after typing: empty={empty_caret_x:?}, typed={:?}",
        typed_carets[0].origin.x
    );

    host.advance_animation(Duration::from_millis(500));
    assert!(
        find_caret_quads(&mut host, "search-box", search_color).is_empty(),
        "Caret must blink off 500ms after the last keystroke"
    );

    host.set_reduce_motion(true);
    assert_eq!(
        find_caret_quads(&mut host, "search-box", search_color).len(),
        1,
        "Reduced motion must keep the focused caret steady"
    );
    host.advance_animation(Duration::from_millis(500));
    assert_eq!(
        find_caret_quads(&mut host, "search-box", search_color).len(),
        1,
        "Reduced motion caret must remain visible across ticks"
    );
    host.set_reduce_motion(false);

    assert!(host.focus_named("plain-box"));
    assert!(
        find_caret_quads(&mut host, "search-box", search_color).is_empty(),
        "Blurred search input must not paint a caret"
    );
    let plain_empty = find_caret_quads(&mut host, "plain-box", plain_color);
    assert_eq!(
        plain_empty.len(),
        1,
        "Empty focused plain text input must paint a caret"
    );
    host.press_key("x");
    host.press_key("y");
    let plain_typed = find_caret_quads(&mut host, "plain-box", plain_color);
    assert_eq!(plain_typed.len(), 1);
    assert!(plain_typed[0].origin.x > plain_empty[0].origin.x);

    assert!(host.focus_named("blur-target"));
    assert_eq!(
        find_caret_quads(&mut host, "search-box", search_color),
        Vec::new()
    );
    assert_eq!(
        find_caret_quads(&mut host, "plain-box", plain_color),
        Vec::new()
    );
}

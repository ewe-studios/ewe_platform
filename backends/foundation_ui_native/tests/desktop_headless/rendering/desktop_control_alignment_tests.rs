//! Verify painted text alignment for buttons, input boxes, and selection boxes on desktop.

use foundation_core::valtron::valtron_test;
use foundation_resources::BundledLaunchAssets;
use foundation_ui::components::{
    Button, CancelButton, Dialog, TextInput, Textarea,
    pickers::{Select, SelectActions, SelectOption, SelectState},
};
use foundation_ui_native::{
    NativeCore, NativePlatform,
    desktop::{DesktopView, GeneratedTheme, HeadlessDesktop, LaunchAssets, px, size},
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{RenderPlatform, ViewIds, index_content, template_types::Html},
};
use foundation_ui_wire::{OwnedFrame, WireLimits};

struct AlignmentFixture(Html);
struct AlignmentIndex;

#[foundation_ui_runtime::view_defaults(name = "desktop_control_alignment_fixture")]
impl RenderPlatform for AlignmentIndex {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let view = ctx
            .get::<AlignmentFixture>()
            .expect("Read alignment fixture");
        index_content(ctx, view.0.clone()).await
    }
}

fn open_fixture(view: Html, manifest: &str) -> HeadlessDesktop {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(AlignmentFixture(view));
    let mut actions = ActionRegistry::new();
    actions
        .register(AlignmentIndex)
        .expect("Register alignment fixture");
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let bytes =
        foundation_core::valtron::block_on_future_scoped(core.open_index::<AlignmentIndex>())
            .expect("Open alignment fixture");
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Verify alignment frame");
    let desktop_view = DesktopView::from_frame(&frame, &limits).expect("Mount alignment view");
    let theme = GeneratedTheme::from_static("", &[])
        .with_native_manifest(manifest)
        .expect("Compile alignment test theme");
    let launch = LaunchAssets::new(
        BundledLaunchAssets {
            png: include_bytes!("../../acceptance/hello/app/public/splash.png"),
            light: 0,
            dark: 0,
        },
        "Alignment fixture",
    );
    HeadlessDesktop::open_with_launch_and_platform_text(
        desktop_view,
        Some(core),
        size(px(640.), px(480.)),
        theme,
        &launch,
        true,
    )
}

#[derive(Clone, Copy, Debug)]
struct GlyphBox {
    min_x: f32,
    max_x: f32,
    min_y: f32,
    max_y: f32,
}

impl GlyphBox {
    fn center_x(self) -> f32 {
        f32::midpoint(self.min_x, self.max_x)
    }

    fn center_y(self) -> f32 {
        f32::midpoint(self.min_y, self.max_y)
    }
}

fn painted_glyph_box(host: &mut HeadlessDesktop, name: &str) -> GlyphBox {
    let bounds = host
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Read bounds for {name}"));
    let scale = host.scale_factor();
    let scaled = bounds.scale(scale);
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    let mut count = 0usize;

    for sprite in host.painted_monochrome_sprites() {
        let center = sprite.bounds.center();
        if !scaled.contains(&center) {
            continue;
        }
        let left = sprite.bounds.origin.x.0 / scale;
        let top = sprite.bounds.origin.y.0 / scale;
        let right = (sprite.bounds.origin.x.0 + sprite.bounds.size.width.0) / scale;
        let bottom = (sprite.bounds.origin.y.0 + sprite.bounds.size.height.0) / scale;
        min_x = min_x.min(left);
        max_x = max_x.max(right);
        min_y = min_y.min(top);
        max_y = max_y.max(bottom);
        count += 1;
    }

    assert!(
        count > 0,
        "Expected painted text glyphs inside {name} (bounds={bounds:?})"
    );
    GlyphBox {
        min_x,
        max_x,
        min_y,
        max_y,
    }
}

const VERTICAL_TOLERANCE_PX: f32 = 3.5;
const HORIZONTAL_TOLERANCE_PX: f32 = 3.5;

fn assert_vertically_centered(host: &mut HeadlessDesktop, name: &str) {
    let bounds = host.named_bounds(name).expect("Read control bounds");
    let box_y = f32::from(bounds.center().y);
    let glyphs = painted_glyph_box(host, name);
    let delta_y = (glyphs.center_y() - box_y).abs();
    assert!(
        delta_y <= VERTICAL_TOLERANCE_PX,
        "Expected {name} text to be vertically centered (glyph_y={:.2}, box_y={:.2}, delta={:.2})",
        glyphs.center_y(),
        box_y,
        delta_y,
    );
}

fn assert_horizontally_centered(host: &mut HeadlessDesktop, name: &str) {
    let bounds = host.named_bounds(name).expect("Read control bounds");
    let box_x = f32::from(bounds.center().x);
    let glyphs = painted_glyph_box(host, name);
    let delta_x = (glyphs.center_x() - box_x).abs();
    assert!(
        delta_x <= HORIZONTAL_TOLERANCE_PX,
        "Expected {name} text to be horizontally centered (glyph_x={:.2}, box_x={:.2}, delta={:.2})",
        glyphs.center_x(),
        box_x,
        delta_x,
    );
}

#[valtron_test]
async fn standard_and_left_aligned_buttons_align_painted_text_consistently() {
    let standard = Button::new(
        "btn-standard",
        "Confirm",
        "host:desktop_control_alignment_fixture",
    )
    .with_utility_classes("fixed-btn")
    .render(true);
    let left_aligned = Button::new("btn-left", "Left", "host:desktop_control_alignment_fixture")
        .with_utility_classes("left-btn")
        .render(true);
    let view = html! {
        <Stack id="btn-root" padding="20" spacing="12">
            {standard}
            {left_aligned}
        </Stack>
    };
    let manifest = r##"{
        "fixed-btn": {
            "keep-button-palette": ["true", "true"],
            "width": ["180", "180"],
            "height": ["36", "36"],
            "padding-horizontal": ["12", "12"],
            "padding-vertical": ["0", "0"],
            "border-width": ["1", "1"],
            "border-color": ["#171717", "#fafafa"],
            "background": ["#171717", "#fafafa"],
            "color": ["#ffffff", "#171717"],
            "font-size": ["14", "14"]
        },
        "left-btn": {
            "keep-button-palette": ["true", "true"],
            "width": ["220", "220"],
            "height": ["36", "36"],
            "padding-horizontal": ["12", "12"],
            "padding-vertical": ["0", "0"],
            "border-width": ["1", "1"],
            "border-color": ["#e5e5e5", "#2a2a2a"],
            "background": ["#ffffff", "#151515"],
            "color": ["#0a0a0a", "#fafafa"],
            "font-size": ["14", "14"],
            "text-align": ["left", "left"]
        }
    }"##;
    let mut host = open_fixture(view, manifest);

    assert_vertically_centered(&mut host, "btn-standard");
    assert_horizontally_centered(&mut host, "btn-standard");

    assert_vertically_centered(&mut host, "btn-left");
    let left_bounds = host.named_bounds("btn-left").expect("Read left button");
    let left_box_x = f32::from(left_bounds.center().x);
    let left_glyphs = painted_glyph_box(&mut host, "btn-left");
    assert!(
        left_glyphs.center_x() < left_box_x - 20.0,
        "Expected left-aligned button text to stay near the left edge (glyph_x={:.2}, box_x={:.2})",
        left_glyphs.center_x(),
        left_box_x,
    );
}

#[valtron_test]
async fn dialog_popup_buttons_center_painted_text_without_extra_classes() {
    let cancel = CancelButton::new(
        "dlg-cancel",
        "Cancel",
        "host:desktop_control_alignment_fixture",
    )
    .with_utility_classes("dlg-outline")
    .render(true);
    let confirm = Button::new(
        "dlg-confirm",
        "Confirm",
        "host:desktop_control_alignment_fixture",
    )
    .with_utility_classes("dlg-primary")
    .render(true);
    let footer = Dialog::footer("8", [cancel, confirm]);
    let dialog = Dialog::new("dlg-modal", "Confirm action")
        .with_style_class("dlg-surface")
        .render_sections(
            "dlg-content",
            "",
            "12",
            None,
            [html! { <Text id="dlg-copy">Proceed with action?</Text> }],
            Some(footer),
        );
    let view = html! { <Stack id="dlg-root">{dialog}</Stack> };
    let manifest = r##"{
        "dlg-surface": {
            "width": ["400", "400"],
            "padding": ["20", "20"],
            "background": ["#ffffff", "#171717"],
            "border-width": ["1", "1"],
            "border-color": ["#e5e5e5", "#2a2a2a"],
            "border-radius": ["8", "8"]
        },
        "dlg-outline": {
            "keep-button-palette": ["true", "true"],
            "width": ["120", "120"],
            "height": ["36", "36"],
            "padding-horizontal": ["10", "10"],
            "padding-vertical": ["0", "0"],
            "border-width": ["1", "1"],
            "border-color": ["#e5e5e5", "#2a2a2a"],
            "background": ["#ffffff", "#151515"],
            "color": ["#0a0a0a", "#fafafa"],
            "font-size": ["14", "14"]
        },
        "dlg-primary": {
            "keep-button-palette": ["true", "true"],
            "width": ["120", "120"],
            "height": ["36", "36"],
            "padding-horizontal": ["12", "12"],
            "padding-vertical": ["0", "0"],
            "border-width": ["1", "1"],
            "border-color": ["#171717", "#fafafa"],
            "background": ["#171717", "#fafafa"],
            "color": ["#ffffff", "#171717"],
            "font-size": ["14", "14"]
        }
    }"##;
    let mut host = open_fixture(view, manifest);

    assert_vertically_centered(&mut host, "dlg-cancel");
    assert_horizontally_centered(&mut host, "dlg-cancel");
    assert_vertically_centered(&mut host, "dlg-confirm");
    assert_horizontally_centered(&mut host, "dlg-confirm");
}

#[valtron_test]
async fn input_boxes_center_single_line_text_and_keep_textarea_top_aligned() {
    let placeholder_input = TextInput::new("input-placeholder", "Name")
        .with_placeholder("Enter name")
        .with_utility_classes("single-input")
        .render("");
    let value_input = TextInput::new("input-value", "Author")
        .with_placeholder("Enter author")
        .with_utility_classes("single-input")
        .render("Ada Lovelace");
    let search_input = TextInput::new("input-search", "Search")
        .with_search_icon()
        .with_placeholder("Find item")
        .with_utility_classes("search-input")
        .render("");
    let textarea = Textarea::new("input-area", "Notes")
        .with_placeholder("Write notes")
        .with_utility_classes("multi-input")
        .render("Top line", true);
    let view = html! {
        <Stack id="inputs-root" padding="20" spacing="12">
            {placeholder_input}
            {value_input}
            {search_input}
            {textarea}
        </Stack>
    };
    let manifest = r##"{
        "single-input": {
            "width": ["240", "240"],
            "height": ["36", "36"],
            "padding-horizontal": ["10", "10"],
            "border-width": ["1", "1"],
            "border-color": ["#d9e0eb", "#27272a"],
            "background": ["#ffffff", "#18181b"],
            "color": ["#0a0a0a", "#fafafa"],
            "placeholder-color": ["#737373", "#a3a3a3"],
            "font-size": ["14", "14"]
        },
        "search-input": {
            "width": ["240", "240"],
            "height": ["44", "44"],
            "padding-horizontal": ["12", "12"],
            "border-width": ["1", "1"],
            "border-color": ["#d9e0eb", "#27272a"],
            "background": ["#ffffff", "#18181b"],
            "color": ["#0a0a0a", "#fafafa"],
            "placeholder-color": ["#737373", "#a3a3a3"],
            "font-size": ["14", "14"],
            "search-icon": ["true", "true"]
        },
        "multi-input": {
            "width": ["240", "240"],
            "height": ["96", "96"],
            "padding": ["8", "8"],
            "border-width": ["1", "1"],
            "border-color": ["#d9e0eb", "#27272a"],
            "background": ["#ffffff", "#18181b"],
            "color": ["#0a0a0a", "#fafafa"],
            "font-size": ["14", "14"]
        }
    }"##;
    let mut host = open_fixture(view, manifest);

    assert_vertically_centered(&mut host, "input-placeholder");
    assert_vertically_centered(&mut host, "input-value");
    assert_vertically_centered(&mut host, "input-search");

    let area_bounds = host.named_bounds("input-area").expect("Read textarea");
    let area_box_y = f32::from(area_bounds.center().y);
    let area_glyphs = painted_glyph_box(&mut host, "input-area");
    assert!(
        area_glyphs.center_y() < area_box_y - 12.0,
        "Expected textarea text to stay top-aligned (glyph_y={:.2}, box_y={:.2})",
        area_glyphs.center_y(),
        area_box_y,
    );
}

#[valtron_test]
async fn selection_box_triggers_center_placeholder_and_selected_labels_vertically() {
    let options = vec![
        SelectOption::new("apple", "Apple"),
        SelectOption::new("pear", "Pear"),
    ];
    let actions = SelectActions::single("host:desktop_control_alignment_fixture");
    let empty_select = Select::new(
        "select-empty",
        "Choose fruit",
        actions.clone(),
        options.clone(),
    )
    .with_trigger_classes("select-trigger", "select-trigger")
    .render(&SelectState::default(), true);
    let chosen_state = SelectState::with_selected("apple");
    let chosen_select = Select::new("select-chosen", "Choose fruit", actions, options)
        .with_trigger_classes("select-trigger", "select-trigger")
        .render(&chosen_state, true);
    let view = html! {
        <Stack id="select-root" padding="20" spacing="12">
            {empty_select}
            {chosen_select}
        </Stack>
    };
    let manifest = r##"{
        "select-trigger": {
            "keep-button-palette": ["true", "true"],
            "width": ["220", "220"],
            "height": ["36", "36"],
            "padding-horizontal": ["12", "12"],
            "padding-vertical": ["0", "0"],
            "border-width": ["1", "1"],
            "border-color": ["#e5e5e5", "#2a2a2a"],
            "background": ["#ffffff", "#151515"],
            "color": ["#0a0a0a", "#fafafa"],
            "font-size": ["14", "14"],
            "justify-content": ["space-between", "space-between"]
        }
    }"##;
    let mut host = open_fixture(view, manifest);

    assert_vertically_centered(&mut host, "select-empty");
    assert_vertically_centered(&mut host, "select-chosen");
}

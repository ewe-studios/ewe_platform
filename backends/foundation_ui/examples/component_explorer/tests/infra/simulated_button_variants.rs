//! Translate Button gallery controls and inputs for the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use crate::{
    button::variants::protocol::{
        ButtonSize, ButtonVariantsPanel, Control, Example, GalleryOption, GroupChoice, InputResult,
        Key, Progress, Ring, Text, Variant,
    },
    simulated_button::{click, open_gallery, Rect, Section},
};

pub(crate) const REVIEW_WIDTHS: [f32; 2] = [1320., 640.];

pub(crate) struct DesktopButtonVariants(HeadlessDesktop);

impl DesktopButtonVariants {
    pub(crate) async fn open(server: bool, widths: &[f32]) -> Self {
        let mut desktop = open_gallery(server).await;
        for &width in widths {
            desktop.resize(size(px(width), px(760.)));
        }
        Self(desktop)
    }
}

pub(crate) fn show_choices(desktop: &mut HeadlessDesktop, control: Control) -> bool {
    let menu = match control {
        Control::Option(_) => "button-options",
        Control::Size(_) => "story-size",
        _ => return true,
    };
    if desktop.named_bounds(control_name(control)).is_none() {
        let accepted = desktop.enter_named(menu);
        desktop.redraw();
        return accepted;
    }
    true
}

impl ButtonVariantsPanel for DesktopButtonVariants {
    fn focus(&mut self, control: Control) -> InputResult {
        self.0.focus_named(control_name(control)).into()
    }

    fn press(&mut self, key: Key) {
        self.0.press_key(match key {
            Key::Enter => "enter",
            Key::Space => "space",
            Key::Tab => "tab",
            Key::ShiftTab => "shift-tab",
        });
        self.0.redraw();
    }

    fn enter(&mut self, control: Control) -> InputResult {
        if !show_choices(&mut self.0, control) {
            return InputResult::Rejected;
        }
        let accepted = self.0.enter_named(control_name(control));
        self.0.redraw();
        accepted.into()
    }

    fn invoke(&mut self, control: Control) -> InputResult {
        let invoked = self.0.invoke_named(control_name(control));
        self.0.redraw();
        invoked.into()
    }

    fn reveal_final_example(&mut self) {
        scroll_to_final_example(&mut self.0);
    }

    fn click_final_example(&mut self) {
        click(
            &mut self.0,
            control_name(Control::Example(Example::CustomOutlineWithIcon)),
        );
    }

    fn is_focused(&mut self, control: Control) -> bool {
        self.0.focused_name().as_deref() == Some(control_name(control))
    }

    fn surface_error(&self) -> Option<String> {
        self.0.surface_error()
    }
    fn open_choices(&mut self, control: Control) -> bool {
        show_choices(&mut self.0, control)
    }
    fn show_progress(&mut self, value: Progress) {
        reveal_ring(&mut self.0, value);
    }
    fn ring(&mut self, value: Progress) -> Ring {
        read_ring(&mut self.0, value)
    }
    fn selection(&mut self, control: Control) -> Option<bool> {
        self.0.selected_flag(control_name(control))
    }

    fn text(&mut self, text: Text) -> Option<String> {
        let name = match text {
            Text::Title => "panel-title",
            Text::Label(control) => control_name(control),
            Text::LastAction => "button-demo-last-action",
            Text::ExampleCount => "button-demo-activation-count",
        };
        self.0.named_text(name)
    }
}

/// Read the percentage from the painted arc. The adjacent caption is always Installing...
fn reveal_ring(d: &mut HeadlessDesktop, value: Progress) {
    let ring = format!("{}-ring", control_name(Control::Progress(value)));
    let target = d.named_bounds(&ring).unwrap();
    let viewport = d.named_bounds("panel-detail-scroll").unwrap();
    d.scroll_to_offset(
        "panel-detail-scroll",
        viewport.center().y - target.center().y,
    );
}
fn read_ring(d: &mut HeadlessDesktop, value: Progress) -> Ring {
    let ring = format!("{}-ring", control_name(Control::Progress(value)));
    let viewport = d.named_bounds("panel-detail-scroll").unwrap();
    let center = d.named_bounds(&ring).unwrap().center();
    let points = d.plot_mark_points(&ring, "fill").unwrap();
    let angles = points
        .iter()
        .map(|p| f32::from(p.x - center.x).atan2(f32::from(center.y - p.y)))
        .collect::<Vec<_>>();
    let sweep: f32 = angles
        .windows(2)
        .map(|w| (w[1] - w[0]).rem_euclid(std::f32::consts::TAU))
        .sum();
    Ring {
        percentage: format!("{:.0}%", 100. * sweep / std::f32::consts::TAU),
        visible: viewport.contains(&center),
        dark: d.is_dark(),
        fill: d.plot_mark_color(&ring, "fill"),
        track: d.plot_mark_color(&ring, "track"),
    }
}

pub(crate) fn scroll_to_final_example(desktop: &mut HeadlessDesktop) {
    let scroll = desktop
        .named_bounds("panel-detail-scroll")
        .expect("Measure the detail scroll region");
    let final_example = control_name(Control::Example(Example::CustomOutlineWithIcon));
    for _ in 0..12 {
        let button = desktop
            .named_bounds(final_example)
            .expect("Measure the final example");
        if scroll.contains(&button.center()) {
            break;
        }
        desktop.scroll_event(ScrollEvent {
            position: scroll.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-320.))),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        desktop.redraw();
    }
}

pub(crate) fn control_name(control: Control) -> &'static str {
    match control {
        Control::Variant(variant) => match variant {
            Variant::Default => "button-0",
            Variant::Primary => "button-1",
            Variant::Secondary => "button-2",
            Variant::Danger => "button-4",
            Variant::Warning => "button-4-warning",
            Variant::Success => "button-4-success",
            Variant::Info => "button-5-info",
            Variant::Ghost => "button-5-ghost",
            Variant::Link => "button-5-link",
            Variant::Text => "button-5-text",
            Variant::OutlinePrimary => "button-outline-1",
            Variant::OutlineNormal => "button-outline-2",
            Variant::OutlineDanger => "button-outline-4-danger",
            Variant::OutlineWarning => "button-outline-4-warning",
            Variant::OutlineSuccess => "button-outline-4-success",
            Variant::OutlineInfo => "button-outline-5-info",
            Variant::OutlineGhost => "button-outline-5-ghost",
            Variant::OutlineLink => "button-outline-5-link",
            Variant::OutlineText => "button-outline-5-text",
        },
        Control::Example(example) => match example {
            Example::PressMe => "custom-pressed-style",
            Example::IconConfirm => "button-icon-1",
            Example::IconAbort => "button-icon-2",
            Example::IconMaximize => "button-icon-3",
            Example::IconCustomChild => "button-icon-4",
            Example::IconGhostConfirm => "button-icon-5-ghost",
            Example::IconLink => "button-icon-6-link",
            Example::IconText => "button-icon-6-text",
            Example::CaretPrimary => "button-dropdown-caret-primary",
            Example::CaretDefault => "button-dropdown-caret-default",
            Example::CaretSecondary => "button-outline-3",
            Example::CaretGhost => "button-dropdown-caret-ghost",
            Example::CaretLink => "button-dropdown-caret-link",
            Example::CaretSmall => "button-dropdown-caret-small",
            Example::HorizontalOne => "button-one",
            Example::HorizontalTwo => "button-two",
            Example::HorizontalThree => "button-three",
            Example::VerticalOne => "button-vertical-one",
            Example::VerticalTwo => "button-vertical-two",
            Example::VerticalThree => "button-vertical-three",
            Example::Search => "icon-button-primary",
            Example::Info => "icon-button-secondary",
            Example::Close => "icon-button-danger",
            Example::SmallSearch => "icon-button-small-primary",
            Example::OutlineSearch => "icon-button-outline",
            Example::GhostBack => "icon-button-ghost",
            Example::Favorite => "icon-button-9",
            Example::Custom => "button-6-custom",
            Example::CustomOutline => "button-outline-6-custom",
            Example::CustomOutlineWithIcon => "button-outline-6-custom-1",
        },
        Control::Progress(progress) => match progress {
            Progress::Percent25 => "progress-button-1",
            Progress::Percent35 => "progress-button-2",
            Progress::Percent68 => "progress-button-3",
            Progress::Percent85 => "progress-button-4",
        },
        Control::Option(option) => match option {
            GalleryOption::Disabled => "button-option-disabled",
            GalleryOption::Loading => "button-option-loading",
            GalleryOption::Selected => "button-option-selected",
            GalleryOption::Compact => "button-option-compact",
            GalleryOption::Shadow => "button-option-shadow",
            GalleryOption::Multiple => "button-option-multiple",
        },
        Control::Choice(choice) => match choice {
            GroupChoice::Loading => "loading-toggle-button",
            GroupChoice::Disabled => "disabled-toggle-button",
            GroupChoice::Selected => "selected-toggle-button",
            GroupChoice::Compact => "compact-toggle-button",
        },
        Control::Size(size) => match size {
            ButtonSize::ExtraSmall => "button-size-xs",
            ButtonSize::Small => "button-size-small",
            ButtonSize::Medium => "button-size-medium",
            ButtonSize::Large => "button-size-large",
        },
    }
}

use foundation_ui_native::desktop::{DesktopNode, DesktopView};
use foundation_ui_wire::{
    drawing::{unpack_drawing, Drawing},
    writer::columnar_rows,
    OwnedFrame, PropValueT, UiOperationT, WireLimits,
};
use std::collections::BTreeMap;

/// Read the actual view and the drawing commands from the same delivery.
pub(crate) struct Gallery {
    view: DesktopView,
    drawings: BTreeMap<u32, Drawing>,
}

impl Gallery {
    pub(crate) async fn read(server: bool) -> Self {
        let (mut view, core) = crate::catalog(server).await;
        let limits = WireLimits::default();
        let mut drawings = BTreeMap::new();
        let steps = &["catalog-components", "Button"];
        for &name in steps {
            let (action, event) = find(view.root(), name)
                .tap_action()
                .expect("Open the gallery route");
            let bytes = core
                .trigger(action.to_owned(), event)
                .await
                .unwrap()
                .expect("Receive the view");
            let frame = OwnedFrame::new(bytes, &limits).unwrap();
            view.apply_frame(&frame, &limits).unwrap();
            if name == *steps.last().unwrap() {
                for message in frame
                    .view()
                    .kind_as_frame_message()
                    .unwrap()
                    .messages()
                    .unwrap()
                {
                    let Some(place) = message.operation().unwrap().ui_as_place() else {
                        continue;
                    };
                    for operation in place.operations().into_iter().flatten() {
                        let mut rows = vec![operation.unpack().ui];
                        if let Some(batch) = operation.columnar() {
                            rows.extend(columnar_rows(batch).unwrap());
                        }
                        for row in rows {
                            if let UiOperationT::SetProp(prop) = row {
                                if let PropValueT::Drawing(value) = prop.value {
                                    drawings.insert(prop.node_id, unpack_drawing(&value).unwrap());
                                }
                            }
                        }
                    }
                }
            }
        }
        Self { view, drawings }
    }

    fn node(&self, name: &str) -> &DesktopNode {
        find(self.view.root(), name)
    }

    fn drawing(&self, name: &str) -> &Drawing {
        self.drawings
            .get(&self.node(name).id())
            .unwrap_or_else(|| panic!("Read drawing {name}"))
    }
}

pub(crate) fn visible(node: &DesktopNode) -> Vec<&DesktopNode> {
    let mut nodes = vec![];
    if !node.is_hidden() {
        nodes.push(node);
        for child in node.children() {
            nodes.extend(visible(child));
        }
    }
    nodes
}

pub(crate) fn find<'a>(node: &'a DesktopNode, name: &str) -> &'a DesktopNode {
    visible(node)
        .into_iter()
        .find(|n| n.name() == Some(name))
        .unwrap_or_else(|| panic!("Read visible {name}"))
}

/// Sample the solid face at the scaled target bounds, excluding the border and glyphs.
fn face_fill(desktop: &mut HeadlessDesktop, name: &str) -> gpui::Rgba {
    desktop.redraw();
    let bounds = desktop
        .named_bounds(name)
        .unwrap()
        .scale(desktop.scale_factor());
    desktop
        .painted_quads()
        .into_iter()
        .filter(|quad| quad.bounds == bounds)
        .filter_map(|quad| quad.background.as_solid())
        .find(|color| color.a > 0.)
        .unwrap_or_else(|| panic!("Missing painted fill for {name}"))
        .into()
}

/// Read the five frames before any assertions about the colors.
pub(crate) fn custom_pointer_fills(desktop: &mut HeadlessDesktop, name: &str) -> PointerSamples {
    scroll_to_final_example(desktop);
    let viewport = desktop.named_bounds("panel-detail-scroll").unwrap();
    let bounds = desktop.named_bounds(name).unwrap();
    let inside = bounds.center();
    let outside = point(inside.x, bounds.top() - px(8.));

    desktop.pointer_hover(outside);
    let idle = face_fill(desktop, name);
    desktop.pointer_hover(inside);
    let hover = face_fill(desktop, name);
    desktop.pointer_press(inside);
    let held = face_fill(desktop, name);
    desktop.pointer_release(inside);
    let released = face_fill(desktop, name);
    desktop.pointer_hover(outside);
    let exited = face_fill(desktop, name);
    PointerSamples {
        colors: [idle, hover, held, released, exited].map(channels),
        both_in_view: viewport.contains(&inside) && viewport.contains(&outside),
        exit_inside: bounds.contains(&outside),
    }
}

pub(crate) struct Artwork {
    pub source: String,
    pub contours: Vec<u8>,
}
pub(crate) fn kit_art(asset: &str) -> Vec<u8> {
    let reference = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../.workbenches/foundation_ui_platforms/design/kit-icons")
        .join(format!("{asset}.svg"));
    std::fs::read(reference).expect("Read the approved symbol")
}
fn artwork(node: &DesktopNode) -> Artwork {
    let source = node
        .image_source()
        .expect("Read the icon source")
        .to_owned();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("web")
        .join(source.trim_start_matches('/'));
    Artwork {
        source,
        contours: std::fs::read(path).expect("Read the delivered symbol"),
    }
}
pub(crate) struct PaintedSymbol {
    pub artwork: Artwork,
    pub color: [f32; 4],
    pub rotation: f32,
    pub offset: [f32; 2],
    pub in_mask: bool,
}
pub(crate) struct PointerSamples {
    pub colors: [[f32; 4]; 5],
    pub both_in_view: bool,
    pub exit_inside: bool,
}

impl DesktopButtonVariants {
    pub(crate) async fn review(server: bool, width: f32) -> Self {
        Self(crate::simulated_button::open(server, width).await)
    }
    pub(crate) fn title(&mut self) -> Option<String> {
        self.0.named_text("panel-title")
    }
    pub(crate) fn use_reference_window(&mut self) {
        self.0.resize(size(px(1141.), px(1399.)));
    }
    pub(crate) fn return_to_top(&mut self) {
        self.0.scroll_to_offset("panel-detail-scroll", px(0.));
        self.0.redraw();
    }
    pub(crate) fn dark(&mut self) -> bool {
        self.0.is_dark()
    }
    pub(crate) fn change_theme(&mut self) -> bool {
        let result = self.0.enter_named("catalog-theme");
        self.0.redraw();
        result
    }
    pub(crate) fn options(&mut self) -> bool {
        let result = self.0.enter_named("button-options");
        self.0.redraw();
        result
    }
    pub(crate) fn toolbar(&mut self) -> [(Option<String>, Rect); 2] {
        ["story-size", "button-options"].map(|id| (self.0.named_text(id), self.bounds(id).into()))
    }
    fn bounds(&self, id: &str) -> gpui::Bounds<gpui::Pixels> {
        self.0
            .named_bounds(id)
            .unwrap_or_else(|| panic!("Measure {id}"))
    }
    pub(crate) fn face(&self, c: Control) -> Rect {
        self.bounds(control_name(c)).into()
    }
    pub(crate) fn glyph(&self, c: Control) -> Option<Rect> {
        self.0
            .named_bounds(&format!("{}-glyph", control_name(c)))
            .map(Rect::from)
    }
    pub(crate) fn busy(&self, c: Control) -> Option<Rect> {
        self.0
            .named_bounds(&format!("{}-busy", control_name(c)))
            .map(Rect::from)
    }
    pub(crate) fn viewport(&self) -> Rect {
        self.bounds("panel-detail-scroll").into()
    }
    pub(crate) fn section(&self, key: Section) -> Rect {
        self.bounds(&format!("button-section-{}", key.key())).into()
    }
    pub(crate) fn label(&mut self, c: Control) -> Option<String> {
        self.0.named_text(control_name(c))
    }
    pub(crate) fn mark(&self, c: Control) -> Option<String> {
        self.0.named_menu_mark(control_name(c))
    }
    pub(crate) fn tint(&mut self, c: Control) -> Option<String> {
        self.0.named_text_color(control_name(c))
    }
    pub(crate) fn expanded(&self, c: Control) -> bool {
        self.0.named_expanded(control_name(c)).unwrap_or(false)
    }
    pub(crate) fn controls(&self) -> serde_json::Value {
        let mut tree: serde_json::Value =
            serde_json::from_str(&self.0.current_accessibility_tree().unwrap()).unwrap();
        tree["frame"]["rendered_at"] = serde_json::Value::Null;
        tree
    }
    pub(crate) fn shadow_layers(&mut self, c: Control) -> Vec<f32> {
        self.0.redraw();
        let scale = self.0.scale_factor();
        let face = self.bounds(control_name(c)).scale(scale);
        let mut layers = self
            .0
            .painted_shadows()
            .into_iter()
            .filter(|s| face.contains(&s.shape_bounds.center()))
            .map(|s| s.blur_radius.0 / scale)
            .collect::<Vec<_>>();
        layers.sort_by(f32::total_cmp);
        layers
    }
    pub(crate) fn hold(&mut self, c: Control) {
        self.0.pointer_press(self.bounds(control_name(c)).center());
    }
    pub(crate) fn release(&mut self, c: Control) {
        self.0
            .pointer_release(self.bounds(control_name(c)).center());
    }
    pub(crate) fn pointer_samples(&mut self, c: Control) -> PointerSamples {
        custom_pointer_fills(&mut self.0, control_name(c))
    }
    pub(crate) fn symbol(&mut self, c: Control, loading: bool) -> PaintedSymbol {
        let suffix = if loading { "busy" } else { "glyph" };
        let id = format!("{}-{suffix}", control_name(c));
        let path = self
            .0
            .resolved_image_path(&id)
            .expect("Resolve the painted symbol");
        let source = self.0.image_source(&id).expect("Read the painted symbol");
        let artwork = Artwork {
            source,
            contours: std::fs::read(path.as_ref()).expect("Read symbol contours"),
        };
        let target = self.bounds(&id).scale(self.0.scale_factor()).center();
        let distance = |sprite: &gpui::MonochromeSprite| {
            let p = sprite.bounds.center();
            (target.x.0 - p.x.0).hypot(target.y.0 - p.y.0)
        };
        let sprite = self
            .0
            .painted_monochrome_sprites()
            .into_iter()
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
            .expect("Read painted sprites");
        let center = sprite.bounds.center();
        let matrix = sprite.transformation.rotation_scale;
        PaintedSymbol {
            artwork,
            color: channels(sprite.color.into()),
            rotation: matrix[1][0].atan2(matrix[0][0]),
            offset: [center.x.0 - target.x.0, center.y.0 - target.y.0],
            in_mask: sprite.content_mask.bounds.contains(&center),
        }
    }
    pub(crate) fn paint(&mut self, c: Control) -> IconFace {
        icon_face(&mut self.0, control_name(c))
    }
    pub(crate) fn scale(&mut self) -> f32 {
        self.0.scale_factor()
    }
    pub(crate) fn roles(&self) -> Vec<(String, String, bool)> {
        icon_roles(&self.0)
    }
    pub(crate) fn advance(&mut self, millis: u64) {
        self.0
            .advance_animation(std::time::Duration::from_millis(millis));
    }
}
impl Gallery {
    fn icon_content(&self, button: &str) -> Vec<&DesktopNode> {
        let nodes = visible(self.node("button-section-icon-only"));
        let parent = nodes
            .into_iter()
            .find(|n| {
                n.children()
                    .iter()
                    .any(|child| child.name() == Some(button))
            })
            .expect("Read icon face");
        visible(parent)
    }

    pub(crate) fn icon_buttons(&self) -> Vec<IconButton> {
        visible(self.node("button-section-icon-only"))
            .into_iter()
            .filter(|node| node.kind() == foundation_ui_wire::NodeKind::BUTTON)
            .map(|node| {
                let name = node.name().unwrap();
                let content = self.icon_content(name);
                let captions = content
                    .into_iter()
                    .filter(|n| {
                        n.name() != Some(name)
                            || !n
                                .classes()
                                .split_whitespace()
                                .any(|c| c == "button-with-content-trigger")
                    })
                    .filter_map(|n| n.text())
                    .filter(|text| !text.is_empty())
                    .map(str::to_owned)
                    .collect();
                IconButton {
                    label: node
                        .label()
                        .or_else(|| node.text())
                        .unwrap_or_default()
                        .to_owned(),
                    enabled: node.is_enabled(),
                    command: node.tap_action().is_some(),
                    captions,
                }
            })
            .collect()
    }
}

pub(crate) struct IconButton {
    pub(crate) label: String,
    pub(crate) enabled: bool,
    pub(crate) command: bool,
    pub(crate) captions: Vec<String>,
}

pub(crate) struct IconFace {
    pub clips: Vec<(f32, bool)>,
    pub area: f32,
    pub(crate) fills: Vec<[f32; 4]>,
    pub(crate) edges: Vec<([f32; 4], [f32; 4])>,
}

/// A transparent ghost can omit its background quad entirely.
pub(crate) fn icon_face(desktop: &mut HeadlessDesktop, name: &str) -> IconFace {
    let bounds = desktop
        .named_bounds(name)
        .expect("Measure icon button")
        .scale(desktop.scale_factor());
    let mut face = IconFace {
        clips: Vec::new(),
        area: bounds.size.width.0 * bounds.size.height.0,
        fills: Vec::new(),
        edges: Vec::new(),
    };

    let mut pieces = Vec::new();
    for quad in desktop
        .painted_quads()
        .into_iter()
        .filter(|q| q.bounds == bounds)
    {
        let fill = quad.background.as_solid().expect("Use a solid icon face");
        if fill.a > 0. {
            // The renderer splits a rounded face into separate clipping regions.
            let clip = bounds.intersect(&quad.content_mask.bounds);
            let overlaps = pieces.iter().any(|other| !clip.intersect(other).is_empty());
            face.clips
                .push((clip.size.width.0 * clip.size.height.0, overlaps));
            pieces.push(clip);
            let color = channels(fill.into());
            if !face.fills.contains(&color) {
                face.fills.push(color);
            }
        }
        let w = quad.border_widths;
        let edges = [w.left, w.right, w.top, w.bottom];
        if quad.border_color.a > 0. && edges.iter().any(|width| *width != gpui::ScaledPixels(0.)) {
            let edge = (channels(quad.border_color.into()), edges.map(|edge| edge.0));
            if !face.edges.contains(&edge) {
                face.edges.push(edge);
            }
        }
    }
    face
}

/// Read roles in tree order. The parent maps the visible symbol to its accessible button.
pub(crate) fn icon_roles(desktop: &HeadlessDesktop) -> Vec<(String, String, bool)> {
    use serde_json::Value;
    fn visit(tree: &Value, id: &str, items: &mut Vec<(String, String, bool)>) {
        let node = &tree["nodes"][id];
        let aria = &node["aria"];
        if let Some(label) = aria["label"].as_str() {
            items.push((
                label.to_owned(),
                aria["role"].as_str().unwrap_or_default().to_owned(),
                aria["disabled"].as_bool().unwrap_or(false),
            ));
        }
        if let Some(children) = node["children"].as_array() {
            for child in children {
                visit(tree, child.as_str().unwrap(), items);
            }
        }
    }
    let tree: Value = serde_json::from_str(
        &desktop
            .current_accessibility_tree()
            .expect("Read icon roles"),
    )
    .unwrap();
    let mut items = Vec::new();
    visit(&tree, tree["root"].as_str().unwrap(), &mut items);
    items
}

pub(crate) enum Content<'a> {
    Symbol(Artwork),
    Label(&'a str),
}
pub(crate) struct SectionCopy<'a> {
    pub headings: Vec<&'a str>,
    pub buttons: Vec<(&'a str, bool)>,
}
#[derive(Clone, Copy)]
pub(crate) enum Segment {
    Start([f32; 2]),
    Line([f32; 2]),
    Other,
}
pub(crate) struct DeliveredRing<'a> {
    pub cells: Vec<&'a str>,
    pub interactive: bool,
    pub paths: Vec<Vec<Segment>>,
}
pub(crate) struct TransportFace<'a> {
    pub position: Option<usize>,
    pub label: Option<&'a str>,
    pub enabled: bool,
    pub command: bool,
    pub content_trigger: bool,
    pub images: Vec<(bool, Artwork)>,
    pub captions: Vec<&'a str>,
}
fn has_class(node: &DesktopNode, class: &str) -> bool {
    node.classes().split_whitespace().any(|c| c == class)
}
impl Gallery {
    pub(crate) fn title(&self) -> Option<&str> {
        self.node("panel-title").text()
    }
    pub(crate) fn description(&self) -> Option<&str> {
        self.node("panel-description").text()
    }
    pub(crate) fn sections(&self) -> Vec<Section> {
        visible(self.node("button-demo-gallery"))
            .into_iter()
            .filter(|n| has_class(n, "button-demo-section"))
            .map(|n| Section::from_key(n.name().unwrap().strip_prefix("button-section-").unwrap()))
            .collect()
    }
    pub(crate) fn toolbar(&self) -> Vec<&str> {
        visible(self.node("button-demo-gallery"))
            .into_iter()
            .take_while(|n| !has_class(n, "button-demo-section"))
            .filter_map(DesktopNode::text)
            .filter(|s| !s.is_empty())
            .collect()
    }
    pub(crate) fn copy(&self, section: Section) -> SectionCopy<'_> {
        let items = visible(self.node(&format!("button-section-{}", section.key())));
        let headings = items
            .iter()
            .filter(|n| {
                has_class(n, "button-demo-heading") || has_class(n, "button-demo-description")
            })
            .map(|n| n.text().unwrap())
            .collect();
        let buttons = items
            .iter()
            .filter(|n| n.kind() == foundation_ui_wire::NodeKind::BUTTON)
            .map(|n| (n.text().unwrap(), n.tap_action().is_some()))
            .collect();
        SectionCopy { headings, buttons }
    }
    pub(crate) fn content(&self, section: Section) -> Vec<Content<'_>> {
        visible(self.node(&format!("button-section-{}", section.key())))
            .into_iter()
            .filter(|n| {
                !has_class(n, "button-demo-heading")
                    && !has_class(n, "button-demo-description")
                    && !has_class(n, "button-with-content-trigger")
            })
            .filter_map(|n| {
                if n.kind() == foundation_ui_wire::NodeKind::IMAGE {
                    Some(Content::Symbol(artwork(self.node(n.name().unwrap()))))
                } else {
                    n.text().filter(|s| !s.is_empty()).map(Content::Label)
                }
            })
            .collect()
    }
    pub(crate) fn ring_order(&self) -> Vec<&str> {
        visible(self.node("button-section-progress"))
            .into_iter()
            .filter_map(DesktopNode::name)
            .filter_map(|n| n.strip_prefix("progress-button-"))
            .filter(|n| !n.ends_with("-ring"))
            .collect()
    }
    pub(crate) fn ring(&self, index: &str) -> DeliveredRing<'_> {
        let nodes = visible(self.node(&format!("progress-button-{index}")));
        let cells = nodes
            .iter()
            .filter_map(|n| {
                if n.kind() == foundation_ui_wire::NodeKind::DRAWING_SURFACE {
                    Some("ring")
                } else {
                    n.text().filter(|s| !s.is_empty())
                }
            })
            .collect();
        DeliveredRing {
            cells,
            interactive: nodes.iter().any(|n| n.tap_action().is_some()),
            paths: self
                .drawing(&format!("progress-button-{index}-ring"))
                .marks
                .iter()
                .map(|mark| {
                    mark.commands
                        .iter()
                        .map(|cmd| {
                            use foundation_ui_wire::drawing::DrawingCommand;
                            match cmd {
                                DrawingCommand::Move(p) => Segment::Start(*p),
                                DrawingCommand::Line(p) => Segment::Line(*p),
                                _ => Segment::Other,
                            }
                        })
                        .collect()
                })
                .collect(),
        }
    }
    pub(crate) fn transport(&self, example: Example) -> TransportFace<'_> {
        let id = control_name(Control::Example(example));
        let node = self.node(id);
        let position = visible(self.node("button-section-icon-only"))
            .into_iter()
            .filter(|n| n.kind() == foundation_ui_wire::NodeKind::BUTTON)
            .position(|n| n.name() == Some(id));
        let content = self.icon_content(id);
        let glyph = format!("{id}-glyph");
        let images = content
            .iter()
            .filter(|n| n.kind() == foundation_ui_wire::NodeKind::IMAGE)
            .map(|n| (n.name() == Some(glyph.as_str()), artwork(n)))
            .collect();
        let captions = content
            .iter()
            .filter(|n| n.name() != Some(id))
            .filter_map(|n| n.text())
            .collect();
        TransportFace {
            position,
            label: node.text(),
            enabled: node.is_enabled(),
            command: node.tap_action().is_some(),
            content_trigger: has_class(node, "button-with-content-trigger"),
            images,
            captions,
        }
    }
}

mod icon_transport {
    use crate::button::variants::gallery::transport;
    use foundation_core::valtron::valtron_test;
    #[valtron_test]
    async fn icon_face_transport_local() {
        transport(&super::Gallery::read(false).await);
    }
    #[valtron_test]
    async fn icon_face_transport_server() {
        transport(&super::Gallery::read(true).await);
    }
}
fn channels(c: gpui::Rgba) -> [f32; 4] {
    [c.r, c.g, c.b, c.a]
}

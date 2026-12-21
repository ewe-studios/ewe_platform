//! Translate Button gallery controls and inputs for the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use crate::{
    button::variants::protocol::{
        ButtonSize, ButtonVariantsPanel, Control, Example, GalleryOption, GroupChoice, InputResult,
        Key, Progress, Text, Variant,
    },
    simulated_button::{click, open_gallery},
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

pub(crate) fn show_choices(desktop: &mut HeadlessDesktop, control: Control) {
    let menu = match control {
        Control::Option(_) => "button-options",
        Control::Size(_) => "story-size",
        _ => return,
    };
    if desktop.named_bounds(control_name(control)).is_none() {
        assert!(desktop.enter_named(menu), "Open {menu}");
        desktop.redraw();
    }
}

impl ButtonVariantsPanel for DesktopButtonVariants {
    fn focus(&mut self, control: Control) -> impl Future<Output = InputResult> {
        ready(self.0.focus_named(control_name(control)).into())
    }

    fn press(&mut self, key: Key) -> impl Future<Output = ()> {
        self.0.press_key(match key {
            Key::Enter => "enter",
            Key::Space => "space",
            Key::Tab => "tab",
            Key::ShiftTab => "shift-tab",
        });
        self.0.redraw();
        ready(())
    }

    fn enter(&mut self, control: Control) -> impl Future<Output = InputResult> {
        show_choices(&mut self.0, control);
        let accepted = self.0.enter_named(control_name(control));
        self.0.redraw();
        ready(accepted.into())
    }

    fn invoke(&mut self, control: Control) -> impl Future<Output = InputResult> {
        let invoked = self.0.invoke_named(control_name(control));
        self.0.redraw();
        ready(invoked.into())
    }

    fn reveal_final_example(&mut self) -> impl Future<Output = ()> {
        scroll_to_final_example(&mut self.0);
        ready(())
    }

    fn click_final_example(&mut self) -> impl Future<Output = ()> {
        click(
            &mut self.0,
            control_name(Control::Example(Example::CustomOutlineWithIcon)),
        );
        ready(())
    }

    fn is_focused(&mut self, control: Control) -> impl Future<Output = bool> {
        ready(self.0.focused_name().as_deref() == Some(control_name(control)))
    }

    fn selection(&mut self, control: Control) -> impl Future<Output = Option<bool>> {
        show_choices(&mut self.0, control);
        ready(self.0.selected_flag(control_name(control)))
    }

    fn text(&mut self, text: Text) -> impl Future<Output = Option<String>> {
        if let Text::Label(Control::Progress(value)) = text {
            return ready(Some(progress_percentage(&mut self.0, value)));
        }
        let name = match text {
            Text::Label(control) => control_name(control),
            Text::LastAction => "button-demo-last-action",
            Text::ExampleCount => "button-demo-activation-count",
        };
        ready(self.0.named_text(name))
    }
}

/// Read the percentage from the painted arc. The adjacent caption is always Installing...
pub(crate) fn progress_percentage(d: &mut HeadlessDesktop, value: Progress) -> String {
    let ring = format!("{}-ring", control_name(Control::Progress(value)));
    let target = d.named_bounds(&ring).unwrap();
    let viewport = d.named_bounds("panel-detail-scroll").unwrap();
    d.scroll_to_offset(
        "panel-detail-scroll",
        viewport.center().y - target.center().y,
    );
    let center = d.named_bounds(&ring).unwrap().center();
    assert!(viewport.contains(&center));
    let color = match (value, d.is_dark()) {
        (Progress::Percent25, true)
        | (Progress::Percent35 | Progress::Percent68 | Progress::Percent85, false) => 0x1717_17ff,
        (Progress::Percent25, false) => 0xfafa_faff,
        _ => 0xf5f5_f5ff,
    };
    assert_eq!(d.plot_mark_color(&ring, "fill"), Some(color));
    assert_eq!(
        d.plot_mark_color(&ring, "track"),
        Some((color & 0xffff_ff00) | 0x33)
    );
    let points = d.plot_mark_points(&ring, "fill").unwrap();
    let angles = points
        .iter()
        .map(|p| f32::from(p.x - center.x).atan2(f32::from(center.y - p.y)))
        .collect::<Vec<_>>();
    let sweep: f32 = angles
        .windows(2)
        .map(|w| (w[1] - w[0]).rem_euclid(std::f32::consts::TAU))
        .sum();
    format!("{:.0}%", 100. * sweep / std::f32::consts::TAU)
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
    pub(crate) view: DesktopView,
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

    pub(crate) fn node(&self, name: &str) -> &DesktopNode {
        find(self.view.root(), name)
    }

    pub(crate) fn drawing(&self, name: &str) -> &Drawing {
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
pub(crate) fn custom_pointer_fills(desktop: &mut HeadlessDesktop, name: &str) -> [gpui::Rgba; 5] {
    scroll_to_final_example(desktop);
    let viewport = desktop.named_bounds("panel-detail-scroll").unwrap();
    let bounds = desktop.named_bounds(name).unwrap();
    let inside = bounds.center();
    let outside = point(inside.x, bounds.top() - px(8.));
    assert!(viewport.contains(&inside) && viewport.contains(&outside));
    assert!(!bounds.contains(&outside));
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
    [idle, hover, held, released, exited]
}

/// Check the complete source of each symbol against the reference artwork.
pub(crate) fn verify_symbol(source: &str, asset: &str, path: &std::path::Path) {
    let served = if asset == "search" {
        "button-search"
    } else {
        asset
    };
    assert_eq!(source, format!("/explorer-media/{served}.svg"));
    let reference = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../.workbenches/foundation_ui_platforms/design/kit-icons")
        .join(format!("{asset}.svg"));
    assert_eq!(
        std::fs::read(path).unwrap(),
        std::fs::read(reference).unwrap(),
        "{asset} contours and stroke"
    );
}

pub(crate) fn verify_source(node: &DesktopNode, asset: &str) {
    let source = node.image_source().expect("Read icon source");
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("web")
        .join(source.trim_start_matches('/'));
    verify_symbol(source, asset, &path);
}

pub(crate) const GLYPHS: [&str; 6] = ["search", "info", "close", "search", "search", "arrow-left"];

pub(crate) struct IconArtwork {
    surface: String,
}

impl IconArtwork {
    pub(crate) fn new(button: &str, loading: bool) -> Self {
        let suffix = if loading { "busy" } else { "glyph" };
        Self {
            surface: format!("{button}-{suffix}"),
        }
    }

    pub(crate) fn is_visible(&self, d: &HeadlessDesktop) -> bool {
        d.named_bounds(&self.surface).is_some()
    }

    pub(crate) fn bounds(&self, d: &HeadlessDesktop) -> gpui::Bounds<gpui::Pixels> {
        d.named_bounds(&self.surface)
            .unwrap_or_else(|| panic!("Measure {}", self.surface))
    }

    pub(crate) fn sprite(&self, d: &mut HeadlessDesktop, asset: &str) -> gpui::MonochromeSprite {
        let path = d
            .resolved_image_path(&self.surface)
            .expect("Resolve painted image");
        verify_symbol(
            &d.image_source(&self.surface).unwrap(),
            asset,
            path.as_ref(),
        );
        let target = self.bounds(d).scale(d.scale_factor()).center();
        d.painted_monochrome_sprites()
            .into_iter()
            .find(|sprite| {
                let center = sprite.bounds.center();
                (center.x.0 - target.x.0).abs() <= 1.
                    && (center.y.0 - target.y.0).abs() <= 1.
                    && sprite.content_mask.bounds.contains(&center)
            })
            .unwrap_or_else(|| panic!("Paint {} at {target:?}", self.surface))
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
    pub(crate) fills: Vec<gpui::Rgba>,
    pub(crate) edges: Vec<(gpui::Rgba, [gpui::ScaledPixels; 4])>,
}

/// A transparent ghost can omit its background quad entirely.
pub(crate) fn icon_face(desktop: &mut HeadlessDesktop, name: &str) -> IconFace {
    let bounds = desktop
        .named_bounds(name)
        .expect("Measure icon button")
        .scale(desktop.scale_factor());
    let mut face = IconFace {
        fills: Vec::new(),
        edges: Vec::new(),
    };
    let mut clips = Vec::new();
    for quad in desktop
        .painted_quads()
        .into_iter()
        .filter(|q| q.bounds == bounds)
    {
        let fill = quad.background.as_solid().expect("Use a solid icon face");
        if fill.a > 0. {
            // The renderer splits a rounded face into separate clipping regions.
            let clip = bounds.intersect(&quad.content_mask.bounds);
            assert!(!clip.is_empty());
            for previous in &clips {
                assert!(clip.intersect(previous).is_empty());
            }
            clips.push(clip);
            let color = gpui::Rgba::from(fill);
            if !face.fills.contains(&color) {
                face.fills.push(color);
            }
        }
        let w = quad.border_widths;
        let edges = [w.left, w.right, w.top, w.bottom];
        if quad.border_color.a > 0. && edges.iter().any(|width| *width != gpui::ScaledPixels(0.)) {
            let edge = (quad.border_color.into(), edges);
            if !face.edges.contains(&edge) {
                face.edges.push(edge);
            }
        }
    }
    if !clips.is_empty() {
        let covered: f32 = clips.iter().map(|b| b.size.width.0 * b.size.height.0).sum();
        let area = bounds.size.width.0 * bounds.size.height.0;
        assert!(
            (area - covered).abs() <= area * f32::EPSILON,
            "{name} clipped"
        );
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
            if matches!(label, "Search" | "Info" | "Close" | "Back") {
                items.push((
                    label.to_owned(),
                    aria["role"].as_str().unwrap_or_default().to_owned(),
                    aria["disabled"].as_bool().unwrap_or(false),
                ));
            }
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
    // The Variants section also contains Info. Start with the first Search in the icon row.
    let start = items
        .iter()
        .position(|item| item.0 == "Search")
        .expect("Read Search");
    items.into_iter().skip(start).take(6).collect()
}

/// Internal diagnostics for the current native Button transport.
mod icon_transport {
    use super::*;
    use foundation_core::valtron::valtron_test;
    use foundation_ui_wire::NodeKind;

    #[valtron_test]
    async fn icon_face_transport_local() {
        check_faces(false).await;
    }

    #[valtron_test]
    async fn icon_face_transport_server() {
        check_faces(true).await;
    }

    async fn check_faces(server: bool) {
        use Example::*;
        let g = Gallery::read(server).await;
        for (slot, example) in [Search, Info, Close, SmallSearch, OutlineSearch, GhostBack]
            .into_iter()
            .enumerate()
        {
            check_transport(&g, slot, control_name(Control::Example(example)));
        }
    }

    fn check_transport(g: &Gallery, slot: usize, button_id: &str) {
        let section = visible(g.node("button-section-icon-only"));
        let buttons: Vec<_> = section
            .iter()
            .filter(|node| node.kind() == NodeKind::BUTTON)
            .collect();
        assert_eq!(buttons.len(), 6);
        let button = buttons[slot];
        assert_eq!(button.name(), Some(button_id));
        assert_eq!(
            button.text(),
            Some(["Search", "Info", "Close", "Search", "Search", "Back"][slot])
        );
        assert!(button.is_enabled(), "{button_id} must start enabled");
        assert!(
            button.tap_action().is_none(),
            "The Kit example binds no command"
        );
        let face = section
            .iter()
            .find(|node| {
                node.children()
                    .iter()
                    .any(|child| child.name() == Some(button_id))
            })
            .expect("Read the button face");
        assert!(button
            .classes()
            .split_whitespace()
            .any(|class| class == "button-with-content-trigger"));
        let content = visible(face);
        let images: Vec<_> = content
            .iter()
            .filter(|n| n.kind() == NodeKind::IMAGE)
            .map(|n| n.name().unwrap())
            .collect();
        assert_eq!(images, [format!("{button_id}-glyph")]);
        for child in content.into_iter().filter(|n| n.name() != Some(button_id)) {
            assert!(
                child.text().unwrap_or_default().is_empty(),
                "Unexpected caption on {button_id}"
            );
        }
        verify_source(g.node(images[0]), GLYPHS[slot]);
    }
}

use std::future::{ready, Future};

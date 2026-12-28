//! Open and operate Button on the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

pub(crate) async fn open(server: bool, width: f32) -> HeadlessDesktop {
    let mut desktop = open_gallery(server).await;
    desktop.resize(size(px(width), px(760.)));
    desktop
}

pub(crate) async fn open_gallery(server: bool) -> HeadlessDesktop {
    mount_gallery(server, TextMetrics::Simulated).await
}

enum TextMetrics {
    Simulated,
    Platform,
}

async fn mount_gallery(server: bool, metrics: TextMetrics) -> HeadlessDesktop {
    let mut catalog = crate::simulated_owned_outcomes::FrameCatalog::setup(server).await;
    catalog.tap("gallery-category").await;
    catalog.tap("category-actions").await;
    let (view, core) = catalog.into_view();
    let mount = match metrics {
        TextMetrics::Simulated => HeadlessDesktop::open_with_launch,
        TextMetrics::Platform => HeadlessDesktop::open_with_launch_and_platform_text,
    };
    let mut desktop = mount(
        view,
        Some(core),
        size(px(1320.), px(900.)),
        crate::native_theme().unwrap(),
        &crate::launch_assets(),
        !server,
    );
    desktop.redraw();
    let viewport = desktop
        .named_bounds("component-results-scroll")
        .expect("Measure the component list");
    let card = desktop
        .named_bounds("Button")
        .expect("Measure the Button card");
    if !viewport.contains(&card.center()) {
        desktop.scroll_to_offset(
            "component-results-scroll",
            viewport.center().y - card.center().y,
        );
        desktop.redraw();
    }
    click(&mut desktop, "Button");
    desktop
}

pub(crate) fn click(desktop: &mut HeadlessDesktop, control: &str) {
    let point = desktop
        .named_bounds(control)
        .unwrap_or_else(|| panic!("Measure {control}"))
        .center();
    desktop.pointer_press(point);
    desktop.pointer_release(point);
    desktop.redraw();
}

use crate::button::variants::protocol::{Control, Example, Variant};
use crate::simulated_button_variants::control_name;

use crate::button::variants::protocol::Progress;
use crate::simulated_button_variants::{scroll_to_final_example, show_choices, REVIEW_WIDTHS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Section {
    Pressed,
    Variants,
    Icons,
    Progress,
    Outline,
    Dropdown,
    Horizontal,
    Vertical,
    Selection,
    IconOnly,
    CustomSize,
    CustomColor,
}
impl Section {
    pub(crate) fn from_key(key: &str) -> Self {
        match key {
            "pressed" => Self::Pressed,
            "variants" => Self::Variants,
            "icons" => Self::Icons,
            "progress" => Self::Progress,
            "outline" => Self::Outline,
            "dropdown" => Self::Dropdown,
            "horizontal" => Self::Horizontal,
            "vertical" => Self::Vertical,
            "selection" => Self::Selection,
            "icon-only" => Self::IconOnly,
            "custom-size" => Self::CustomSize,
            "custom-color" => Self::CustomColor,
            other => panic!("Unknown Button section {other}"),
        }
    }
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Pressed => "pressed",
            Self::Variants => "variants",
            Self::Icons => "icons",
            Self::Progress => "progress",
            Self::Outline => "outline",
            Self::Dropdown => "dropdown",
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
            Self::Selection => "selection",
            Self::IconOnly => "icon-only",
            Self::CustomSize => "custom-size",
            Self::CustomColor => "custom-color",
        }
    }
}
#[derive(Clone, Copy)]
pub(crate) enum ReviewWindow {
    Reference,
    Wide,
    Narrow,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
impl Rect {
    pub fn center(self) -> [f32; 2] {
        [self.x + self.width / 2., self.y + self.height / 2.]
    }
    pub fn right(self) -> f32 {
        self.x + self.width
    }
    pub fn bottom(self) -> f32 {
        self.y + self.height
    }
    pub fn contains(self, [x, y]: [f32; 2]) -> bool {
        (self.x..self.right()).contains(&x) && (self.y..self.bottom()).contains(&y)
    }
}
pub(crate) struct ReferenceGallery(HeadlessDesktop);
impl ReferenceGallery {
    pub(crate) async fn open(server: bool) -> Self {
        Self(mount_gallery(server, TextMetrics::Platform).await)
    }
    pub(crate) async fn standard(server: bool) -> Self {
        Self(open_gallery(server).await)
    }
    pub(crate) fn resize(&mut self, window: ReviewWindow) {
        let (width, height) = match window {
            ReviewWindow::Reference => (1141., 1399.),
            ReviewWindow::Wide => (REVIEW_WIDTHS[0], 760.),
            ReviewWindow::Narrow => (REVIEW_WIDTHS[1], 760.),
        };
        self.0.resize(size(px(width), px(height)));
    }
    pub(crate) fn error(&self) -> Option<String> {
        self.0.surface_error()
    }
    pub(crate) fn title(&mut self) -> Option<String> {
        self.0.named_text("panel-title")
    }
    fn measure(&self, name: &str) -> Rect {
        let b = self
            .0
            .named_bounds(name)
            .unwrap_or_else(|| panic!("Measure {name}"));
        Rect {
            x: b.left().into(),
            y: b.top().into(),
            width: b.size.width.into(),
            height: b.size.height.into(),
        }
    }
    pub(crate) fn panel(&self) -> Rect {
        self.measure("panel-content")
    }
    pub(crate) fn frame(&self, section: Section) -> Rect {
        self.measure(&format!("button-section-{}-frame", section.key()))
    }
    pub(crate) fn section(&self, section: Section) -> Rect {
        self.measure(&format!("button-section-{}", section.key()))
    }
    pub(crate) fn example(&self, example: Example) -> Rect {
        self.measure(control_name(Control::Example(example)))
    }
    pub(crate) fn variant(&self, variant: Variant) -> Rect {
        self.measure(control_name(Control::Variant(variant)))
    }
    pub(crate) fn has_ring(&self, progress: Progress) -> bool {
        self.0
            .named_bounds(&format!(
                "{}-ring",
                control_name(Control::Progress(progress))
            ))
            .is_some()
    }
    pub(crate) fn busy(&self, c: Control) -> bool {
        self.0
            .named_bounds(&format!("{}-busy", control_name(c)))
            .is_some()
    }
    pub(crate) fn glyph(&self, c: Control) -> bool {
        self.0
            .named_bounds(&format!("{}-glyph", control_name(c)))
            .is_some()
    }
    pub(crate) fn activate(&mut self, c: Control) -> bool {
        if !show_choices(&mut self.0, c) {
            return false;
        }
        let accepted = self.0.enter_named(control_name(c));
        self.0.redraw();
        accepted
    }
    pub(crate) fn invoke(&mut self, e: Example) -> bool {
        let accepted = self.0.invoke_named(control_name(Control::Example(e)));
        self.0.redraw();
        accepted
    }
    pub(crate) fn viewport(&self) -> Rect {
        self.measure("panel-detail-scroll")
    }
    pub(crate) fn reveal_last(&mut self) {
        scroll_to_final_example(&mut self.0);
    }
}

impl From<gpui::Bounds<gpui::Pixels>> for Rect {
    fn from(b: gpui::Bounds<gpui::Pixels>) -> Self {
        Self {
            x: b.left().into(),
            y: b.top().into(),
            width: b.size.width.into(),
            height: b.size.height.into(),
        }
    }
}
impl Rect {
    pub(crate) fn dimensions(self) -> (f32, f32) {
        (self.width, self.height)
    }
}

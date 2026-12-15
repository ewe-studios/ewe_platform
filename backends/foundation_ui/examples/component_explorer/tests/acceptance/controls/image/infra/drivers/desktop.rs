use super::super::super::protocol::{Chart, Control, Gallery, ImagePanel, Vector, Viewport};
use crate::simulated_image::{click, open_gallery};
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

pub(crate) struct SimulatedImage<const SERVER: bool>(DesktopImage);

pub(crate) struct DesktopImage(HeadlessDesktop);

impl<const SERVER: bool> SimulatedImage<SERVER> {
    pub(crate) async fn setup() -> Self {
        Self(DesktopImage(open_gallery(SERVER).await))
    }

    pub(crate) fn driver(&mut self) -> &mut DesktopImage {
        &mut self.0
    }
}

fn control_name(control: Control) -> &'static str {
    match control {
        Control::Open => "Image",
        Control::Previous => "image-previous",
        Control::Next => "image-next",
        Control::Fail => "image-fail",
        Control::Retry => "image-retry",
        Control::Reset => "image-reset",
        Control::Back => "panel-back",
        Control::FailPreview => "gallery-image-fail",
    }
}

impl ImagePanel for DesktopImage {
    async fn filter_for_image(&mut self) -> bool {
        if !self.0.focus_named("component-search") {
            return false;
        }
        for key in ["i", "m", "a", "g", "e", "enter"] {
            self.0.press_key(key);
        }
        self.0.redraw();
        true
    }

    async fn press(&mut self, control: Control) -> bool {
        let accepted = self.0.enter_named(control_name(control));
        self.0.redraw();
        accepted
    }

    async fn click(&mut self, control: Control) {
        let name = control_name(control);
        if matches!(control, Control::Open) {
            let point = self
                .0
                .named_bounds(name)
                .expect("Draw the Image chevron")
                .center();
            self.0.pointer_press(point);
            self.0.pointer_release(point);
            self.0.redraw();
        } else {
            click(&mut self.0, name);
        }
    }

    async fn resize(&mut self, viewport: Viewport) {
        let (width, height) = match viewport {
            Viewport::Wide => (1320., 1000.),
            Viewport::Narrow => (640., 760.),
        };
        self.0.resize(size(px(width), px(height)));
    }

    async fn chart(&mut self) -> Chart {
        Chart {
            position: self.0.named_text("image-position"),
            description: self.0.named_text("image-description"),
        }
    }

    async fn vector(&mut self) -> Vector {
        Vector {
            title: self.0.named_text("image-svg-title"),
            help: self.0.named_text("image-svg-help"),
        }
    }

    async fn gallery(&mut self) -> Gallery {
        Gallery {
            button_visible: self.0.named_bounds("gallery-card-Button").is_some(),
            image_visible: self.0.named_bounds("gallery-card-Image").is_some(),
            focus: self.0.focused_name(),
            filter: self.0.named_value("component-search"),
            description: self.0.named_text("gallery-image-description"),
        }
    }
}

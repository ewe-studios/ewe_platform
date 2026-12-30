use gpui::{
    div, px, Div, ElementId, InteractiveElement, ParentElement, Role, Stateful,
    StatefulInteractiveElement, Styled, Toggled,
};

use crate::shared::ui_base::SwitchState;

/// The desktop presentation of a switch.
/// The host assigns its identity and connects its named action.
#[derive(Debug)]
pub struct SwitchView<'a> {
    /// The identity used to retain focus across view updates.
    pub identity: ElementId,
    /// The name exposed for accessibility queries.
    pub name: Option<&'a str>,
    /// The label announced by assistive technology.
    pub accessibility_label: &'a str,
    /// The visible title.
    pub title: &'a str,
    /// The committed value and its availability.
    pub state: SwitchState,
    /// Whether the host uses its dark appearance.
    pub dark: bool,
}

impl SwitchView<'_> {
    /// Draw the switch and expose its focus and checked state.
    #[must_use]
    pub fn render(self) -> Stateful<Div> {
        self.render_with_classes("")
    }

    /// Apply the public switch options. An unstyled switch retains its original dimensions.
    #[must_use]
    pub fn render_with_classes(self, classes: &str) -> Stateful<Div> {
        let has = |name| classes.split_ascii_whitespace().any(|class| class == name);
        let (width, height) = if has("switch-xsmall") || has("switch-small") {
            (28., 16.)
        } else if has("switch-medium") {
            (36., 20.)
        } else if has("switch-large") {
            (44., 24.)
        } else {
            (40., 24.)
        };
        let mut view = div().id(self.identity);
        if let Some(name) = self.name {
            view = view.accessibility_id(name.to_owned());
        }
        let neutral = has("switch-neutral");
        let track_color = match (self.state.checked, self.dark) {
            (true, dark) if has("switch-success") => {
                if dark {
                    0x0031_BA79
                } else {
                    0x0015_804C
                }
            }
            (true, dark) if has("switch-destructive") => {
                if dark {
                    0x00F3_5F63
                } else {
                    0x00C3_283D
                }
            }
            (true, true) if neutral => 0x00FA_FAFA,
            (true, false) if neutral => 0x0018_181B,
            (false, true) if neutral => 0x0027_272A,
            (false, false) if neutral => 0x00E4_E4E7,
            (true, _) => 0x0024_5CCC,
            (false, true) => 0x0026_2626,
            (false, false) => 0x00E5_E5E5,
        };
        let thumb_color = match (self.state.checked, self.dark) {
            (true, true) if neutral => gpui::rgb(0x0018_181B).into(),
            (false, true) if neutral => gpui::rgb(0x0009_090B).into(),
            _ => gpui::white(),
        };
        let mut track = div()
            .flex()
            .items_center()
            .flex_none()
            .w(px(width))
            .h(px(height))
            .p(px(2.0))
            .rounded_full()
            .bg(gpui::rgb(track_color));
        if self.state.checked {
            track = track.justify_end();
        }
        let track = track.child(div().size(px(height - 4.)).rounded_full().bg(thumb_color));
        let control = view
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .py_1()
            .rounded_md()
            .border_2()
            .border_color(gpui::transparent_black())
            .role(Role::Switch)
            .aria_label(self.accessibility_label.to_owned())
            .aria_toggled(if self.state.checked {
                Toggled::True
            } else {
                Toggled::False
            })
            .aria_disabled(!self.state.enabled);
        let control = if has("switch-bare") {
            control
        } else if classes
            .split_ascii_whitespace()
            .any(|name| name.starts_with("switch-"))
        {
            control
                .w_full()
                .min_w_0()
                .child(div().flex_1().min_w_0().child(self.title.to_owned()))
        } else {
            control.child(self.title.to_owned())
        };
        let control = control.child(track);
        if self.state.enabled {
            control
                .focusable()
                .tab_stop(true)
                .focus_visible(|style| style.border_color(gpui::rgb(0x0041_69E1)))
        } else {
            control.opacity(0.6)
        }
    }
}

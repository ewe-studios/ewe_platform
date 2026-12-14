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
        let mut view = div().id(self.identity);
        if let Some(name) = self.name {
            view = view.accessibility_id(name.to_owned());
        }
        let track_color = match (self.state.checked, self.dark) {
            (true, _) => 0x0024_5CCC,
            (false, true) => 0x0059_5D67,
            (false, false) => 0x0062_6570,
        };
        let mut track = div()
            .flex()
            .items_center()
            .w(px(40.0))
            .h(px(24.0))
            .p(px(2.0))
            .rounded_full()
            .bg(gpui::rgb(track_color));
        if self.state.checked {
            track = track.justify_end();
        }
        let track = track.child(div().size(px(20.0)).rounded_full().bg(gpui::white()));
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
            .aria_disabled(!self.state.enabled)
            .child(self.title.to_owned())
            .child(track);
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

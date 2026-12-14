use gpui::{Div, Stateful, StatefulInteractiveElement, Styled, Toggled};

/// Show the selected state of a tab choice in its native button.
#[must_use]
pub fn tab_button(button: Stateful<Div>, selected: bool) -> Stateful<Div> {
    if selected {
        button
            .bg(gpui::rgb(0x0024_5CCC))
            .text_color(gpui::white())
            .aria_toggled(Toggled::True)
    } else {
        button.aria_toggled(Toggled::False)
    }
}

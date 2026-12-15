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

impl crate::shared::tabs::TabStyle {
    /// Apply the requested style without changing the host focus or action handlers.
    #[must_use]
    pub fn apply(
        self,
        button: Stateful<Div>,
        classes: &str,
        selected: bool,
        dark: bool,
    ) -> Stateful<Div> {
        use gpui::{px, rgb};
        let has = |class| classes.split_ascii_whitespace().any(|item| item == class);
        let height = if has("tab-xsmall") {
            22.
        } else if has("tab-small") {
            26.
        } else if has("tab-large") {
            40.
        } else {
            32.
        };
        let (paper, surface, ink, edge) = if dark {
            (
                rgb(0x0038_3a41),
                rgb(0x0025_262c),
                rgb(0x00f1_f3f6),
                rgb(0x005d_606a),
            )
        } else {
            (
                rgb(0x00ff_ffff),
                rgb(0x00f5_f5f5),
                rgb(0x0017_1717),
                rgb(0x00dd_dddd),
            )
        };
        let mut button = button
            .flex()
            .items_center()
            .justify_center()
            .min_h(px(height))
            .h(px(height))
            .px(px(8.))
            .py(px(0.))
            .text_color(ink)
            .bg(if selected { paper } else { surface })
            .border_color(gpui::rgba(0))
            .rounded(px(0.));
        if has("tab-fill") {
            button = button.flex_1().min_w_0();
        } else {
            button = button.flex_shrink_0();
        }
        if let Some(limit) = classes
            .split_ascii_whitespace()
            .find_map(|token| token.strip_prefix("tab-limit-")?.parse::<u16>().ok())
        {
            button = button
                .max_w(px(f32::from(limit)))
                .overflow_hidden()
                .text_ellipsis();
        }
        match self {
            Self::Standard => button.border_color(if selected { edge } else { surface }),
            Self::Underline => button
                .bg(gpui::rgba(0))
                .border(px(0.))
                .border_b(px(if selected { 2. } else { 1. }))
                .border_color(if selected { ink } else { edge }),
            Self::Pill => button
                .rounded_full()
                .bg(if selected { ink } else { gpui::rgba(0) })
                .text_color(if selected { paper } else { ink }),
            Self::Outline => button
                .rounded_full()
                .bg(gpui::rgba(0))
                .border_color(if selected { ink } else { edge }),
            Self::Segmented => button.rounded_md(),
            Self::Folder => button.rounded_t(px(7.)),
        }
    }
}

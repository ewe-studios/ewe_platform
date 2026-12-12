//! Share the greeting form colors, type, and spacing across the host renderers.

use foundation_theme::{GeneratedTheme, Theme};

pub(crate) fn greeting_theme() -> GeneratedTheme {
    Theme::new()
        .color("greeting-surface", "#faf6f9", Some("#faf6f9"))
        .color("greeting-shape", "#e8dcfb", Some("#e8dcfb"))
        .color("greeting-ink", "#352347", Some("#352347"))
        .color("greeting-accent", "#5c4179", Some("#5c4179"))
        .color("greeting-neutral", "#776985", Some("#776985"))
        .color("greeting-error", "#ba1a1a", Some("#ba1a1a"))
        .spacing("greeting-gutter", "20px")
        .spacing("greeting-gap", "12px")
        .radius("greeting-card", "20px")
        .radius("greeting-field", "8px")
        .token("font-size", "greeting-label", "14px", None)
        .token("font-size", "greeting-body", "19px", None)
        .token("line-height", "greeting-body", "26px", None)
        .build()
}

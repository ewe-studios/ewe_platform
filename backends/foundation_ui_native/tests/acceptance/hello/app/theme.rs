//! Share the Hello colors, type, and spacing across the host renderers.

use foundation_theme::{GeneratedTheme, Theme};

pub(crate) fn hello_theme() -> GeneratedTheme {
    Theme::new()
        .color("hello-surface", "#faf6f9", Some("#faf6f9"))
        .color("hello-shape", "#e8dcfb", Some("#e8dcfb"))
        .color("hello-ink", "#352347", Some("#352347"))
        .spacing("hello-gutter", "20px")
        .radius("hello-shape", "48px")
        .token("font-size", "hello-display", "45px", None)
        .token("line-height", "hello-display", "52px", None)
        .build()
}

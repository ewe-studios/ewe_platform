//! Unicode emoji presentation detection, italic run splitting, and trailing-space measurement.
//!
//! Keeps color emoji upright inside italic text so all platforms match `WebKit` and `CoreText`
//! instead of slanting bitmap/color emoji glyphs.

use alloc::string::String;
use alloc::vec::Vec;
use unicode_properties::{EmojiStatus, UnicodeEmoji};
use unicode_segmentation::UnicodeSegmentation;

/// One contiguous text run with a resolved italic flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StyledTextRun<'a> {
    /// Slice of the input text belonging to this run.
    pub text: &'a str,
    /// Whether this run renders in italic style.
    pub italic: bool,
}

/// Return `true` when grapheme `cluster` renders as a color emoji.
///
/// Variation Selector-15 (`U+FE0E`) forces text presentation (`false`).
/// Variation Selector-16 (`U+FE0F`) or any code point with default emoji presentation
/// (including skin-tone modifiers, Zero Width Joiner (ZWJ) sequences, regional indicator flags,
/// and keycap sequences) returns `true`.
#[must_use]
pub fn is_emoji_presentation(cluster: &str) -> bool {
    if cluster.is_ascii() || cluster.contains('\u{FE0E}') {
        return false;
    }
    cluster.chars().any(|ch| {
        ch == '\u{FE0F}'
            || matches!(
                ch.emoji_status(),
                EmojiStatus::EmojiPresentation
                    | EmojiStatus::EmojiPresentationAndModifierBase
                    | EmojiStatus::EmojiPresentationAndEmojiComponent
                    | EmojiStatus::EmojiPresentationAndModifierAndEmojiComponent
            )
    })
}

/// Visit contiguous runs of `text` with color emoji clusters split out as upright (`italic = false`).
///
/// Adjacent clusters that share the same italic flag are merged into one slice without allocation.
pub fn for_each_italic_run<'a>(text: &'a str, italic: bool, mut visit: impl FnMut(StyledTextRun<'a>)) {
    if text.is_empty() {
        return;
    }
    if !italic || text.is_ascii() {
        visit(StyledTextRun { text, italic });
        return;
    }

    let mut run_start = 0usize;
    let mut run_italic: Option<bool> = None;

    for (byte_offset, cluster) in text.grapheme_indices(true) {
        let cluster_italic = !is_emoji_presentation(cluster);
        match run_italic {
            Some(current) if current == cluster_italic => {}
            Some(current) => {
                visit(StyledTextRun {
                    text: &text[run_start..byte_offset],
                    italic: current,
                });
                run_start = byte_offset;
                run_italic = Some(cluster_italic);
            }
            None => {
                run_start = byte_offset;
                run_italic = Some(cluster_italic);
            }
        }
    }

    if let Some(current) = run_italic {
        if run_start < text.len() {
            visit(StyledTextRun {
                text: &text[run_start..],
                italic: current,
            });
        }
    }
}

/// Collect [`for_each_italic_run`] into a `Vec`.
#[must_use]
pub fn split_italic_runs(text: &str, italic: bool) -> Vec<StyledTextRun<'_>> {
    let mut runs = Vec::new();
    for_each_italic_run(text, italic, |run| runs.push(run));
    runs
}

/// Measure `text` while preserving trailing whitespace advance.
///
/// Layout engines trim hanging trailing whitespace at line ends. When `text` ends with
/// whitespace, this helper appends a sentinel `"x"` and subtracts the width of `"x"`.
#[must_use]
pub fn measure_with_trailing_whitespace(text: &str, mut measure: impl FnMut(&str) -> f32) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let has_trailing_whitespace = text.chars().next_back().is_some_and(char::is_whitespace);
    if !has_trailing_whitespace {
        return measure(text);
    }
    let mut marked = String::with_capacity(text.len() + 1);
    marked.push_str(text);
    marked.push('x');
    (measure(&marked) - measure("x")).max(0.0)
}

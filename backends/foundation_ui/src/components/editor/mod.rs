//! Source styling and fold ranges for a named code editor.

use alloc::vec::Vec;
use core::ops::Range;

/// Render a Rust buffer through the code editor surface.
pub const CODE_EDITOR_CLASS: &str = "editor-code-view";

/// Render a document with explicit text and line annotations.
pub const DECORATED_EDITOR_CLASS: &str = "editor-decorated-view";

/// Track a byte range across one text replacement. Leave insertions at either edge outside.
/// A replacement inside the range inherits its style. A deletion can collapse the range.
#[must_use]
pub fn track_range(before: &str, after: &str, range: Range<usize>) -> Range<usize> {
    let prefix = before
        .chars()
        .zip(after.chars())
        .take_while(|(a, b)| a == b)
        .map(|(ch, _)| ch.len_utf8())
        .sum::<usize>();
    let suffix = before[prefix..]
        .chars()
        .rev()
        .zip(after[prefix..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(ch, _)| ch.len_utf8())
        .sum::<usize>();
    let old_end = before.len() - suffix;
    let new_end = after.len() - suffix;
    if range.end <= prefix {
        return range;
    }
    if range.start >= old_end {
        return (range.start - old_end + new_end)..(range.end - old_end + new_end);
    }
    // A replacement that spans several marks must not give each mark the same text.
    if prefix < range.start {
        return new_end..new_end + range.end.saturating_sub(old_end);
    }
    if old_end > range.end {
        return range.start..prefix;
    }
    range.start..new_end + (range.end - old_end)
}

/// Apply Rust syntax colors to a single read-only line.
pub const CODE_LINE_CLASS: &str = "editor-diff-code";

/// The class prefix for a folded source line. The suffix is its zero-based index.
pub const FOLDED_LINE_CLASS_PREFIX: &str = "editor-folded-line-";

/// A source token with a distinct visual role.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Syntax {
    Keyword,
    Type,
    Function,
    String,
    Number,
    Comment,
}

/// Read Rust token ranges in source order. Keep ranges at character boundaries.
#[must_use]
pub fn rust_syntax(source: &str) -> Vec<(Range<usize>, Syntax)> {
    let mut spans = Vec::new();
    let mut start = 0;
    while let Some(first) = source[start..].chars().next() {
        let rest = &source[start..];
        let (length, kind) = if rest.starts_with("//") {
            (rest.find('\n').unwrap_or(rest.len()), Some(Syntax::Comment))
        } else if rest.starts_with("/*") {
            (block_comment_end(rest), Some(Syntax::Comment))
        } else if first == '"' {
            (quoted_end(rest), Some(Syntax::String))
        } else if first.is_ascii_digit() {
            let length = token_length(rest, |value| {
                value.is_ascii_alphanumeric() || matches!(value, '.' | '_')
            });
            (length, Some(Syntax::Number))
        } else if first.is_alphabetic() || first == '_' {
            let length = token_length(rest, |value| value.is_alphanumeric() || value == '_');
            let word = &rest[..length];
            let tail = rest[length..].trim_start();
            let kind = if is_keyword(word) {
                Some(Syntax::Keyword)
            } else if first.is_uppercase() {
                Some(Syntax::Type)
            } else if tail.starts_with('(') {
                Some(Syntax::Function)
            } else {
                None
            };
            (length, kind)
        } else {
            (first.len_utf8(), None)
        };
        let end = start + length;
        if let Some(kind) = kind {
            spans.push((start..end, kind));
        }
        start = end;
    }
    spans
}

fn token_length(text: &str, accepts: impl Fn(char) -> bool) -> usize {
    text.char_indices()
        .find(|(_, value)| !accepts(*value))
        .map_or(text.len(), |(index, _)| index)
}

fn quoted_end(text: &str) -> usize {
    let mut escape = false;
    for (index, value) in text.char_indices().skip(1) {
        if escape {
            escape = false;
        } else if value == '\\' {
            escape = true;
        } else if value == '"' {
            return index + 1;
        }
    }
    text.len()
}

fn block_comment_end(text: &str) -> usize {
    let mut depth = 1;
    let mut end = 2;
    for pair in text.as_bytes()[2..].windows(2) {
        if pair == b"/*" {
            depth += 1;
        } else if pair == b"*/" {
            depth -= 1;
            if depth == 0 {
                return end + 2;
            }
        }
        end += 1;
    }
    text.len()
}

fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "as" | "async"
            | "await"
            | "break"
            | "const"
            | "continue"
            | "crate"
            | "dyn"
            | "else"
            | "enum"
            | "extern"
            | "false"
            | "fn"
            | "for"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "pub"
            | "ref"
            | "return"
            | "self"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "type"
            | "unsafe"
            | "use"
            | "where"
            | "while"
            | "bool"
            | "str"
            | "char"
            | "f32"
            | "f64"
            | "usize"
            | "isize"
    )
}

/// One multi-line block that a user can collapse without changing its source.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fold {
    pub first_line: usize,
    pub last_line: usize,
}

/// Find brace-delimited blocks, excluding braces in comments and strings.
#[must_use]
pub fn rust_folds(source: &str) -> Vec<Fold> {
    let mut excluded = rust_syntax(source)
        .into_iter()
        .filter(|(_, kind)| matches!(kind, Syntax::String | Syntax::Comment))
        .peekable();
    let mut opening = Vec::new();
    let mut folds = Vec::new();
    let mut line = 0;
    for (offset, value) in source.char_indices() {
        if value == '\n' {
            line += 1;
        }
        while excluded
            .peek()
            .is_some_and(|(range, _)| range.end <= offset)
        {
            excluded.next();
        }
        if excluded
            .peek()
            .is_some_and(|(range, _)| range.contains(&offset))
        {
            continue;
        }
        match value {
            '{' => opening.push(line),
            '}' => {
                if let Some(first_line) = opening.pop().filter(|first| *first < line) {
                    folds.push(Fold {
                        first_line,
                        last_line: line,
                    });
                }
            }
            _ => {}
        }
    }
    folds.sort_unstable_by_key(|fold| fold.first_line);
    folds.dedup_by_key(|fold| fold.first_line);
    folds
}

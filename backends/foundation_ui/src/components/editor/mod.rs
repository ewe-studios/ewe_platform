//! Source styling, fold ranges, and completion helpers for a named code editor.

use alloc::{format, string::String, vec::Vec};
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

/// Build the utility class for a folded zero-based line index.
#[must_use]
pub fn folded_line_class(line: usize) -> String {
    format!("{FOLDED_LINE_CLASS_PREFIX}{line}")
}

/// Build the utility class for a non-empty decoration mark range.
#[must_use]
pub fn decoration_mark_class(name: &str, range: &Range<usize>) -> Option<String> {
    (!range.is_empty()).then(|| format!("editor-mark-{name}-{}-{}", range.start, range.end))
}

/// Strategy used to match completion candidates against the active query.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CompletionMatchMode {
    /// Match candidates that start with the query.
    #[default]
    Prefix,
    /// Match candidates that contain the query anywhere.
    Contains,
    /// Match candidates that contain all query bytes in order.
    Characters,
}

impl CompletionMatchMode {
    /// All completion matching strategies in display order.
    pub const ALL: [Self; 3] = [Self::Prefix, Self::Contains, Self::Characters];

    /// Return byte ranges in `word` that match `query`, or `None` when it does not match.
    #[must_use]
    pub fn match_ranges(self, word: &str, query: &str) -> Option<Vec<Range<usize>>> {
        if !query.is_ascii() {
            return None;
        }
        let query = query.to_ascii_lowercase();
        let candidate = word.to_ascii_lowercase();
        match self {
            Self::Prefix => candidate
                .starts_with(&query)
                .then(|| single_range(0..query.len())),
            Self::Contains => candidate
                .find(&query)
                .map(|start| single_range(start..start + query.len())),
            Self::Characters => {
                let mut search = candidate.bytes().enumerate();
                query
                    .bytes()
                    .map(|byte| {
                        search
                            .find(|(_, value)| *value == byte)
                            .map(|(index, _)| index..index + 1)
                    })
                    .collect()
            }
        }
    }
}

fn single_range(range: Range<usize>) -> Vec<Range<usize>> {
    core::iter::once(range).collect()
}

/// One matching completion word and its matched byte ranges.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompletionSuggestion<'a> {
    /// Candidate completion word.
    pub word: &'a str,
    /// Matched byte ranges inside `word`.
    pub ranges: Vec<Range<usize>>,
}

impl CompletionSuggestion<'_> {
    /// Format the matched byte ranges as editor highlight classes.
    #[must_use]
    pub fn match_classes(&self) -> String {
        completion_match_classes(&self.ranges)
    }
}

/// Extract the trailing identifier token at the end of `content`.
#[must_use]
pub fn completion_query(content: &str) -> &str {
    let start = content
        .char_indices()
        .rev()
        .find(|(_, ch)| !(ch.is_alphanumeric() || *ch == '_'))
        .map_or(0, |(index, ch)| index + ch.len_utf8());
    &content[start..]
}

/// Filter `candidates` against `query` using the requested matching strategy.
#[must_use]
pub fn filter_completions<'a>(
    candidates: &[&'a str],
    query: &str,
    mode: CompletionMatchMode,
) -> Vec<CompletionSuggestion<'a>> {
    if query.is_empty() {
        return Vec::new();
    }
    candidates
        .iter()
        .filter_map(|&word| {
            mode.match_ranges(word, query)
                .map(|ranges| CompletionSuggestion { word, ranges })
        })
        .collect()
}

/// Format matched byte ranges into space-separated `editor-match-{start}-{end}` classes.
#[must_use]
pub fn completion_match_classes(ranges: &[Range<usize>]) -> String {
    ranges
        .iter()
        .map(|range| format!("editor-match-{}-{}", range.start, range.end))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Format the desktop keyboard navigation, accept, and dismiss action classes.
#[must_use]
pub fn completion_binding_classes(
    up_action: &str,
    down_action: &str,
    accept_action: &str,
    dismiss_action: &str,
) -> String {
    format!(
        "input-up-{up_action} input-down-{down_action} editor-accept-{accept_action} editor-dismiss-{dismiss_action}"
    )
}

/// Controlled state for editor completion filtering and keyboard selection.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CompletionState {
    mode: CompletionMatchMode,
    highlighted: usize,
    dismissed: bool,
}

impl CompletionState {
    /// Create a default completion state using prefix matching.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            mode: CompletionMatchMode::Prefix,
            highlighted: 0,
            dismissed: false,
        }
    }

    /// Return the active completion matching strategy.
    #[must_use]
    pub const fn mode(self) -> CompletionMatchMode {
        self.mode
    }

    /// Switch the matching strategy and reset the highlighted row to zero.
    pub const fn set_mode(&mut self, mode: CompletionMatchMode) {
        self.mode = mode;
        self.highlighted = 0;
    }

    /// Return the zero-based highlighted suggestion index.
    #[must_use]
    pub const fn highlighted(self) -> usize {
        self.highlighted
    }

    /// Return true when the popup was explicitly dismissed after the last edit.
    #[must_use]
    pub const fn is_dismissed(self) -> bool {
        self.dismissed
    }

    /// Re-enable suggestions and reset the cursor after a buffer edit.
    pub const fn reset_on_edit(&mut self) {
        self.highlighted = 0;
        self.dismissed = false;
    }

    /// Hide the completion list until the next buffer edit.
    pub const fn dismiss(&mut self) {
        self.dismissed = true;
    }

    /// Move the highlighted suggestion index up with wrap-around.
    pub const fn move_up(&mut self, count: usize) -> bool {
        if count == 0 {
            return false;
        }
        let current = if self.highlighted >= count {
            count - 1
        } else {
            self.highlighted
        };
        self.highlighted = (current + count - 1) % count;
        true
    }

    /// Move the highlighted suggestion index down with wrap-around.
    pub const fn move_down(&mut self, count: usize) -> bool {
        if count == 0 {
            return false;
        }
        self.highlighted = (self.highlighted + 1) % count;
        true
    }

    /// Return active suggestions for the trailing token in `content`.
    #[must_use]
    pub fn suggestions<'a>(
        self,
        content: &str,
        candidates: &[&'a str],
        enabled: bool,
    ) -> Vec<CompletionSuggestion<'a>> {
        if !enabled || self.dismissed {
            return Vec::new();
        }
        filter_completions(candidates, completion_query(content), self.mode)
    }

    /// Replace the trailing query in `buffer` with `word` when it is an active suggestion.
    pub fn accept(
        &mut self,
        buffer: &mut String,
        candidates: &[&str],
        word: &str,
        enabled: bool,
    ) -> bool {
        let suggestions = self.suggestions(buffer, candidates, enabled);
        if !suggestions.iter().any(|item| item.word == word) {
            return false;
        }
        let query = completion_query(buffer);
        let start = buffer.len() - query.len();
        buffer.replace_range(start.., word);
        self.dismissed = true;
        true
    }
}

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
    for (offset, pair) in text.as_bytes()[2..].windows(2).enumerate() {
        if pair == b"/*" {
            depth += 1;
        } else if pair == b"*/" {
            depth -= 1;
            if depth == 0 {
                return offset + 4;
            }
        }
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

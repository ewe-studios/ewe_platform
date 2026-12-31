//! Source styling, fold ranges, decoration tracking, and completion helpers for a named code editor.

use alloc::{borrow::Cow, collections::BTreeSet, format, string::String, vec, vec::Vec};
use core::fmt::Write as _;
use core::ops::Range;

use foundation_ui_traits::{Html, HtmlText};

use super::messages::Editor;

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

/// Reusable state for tracking collapsed Rust code fold lines.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CodeFoldState {
    folded: BTreeSet<usize>,
}

impl CodeFoldState {
    /// Create an empty fold state with all blocks expanded.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            folded: BTreeSet::new(),
        }
    }

    /// Return the set of currently folded zero-based starting line indices.
    #[must_use]
    pub const fn folded_lines(&self) -> &BTreeSet<usize> {
        &self.folded
    }

    /// Return true when `line` is currently collapsed.
    #[must_use]
    pub fn is_folded(&self, line: usize) -> bool {
        self.folded.contains(&line)
    }

    /// Toggle the fold at `line` when `source` contains a foldable block starting at `line`.
    pub fn toggle(&mut self, source: &str, line: usize) -> bool {
        if !rust_folds(source)
            .iter()
            .any(|fold| fold.first_line == line)
        {
            return false;
        }
        if !self.folded.remove(&line) {
            self.folded.insert(line);
        }
        true
    }

    /// Discard folded lines that no longer start a foldable block in `source`.
    pub fn sync_with_source(&mut self, source: &str) {
        let folds = rust_folds(source);
        self.folded
            .retain(|line| folds.iter().any(|fold| fold.first_line == *line));
    }

    /// Return the utility classes for all currently folded lines.
    #[must_use]
    pub fn classes(&self) -> Vec<String> {
        self.folded
            .iter()
            .map(|line| folded_line_class(*line))
            .collect()
    }
}

/// One named decoration mark tracked across buffer edits.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrackedMark {
    /// Visual role name used in `editor-mark-{role}-{start}-{end}`.
    pub role: Cow<'static, str>,
    /// Original baseline text restored if an undo brings the range back.
    pub original: Cow<'static, str>,
    /// Current tracked byte range inside the buffer.
    pub range: Range<usize>,
}

/// Reusable state for tracking named decoration ranges across buffer edits and undo restoration.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DecorationTrackState {
    baseline: Cow<'static, str>,
    marks: Vec<TrackedMark>,
}

impl DecorationTrackState {
    /// Initialize tracked marks by locating each `(role, original)` substring in `baseline`.
    #[must_use]
    pub fn from_baseline(
        baseline: impl Into<Cow<'static, str>>,
        specs: &[(&'static str, &'static str)],
    ) -> Self {
        let baseline = baseline.into();
        let marks = specs
            .iter()
            .filter_map(|&(role, original)| {
                let start = baseline.find(original)?;
                Some(TrackedMark {
                    role: Cow::Borrowed(role),
                    original: Cow::Borrowed(original),
                    range: start..start + original.len(),
                })
            })
            .collect();
        Self { baseline, marks }
    }

    /// Return the tracked marks in registration order.
    #[must_use]
    pub fn marks(&self) -> &[TrackedMark] {
        &self.marks
    }

    /// Update all tracked mark ranges after a buffer edit from `before` to `after`.
    pub fn apply_edit(&mut self, before: &str, after: &str) {
        for mark in &mut self.marks {
            let removed = mark.range.start == mark.range.end;
            mark.range = track_range(before, after, mark.range.clone());
            if removed {
                if let Some(start) = self.baseline.find(mark.original.as_ref()) {
                    let restored = track_range(
                        self.baseline.as_ref(),
                        after,
                        start..start + mark.original.len(),
                    );
                    if after.get(restored.clone()) == Some(mark.original.as_ref()) {
                        mark.range = restored;
                    }
                }
            }
        }
    }

    /// Return the utility classes for all non-empty tracked marks.
    #[must_use]
    pub fn classes(&self) -> Vec<String> {
        self.marks
            .iter()
            .filter_map(|mark| decoration_mark_class(mark.role.as_ref(), &mark.range))
            .collect()
    }
}

/// Composite builder for rendering a code editor surface with folding, decorations, and completions.
#[derive(Clone, Debug)]
pub struct CodeEditorSurface {
    name: Cow<'static, str>,
    label: HtmlText,
    content: Cow<'static, str>,
    action: Cow<'static, str>,
    read_only: bool,
    base_classes: Cow<'static, str>,
    code_highlighting: bool,
    fold_classes: Vec<String>,
    decorated: bool,
    decoration_classes: Vec<String>,
    completion_bindings: Option<String>,
    extra_classes: Vec<Cow<'static, str>>,
}

impl CodeEditorSurface {
    /// Create a code editor surface with its field identifier, label, buffer text, and action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        content: impl Into<Cow<'static, str>>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            content: content.into(),
            action: action.into(),
            read_only: false,
            base_classes: Cow::Borrowed("editor-code-surface"),
            code_highlighting: false,
            fold_classes: Vec::new(),
            decorated: false,
            decoration_classes: Vec::new(),
            completion_bindings: None,
            extra_classes: Vec::new(),
        }
    }

    /// Set whether edits to the buffer are blocked.
    #[must_use]
    pub const fn with_read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Replace the base surface classes.
    #[must_use]
    pub fn with_base_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.base_classes = classes.into();
        self
    }

    /// Enable Rust syntax highlighting and attach active fold line classes.
    #[must_use]
    pub fn with_code_folds(mut self, folds: &CodeFoldState) -> Self {
        self.code_highlighting = true;
        self.fold_classes = folds.classes();
        self
    }

    /// Enable decoration rendering and attach active tracked mark classes.
    #[must_use]
    pub fn with_decorations(mut self, decorations: &DecorationTrackState) -> Self {
        self.decorated = true;
        self.decoration_classes = decorations.classes();
        self
    }

    /// Attach keyboard navigation, accept, and dismiss action bindings for completions.
    #[must_use]
    pub fn with_completion_bindings(
        mut self,
        up_action: &str,
        down_action: &str,
        accept_action: &str,
        dismiss_action: &str,
    ) -> Self {
        self.completion_bindings = Some(completion_binding_classes(
            up_action,
            down_action,
            accept_action,
            dismiss_action,
        ));
        self
    }

    /// Append an extra utility class to the editor surface.
    #[must_use]
    pub fn with_extra_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        let class = class.into();
        if !class.is_empty() {
            self.extra_classes.push(class);
        }
        self
    }

    /// Compose the full space-separated utility class string for this editor surface.
    #[must_use]
    pub fn surface_classes(&self) -> String {
        let mut classes = String::from(self.base_classes.as_ref());
        for extra in &self.extra_classes {
            let _ = write!(classes, " {extra}");
        }
        if self.code_highlighting {
            classes.push(' ');
            classes.push_str(CODE_EDITOR_CLASS);
            for fold in &self.fold_classes {
                let _ = write!(classes, " {fold}");
            }
        }
        if let Some(bindings) = &self.completion_bindings {
            let _ = write!(classes, " {bindings}");
        }
        if self.decorated {
            classes.push(' ');
            classes.push_str(DECORATED_EDITOR_CLASS);
            for mark in &self.decoration_classes {
                let _ = write!(classes, " {mark}");
            }
        }
        classes
    }

    /// Render the underlying [`Editor`] with live updates and composed surface classes.
    #[must_use]
    pub fn render_live(&self, live_action: impl Into<Cow<'static, str>>) -> Html {
        let mut editor = Editor::new(
            self.name.clone(),
            self.label.clone(),
            self.content.clone(),
            self.action.clone(),
        );
        editor.set_read_only(self.read_only);
        editor.render_live(live_action, &self.surface_classes())
    }
}

/// Reusable completion popup container combining gutter commands, optional hint, and suggestions.
#[derive(Clone, Debug)]
pub struct CompletionPopup {
    id: Cow<'static, str>,
    spacing: Cow<'static, str>,
    hint: Option<HtmlText>,
    hint_class: Cow<'static, str>,
}

impl CompletionPopup {
    /// Create a completion popup container with the given identifier.
    #[must_use]
    pub fn new(id: impl Into<Cow<'static, str>>) -> Self {
        Self {
            id: id.into(),
            spacing: Cow::Borrowed("4"),
            hint: None,
            hint_class: Cow::Borrowed("kit-menu-muted"),
        }
    }

    /// Attach a muted hint caption above the suggestion rows.
    #[must_use]
    pub fn with_hint(mut self, hint: impl Into<HtmlText>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Render the completion popup with gutter command buttons and suggestion items.
    #[must_use]
    pub fn render(&self, commands: Vec<Html>, suggestions: Vec<Html>) -> Html {
        let mut root = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.id.clone().into()),
                ("spacing".into(), self.spacing.clone().into()),
            ],
            false,
        );
        let mut gutter = Html::view_element(
            "Stack",
            vec![("class".into(), "editor-gutter-actions".into())],
            false,
        );
        gutter.children = commands;
        root.children.push(gutter);
        if let Some(hint) = &self.hint {
            let mut hint_node = Html::view_element(
                "Text",
                vec![("class".into(), self.hint_class.clone().into())],
                false,
            );
            let mut text = Html::new();
            text.text = Some(hint.clone());
            hint_node.children.push(text);
            root.children.push(hint_node);
        }
        root.children.extend(suggestions);
        root
    }
}

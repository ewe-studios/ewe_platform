//! Display options, interactive state, and inline diff helpers for `DiffView`.

use alloc::{borrow::ToOwned, format, string::String};
use core::{fmt, ops::Range};

use super::{Annotation, Choice, Document, Hunk, Position, Side, Span};

/// Granularity used to highlight inline changes on edited lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiffInlineMode {
    /// Highlight changed words within an edited line.
    #[default]
    Words,
    /// Highlight changed characters within an edited line.
    Characters,
    /// Highlight only whole lines without inline emphasis.
    WholeLines,
}

/// Visual separator shown before hunks and across folded context gaps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiffHunkSeparator {
    /// Show the raw hunk header text.
    #[default]
    HunkHeader,
    /// Show the count of hidden lines not present in the patch.
    HiddenLineCount,
    /// Render a horizontal divider rule.
    Divider,
    /// Omit separator content.
    None,
}

/// Gutter marker used to indicate added and removed lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiffChangeIndicator {
    /// Show plus and minus signs in the gutter.
    #[default]
    Signs,
    /// Show colored vertical bars in the gutter.
    Bars,
    /// Omit change markers in the gutter.
    None,
}

/// Open submenu inside the `DiffToolbar` options popover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffSubmenu {
    /// Caller-supplied leading submenu (for example, a preset or example picker).
    Custom,
    /// Context line visibility options.
    Context,
    /// Inline change granularity options.
    InlineChanges,
    /// Hunk separator style options.
    HunkSeparator,
    /// Gutter change indicator options.
    ChangeIndicator,
}

/// Error returned when a `DiffViewState` command cannot be parsed or applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffCommandError {
    message: &'static str,
}

impl DiffCommandError {
    /// Create a command error with a plain description.
    #[must_use]
    pub const fn new(message: &'static str) -> Self {
        Self { message }
    }

    /// Return the human-readable error message.
    #[must_use]
    pub const fn message(&self) -> &'static str {
        self.message
    }
}

impl fmt::Display for DiffCommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message)
    }
}

/// Display and rendering options for a `DiffView`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffViewOptions {
    /// Inline highlight granularity for edited lines.
    pub inline_mode: DiffInlineMode,
    /// Style of hunk separators and fold headers.
    pub separator: DiffHunkSeparator,
    /// Gutter indicator for added and removed lines.
    pub indicator: DiffChangeIndicator,
    /// Tint the background of added, removed, and warning lines.
    pub tint_changed_lines: bool,
    /// Highlight the row under the pointer.
    pub highlight_hovered_line: bool,
    /// Wrap long source lines instead of scrolling horizontally.
    pub wrap_long_lines: bool,
    /// Row count above which unchanged context rows use compact markup.
    /// Defaults to 1000 rows, matching common web diff viewer virtualization thresholds.
    pub compact_row_threshold: usize,
    /// Number of hidden context rows revealed per incremental fold expansion.
    /// Defaults to 20 lines, matching GitHub and GitLab diff viewers.
    pub fold_step: usize,
}

impl Default for DiffViewOptions {
    fn default() -> Self {
        Self {
            inline_mode: DiffInlineMode::Words,
            separator: DiffHunkSeparator::HunkHeader,
            indicator: DiffChangeIndicator::Signs,
            tint_changed_lines: true,
            highlight_hovered_line: false,
            wrap_long_lines: false,
            compact_row_threshold: 1000,
            fold_step: 20,
        }
    }
}

impl DiffViewOptions {
    /// Set the inline change highlight mode.
    #[must_use]
    pub const fn with_inline_mode(mut self, mode: DiffInlineMode) -> Self {
        self.inline_mode = mode;
        self
    }

    /// Set the hunk separator style.
    #[must_use]
    pub const fn with_separator(mut self, separator: DiffHunkSeparator) -> Self {
        self.separator = separator;
        self
    }

    /// Set the gutter change indicator style.
    #[must_use]
    pub const fn with_indicator(mut self, indicator: DiffChangeIndicator) -> Self {
        self.indicator = indicator;
        self
    }

    /// Enable or disable background tinting on changed lines.
    #[must_use]
    pub const fn with_tint_changed_lines(mut self, enabled: bool) -> Self {
        self.tint_changed_lines = enabled;
        self
    }

    /// Enable or disable hover highlighting on rows.
    #[must_use]
    pub const fn with_highlight_hovered_line(mut self, enabled: bool) -> Self {
        self.highlight_hovered_line = enabled;
        self
    }

    /// Enable or disable line wrapping for long source lines.
    #[must_use]
    pub const fn with_wrap_long_lines(mut self, enabled: bool) -> Self {
        self.wrap_long_lines = enabled;
        self
    }

    /// Set the row count threshold for compact unchanged context rows.
    #[must_use]
    pub const fn with_compact_row_threshold(mut self, threshold: usize) -> Self {
        self.compact_row_threshold = threshold;
        self
    }

    /// Set the number of lines revealed per incremental fold expansion.
    #[must_use]
    pub const fn with_fold_step(mut self, step: usize) -> Self {
        self.fold_step = step;
        self
    }
}

/// Active inline comment composer anchored to a source line or selection span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffCommentComposer {
    /// Source span where the submitted comment will anchor.
    pub span: Span,
    /// Current draft text typed by the user.
    pub draft: String,
}

/// Interactive state for `DiffView` and `DiffToolbar`.
#[derive(Clone, Debug, Default)]
pub struct DiffViewState {
    /// Underlying patch document, files, hunks, selection, and review notes.
    pub doc: Document,
    /// Active display options.
    pub options: DiffViewOptions,
    /// Whether the toolbar Options popover is open.
    pub options_open: bool,
    /// Active submenu inside the Options popover, if any.
    pub submenu: Option<DiffSubmenu>,
    /// Case-insensitive search query highlighted across visible lines.
    pub query: String,
    /// Current navigated change position.
    pub current_change: Option<Position>,
    /// Optional warning notice displayed as a toast below the patch.
    pub warning_notice: Option<String>,
    /// Active inline comment composer, if open on a diff line.
    pub comment_composer: Option<DiffCommentComposer>,
    mode_explicit: bool,
}

impl DiffViewState {
    /// Create interactive state for a patch document with default display options.
    #[must_use]
    pub fn new(doc: Document) -> Self {
        Self::with_options(doc, DiffViewOptions::default())
    }

    /// Create interactive state for a patch document with explicit display options.
    #[must_use]
    pub fn with_options(doc: Document, options: DiffViewOptions) -> Self {
        Self {
            doc,
            options,
            options_open: false,
            submenu: None,
            query: String::new(),
            current_change: None,
            warning_notice: None,
            comment_composer: None,
            mode_explicit: false,
        }
    }

    /// Return true when the user explicitly chose unified or split mode.
    #[must_use]
    pub const fn is_mode_explicit(&self) -> bool {
        self.mode_explicit
    }

    /// Replace the document while preserving split mode and context count.
    pub fn replace_document(&mut self, mut doc: Document) {
        doc.split = self.doc.split;
        doc.context = self.doc.context;
        self.doc = doc;
        self.current_change = None;
        self.warning_notice = None;
        self.comment_composer = None;
        self.close_menus();
    }

    /// Update the active search query.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
    }

    /// Set or clear the warning toast notice.
    pub fn set_warning_notice(&mut self, notice: Option<String>) {
        self.warning_notice = notice;
    }

    /// Toggle background tinting on changed lines.
    pub fn toggle_tint_changed_lines(&mut self) {
        self.options.tint_changed_lines = !self.options.tint_changed_lines;
    }

    /// Toggle hover row highlighting.
    pub fn toggle_highlight_hovered_line(&mut self) {
        self.options.highlight_hovered_line = !self.options.highlight_hovered_line;
    }

    /// Toggle line wrapping for long source lines.
    pub fn toggle_wrap_long_lines(&mut self) {
        self.options.wrap_long_lines = !self.options.wrap_long_lines;
    }

    /// Open or close a submenu inside the options popover.
    pub fn toggle_submenu(&mut self, submenu: DiffSubmenu) {
        if self.submenu == Some(submenu) {
            self.submenu = None;
        } else {
            self.submenu = Some(submenu);
        }
    }

    /// Close the options popover and any active submenu.
    pub fn close_menus(&mut self) {
        self.options_open = false;
        self.submenu = None;
    }

    /// Mark a review comment resolved or unresolved by index.
    pub fn set_review_resolved(&mut self, index: usize, resolved: bool) {
        if let Some(note) = self.doc.notes.get_mut(index) {
            note.resolved = resolved;
        }
    }

    /// Open the inline comment composer anchored to a source line or active selection span.
    pub fn open_comment_composer(&mut self, file: usize, side: Side, line: usize) {
        let (anchor, end) = match self.doc.selection {
            Some(span) if span.file == file && span.side == side => {
                let first = span.anchor.min(span.end);
                let last = span.anchor.max(span.end);
                if (first..=last).contains(&line) {
                    (first, last)
                } else {
                    (line, line)
                }
            }
            _ => (line, line),
        };
        self.comment_composer = Some(DiffCommentComposer {
            span: Span {
                file,
                side,
                anchor,
                end,
            },
            draft: String::new(),
        });
    }

    /// Update the draft text inside the open inline comment composer.
    pub fn set_comment_draft(&mut self, draft: impl Into<String>) {
        if let Some(composer) = &mut self.comment_composer {
            composer.draft = draft.into();
        }
    }

    /// Close the open inline comment composer without saving a comment.
    pub fn cancel_comment_composer(&mut self) {
        self.comment_composer = None;
    }

    /// Submit the open inline comment composer and append a review comment when non-empty.
    pub fn submit_comment_composer(&mut self) -> bool {
        let Some(composer) = self.comment_composer.as_ref() else {
            return false;
        };
        let trimmed = composer.draft.trim();
        if trimmed.is_empty() {
            return false;
        }
        let span = composer.span;
        let text = trimmed.to_owned();
        self.doc.notes.push(Annotation {
            span,
            text,
            resolved: false,
        });
        self.comment_composer = None;
        true
    }

    /// Append a review comment anchored to a source line or active selection span.
    pub fn add_comment_at(&mut self, file: usize, side: Side, line: usize) {
        let (anchor, end, text) = match self.doc.selection {
            Some(span) if span.file == file && span.side == side => {
                let first = span.anchor.min(span.end);
                let last = span.anchor.max(span.end);
                if (first..=last).contains(&line) {
                    let label = if first == last {
                        format!("New comment on line {last}.")
                    } else {
                        format!("New comment on lines {first}–{last}.")
                    };
                    (first, last, label)
                } else {
                    (line, line, format!("New comment on line {line}."))
                }
            }
            _ => (line, line, format!("New comment on line {line}.")),
        };
        self.doc.notes.push(Annotation {
            span: Span {
                file,
                side,
                anchor,
                end,
            },
            text,
            resolved: false,
        });
    }

    /// Select every numbered line on the active file and side.
    pub fn select_all_active_side(&mut self) {
        let file_idx = self.doc.selection.map_or(0, |s| s.file);
        let side = self.doc.selection.map_or(Side::New, |s| s.side);
        let Some(file) = self.doc.files.get(file_idx) else {
            return;
        };
        let mut first = None;
        let mut last = None;
        for (old_num, new_num, _) in file.hunks.iter().flat_map(Hunk::numbered) {
            if let Some(line) = if side == Side::Old { old_num } else { new_num } {
                if first.is_none() {
                    first = Some(line);
                }
                last = Some(line);
            }
        }
        if let (Some(anchor), Some(end)) = (first, last) {
            self.doc.selection = Some(Span {
                file: file_idx,
                side,
                anchor,
                end,
            });
        }
    }

    /// Apply a standard `DiffView` or `DiffToolbar` command string.
    ///
    /// # Errors
    ///
    /// Returns [`DiffCommandError`] when `command` is unknown or carries invalid arguments.
    pub fn apply_command(&mut self, command: &str) -> Result<(), DiffCommandError> {
        match command {
            "next" => self.current_change = self.doc.next(self.current_change, true),
            "previous" => self.current_change = self.doc.next(self.current_change, false),
            "mode-unified" => {
                self.doc.split = false;
                self.mode_explicit = true;
            }
            "mode-split" => {
                self.doc.split = true;
                self.mode_explicit = true;
            }
            "options" => {
                self.options_open = !self.options_open;
                if !self.options_open {
                    self.submenu = None;
                }
            }
            "sub-context" => self.toggle_submenu(DiffSubmenu::Context),
            "sub-inline" => self.toggle_submenu(DiffSubmenu::InlineChanges),
            "sub-separator" => self.toggle_submenu(DiffSubmenu::HunkSeparator),
            "sub-indicator" => self.toggle_submenu(DiffSubmenu::ChangeIndicator),
            "review-resolve" => self.set_review_resolved(0, true),
            "review-reopen" => self.set_review_resolved(0, false),
            "comment-cancel" => self.cancel_comment_composer(),
            "comment-submit" => {
                let _ = self.submit_comment_composer();
            }
            "conflict-current" => self.doc.choice = Choice::Current,
            "conflict-incoming" => self.doc.choice = Choice::Incoming,
            "conflict-both" => self.doc.choice = Choice::Both,
            "conflict-undo" => self.doc.choice = Choice::Unresolved,
            "select-all" => self.select_all_active_side(),
            _ => self.apply_parameterized_command(command)?,
        }
        Ok(())
    }

    fn apply_parameterized_command(&mut self, command: &str) -> Result<(), DiffCommandError> {
        if let Some(rest) = command.strip_prefix("toggle-file-").or_else(|| {
            command
                .strip_prefix("file-")
                .and_then(|s| s.strip_suffix("-toggle"))
        }) {
            let index = rest
                .parse::<usize>()
                .map_err(|_| DiffCommandError::new("Choose a valid file"))?;
            self.doc.toggle_file(index);
            return Ok(());
        }
        if let Some(rest) = command.strip_prefix("review-resolve-") {
            let idx = rest
                .parse::<usize>()
                .map_err(|_| DiffCommandError::new("Choose a valid review comment"))?;
            self.set_review_resolved(idx, true);
            return Ok(());
        }
        if let Some(rest) = command.strip_prefix("review-reopen-") {
            let idx = rest
                .parse::<usize>()
                .map_err(|_| DiffCommandError::new("Choose a valid review comment"))?;
            self.set_review_resolved(idx, false);
            return Ok(());
        }
        if let Some(rest) = command.strip_prefix("add-comment-") {
            let mut parts = rest.split('-');
            let file = parts
                .next()
                .and_then(|v| v.parse::<usize>().ok())
                .ok_or_else(|| DiffCommandError::new("Invalid comment file"))?;
            let side = match parts.next() {
                Some("old") => Side::Old,
                Some("new") => Side::New,
                _ => return Err(DiffCommandError::new("Invalid comment side")),
            };
            let line = parts
                .next()
                .and_then(|v| v.parse::<usize>().ok())
                .ok_or_else(|| DiffCommandError::new("Invalid comment line"))?;
            self.open_comment_composer(file, side, line);
            return Ok(());
        }
        if let Some(rest) = command.strip_prefix("fold-") {
            return self.apply_fold(rest);
        }
        if let Some(rest) = command.strip_prefix("select-") {
            return self.apply_selection(rest, false);
        }
        if let Some(rest) = command.strip_prefix("extend-") {
            return self.apply_selection(rest, true);
        }
        self.apply_display_option(command)
    }

    fn apply_display_option(&mut self, command: &str) -> Result<(), DiffCommandError> {
        match command {
            "ctx-three" => {
                self.doc.context = Some(3);
                self.doc.collapse();
            }
            "ctx-all" => {
                self.doc.context = None;
                self.doc.expanded = true;
            }
            "ctx-expand" => self.doc.expanded = true,
            "ctx-collapse" => self.doc.collapse(),
            "inline-words" => self.options.inline_mode = DiffInlineMode::Words,
            "inline-chars" => self.options.inline_mode = DiffInlineMode::Characters,
            "inline-whole" => self.options.inline_mode = DiffInlineMode::WholeLines,
            "sep-header" => self.options.separator = DiffHunkSeparator::HunkHeader,
            "sep-count" => self.options.separator = DiffHunkSeparator::HiddenLineCount,
            "sep-divider" => self.options.separator = DiffHunkSeparator::Divider,
            "sep-none" => self.options.separator = DiffHunkSeparator::None,
            "ind-signs" => self.options.indicator = DiffChangeIndicator::Signs,
            "ind-bars" => self.options.indicator = DiffChangeIndicator::Bars,
            "ind-none" => self.options.indicator = DiffChangeIndicator::None,
            _ => return Err(DiffCommandError::new("Choose a named diff command")),
        }
        self.close_menus();
        Ok(())
    }

    fn apply_fold(&mut self, spec: &str) -> Result<(), DiffCommandError> {
        let mut parts = spec.split('-');
        let file = parts
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .ok_or_else(|| DiffCommandError::new("Invalid fold file"))?;
        let hunk = parts
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .ok_or_else(|| DiffCommandError::new("Invalid fold hunk"))?;
        let start = parts
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .ok_or_else(|| DiffCommandError::new("Invalid fold start"))?;
        let end = parts
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .ok_or_else(|| DiffCommandError::new("Invalid fold end"))?;
        self.doc.expand(file, hunk, start..end);
        Ok(())
    }

    fn apply_selection(&mut self, spec: &str, extend: bool) -> Result<(), DiffCommandError> {
        let mut parts = spec.split('-');
        let file = parts
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .ok_or_else(|| DiffCommandError::new("Invalid selection file"))?;
        let side = match parts.next() {
            Some("old") => Side::Old,
            Some("new") => Side::New,
            _ => return Err(DiffCommandError::new("Invalid selection side")),
        };
        let line = parts
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .ok_or_else(|| DiffCommandError::new("Invalid selection line"))?;
        let anchor = if extend {
            self.doc
                .selection
                .filter(|s| s.file == file && s.side == side)
                .map_or(line, |s| s.anchor)
        } else {
            line
        };
        self.doc.selection = Some(Span {
            file,
            side,
            anchor,
            end: line,
        });
        Ok(())
    }

    /// Return whether `line` on `file` and `side` lies inside the active selection span.
    #[must_use]
    pub fn is_selected(&self, file: usize, side: Side, line: usize) -> bool {
        let Some(span) = self.doc.selection else {
            return false;
        };
        let (first, last) = (span.anchor.min(span.end), span.anchor.max(span.end));
        span.file == file && span.side == side && (first..=last).contains(&line)
    }

    /// Return whether `line` is the ending line of the active selection span.
    #[must_use]
    pub fn is_selection_end(&self, file: usize, side: Side, line: usize) -> bool {
        let Some(span) = self.doc.selection else {
            return false;
        };
        let last = span.anchor.max(span.end);
        span.file == file && span.side == side && last == line
    }

    /// Compute byte ranges to highlight inline on an edited pair.
    #[must_use]
    pub fn inline_ranges(
        &self,
        old: &str,
        new: &str,
    ) -> (Option<Range<usize>>, Option<Range<usize>>) {
        match self.options.inline_mode {
            DiffInlineMode::WholeLines => (None, None),
            DiffInlineMode::Characters => char_diff(old, new),
            DiffInlineMode::Words => word_diff(old, new),
        }
    }

    /// Return the total number of rows across all hunks in the document.
    #[must_use]
    pub fn total_rows(&self) -> usize {
        self.doc
            .files
            .iter()
            .flat_map(|f| &f.hunks)
            .map(|h| h.rows.len())
            .sum()
    }

    /// Return whether compact unchanged context rendering is active for this document.
    #[must_use]
    pub fn uses_compact_unchanged_rows(&self) -> bool {
        self.total_rows() >= self.options.compact_row_threshold
    }
}

/// Compute character-level differing byte ranges between two lines.
#[must_use]
pub fn char_diff(old: &str, new: &str) -> (Option<Range<usize>>, Option<Range<usize>>) {
    let mut prefix = 0usize;
    for (a, b) in old.char_indices().zip(new.char_indices()) {
        if a.1 != b.1 {
            break;
        }
        prefix = a.0 + a.1.len_utf8();
    }
    let mut suffix = 0usize;
    for (a, b) in old[prefix..].chars().rev().zip(new[prefix..].chars().rev()) {
        if a != b {
            break;
        }
        suffix += a.len_utf8();
    }
    let old_end = old.len().saturating_sub(suffix);
    let new_end = new.len().saturating_sub(suffix);
    (
        (prefix < old_end).then_some(prefix..old_end),
        (prefix < new_end).then_some(prefix..new_end),
    )
}

/// Compute word-level differing byte ranges between two lines.
#[must_use]
pub fn word_diff(old: &str, new: &str) -> (Option<Range<usize>>, Option<Range<usize>>) {
    let (Some(mut old_r), Some(mut new_r)) = char_diff(old, new) else {
        return (None, None);
    };
    let expand = |s: &str, range: &mut Range<usize>| {
        while range.start > 0 {
            let prev = s[..range.start].chars().next_back().unwrap_or(' ');
            if prev.is_ascii_alphanumeric() || prev == '_' {
                range.start -= prev.len_utf8();
            } else {
                break;
            }
        }
        while range.end < s.len() {
            let next = s[range.end..].chars().next().unwrap_or(' ');
            if next.is_ascii_alphanumeric() || next == '_' {
                range.end += next.len_utf8();
            } else {
                break;
            }
        }
    };
    expand(old, &mut old_r);
    expand(new, &mut new_r);
    (Some(old_r), Some(new_r))
}

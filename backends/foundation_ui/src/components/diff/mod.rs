//! Preserve supplied source positions independently of the visible patch layout.

use alloc::{collections::BTreeSet, string::String, vec, vec::Vec};
use core::ops::Range;

mod context;
mod dom;
mod options;
mod rows;
mod toolbar;
mod view;

pub use dom::{DiffActionConfig, DiffLineIdOverride, DiffWarning};
pub use options::{
    char_diff, word_diff, DiffChangeIndicator, DiffCommandError, DiffCommentComposer,
    DiffHunkSeparator, DiffInlineMode, DiffSubmenu, DiffViewOptions, DiffViewState,
};
pub use toolbar::{DiffCustomSubmenu, DiffToolbar, DiffToolbarLabels};
pub use view::DiffView;

/// A side identifies the original or modified source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Original text.
    Old,
    /// Modified text.
    New,
}

/// The active alternative of a merge conflict.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Display both alternatives and their controls.
    #[default]
    Unresolved,
    /// Keep the current source.
    Current,
    /// Keep the incoming source.
    Incoming,
    /// Keep the complete current block before the incoming block.
    Both,
}

/// Aligned source lines. An absent side has no line number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pair {
    /// The two sides have the same text.
    Same(String),
    /// Replace the original text.
    Edit(String, String),
    /// Insert a new line.
    Added(String),
    /// Remove an old line.
    Removed(String),
    /// The current and incoming alternatives.
    Conflict(String, String),
}

impl Pair {
    /// Supply an unchanged line.
    #[must_use]
    pub fn same(text: impl Into<String>) -> Self {
        Self::Same(text.into())
    }
    /// Supply a replacement.
    #[must_use]
    pub fn edit(old: impl Into<String>, new: impl Into<String>) -> Self {
        Self::Edit(old.into(), new.into())
    }
    /// Supply an insertion.
    #[must_use]
    pub fn added(text: impl Into<String>) -> Self {
        Self::Added(text.into())
    }
    /// Supply two alternatives.
    #[must_use]
    pub fn conflict(current: impl Into<String>, incoming: impl Into<String>) -> Self {
        Self::Conflict(current.into(), incoming.into())
    }

    /// Return only the text supplied on this side.
    #[must_use]
    pub fn source(&self, side: Side) -> Option<&str> {
        match (self, side) {
            (Self::Same(text), _)
            | (Self::Removed(text) | Self::Edit(text, _) | Self::Conflict(text, _), Side::Old)
            | (Self::Added(text) | Self::Edit(_, text) | Self::Conflict(_, text), Side::New) => {
                Some(text)
            }
            _ => None,
        }
    }
    /// Return the retained text from one conflict pair.
    #[must_use]
    pub fn resolved(&self, choice: Choice) -> Vec<&str> {
        match self {
            Self::Conflict(a, b) => match choice {
                Choice::Current => vec![a],
                Choice::Incoming => vec![b],
                Choice::Unresolved | Choice::Both => vec![a, b],
            },
            _ => self.source(Side::New).into_iter().collect(),
        }
    }
}

/// One supplied patch range with original and modified line numbers.
#[derive(Clone, Debug)]
pub struct Hunk {
    /// Original range start.
    pub old: usize,
    /// Modified range start.
    pub new: usize,
    /// Header from the patch.
    pub header: String,
    /// Pairs in original order.
    pub rows: Vec<Pair>,
}

impl Hunk {
    /// Keep the supplied starts even when the patch omits earlier lines.
    #[must_use]
    pub fn new(old: usize, new: usize, header: impl Into<String>, rows: Vec<Pair>) -> Self {
        Self {
            old,
            new,
            header: header.into(),
            rows,
        }
    }

    /// Map pairs to source numbers. An empty side does not consume a number.
    pub fn numbered(&self) -> impl Iterator<Item = (Option<usize>, Option<usize>, &Pair)> {
        let (mut old, mut new) = (self.old, self.new);
        self.rows.iter().map(move |pair| {
            let a = pair.source(Side::Old).map(|_| {
                old += 1;
                old - 1
            });
            let b = pair.source(Side::New).map(|_| {
                new += 1;
                new - 1
            });
            (a, b, pair)
        })
    }
}

/// One ordered file entry. Several entries can share the same path.
#[derive(Clone, Debug)]
pub struct File {
    /// Source path for disclosure.
    pub path: String,
    /// Modification or metadata status.
    pub status: String,
    /// Additional patch metadata.
    pub metadata: Vec<String>,
    /// Ordered patch ranges.
    pub hunks: Vec<Hunk>,
    /// Side without its last newline, if any.
    pub missing_newline: Option<Side>,
}
impl File {
    /// Create an entry from supplied ranges.
    #[must_use]
    pub fn new(path: impl Into<String>, hunks: Vec<Hunk>) -> Self {
        Self {
            path: path.into(),
            status: String::new(),
            metadata: Vec::new(),
            hunks,
            missing_newline: None,
        }
    }
    /// Count additions and removals separately.
    #[must_use]
    pub fn totals(&self) -> (usize, usize) {
        let mut result = (0, 0);
        for pair in self
            .hunks
            .iter()
            .flat_map(|h| &h.rows)
            .filter(|pair| !matches!(pair, Pair::Same(_)))
        {
            result.0 += usize::from(pair.source(Side::New).is_some());
            result.1 += usize::from(pair.source(Side::Old).is_some());
        }
        result
    }
}

/// A source position within a distinct file entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    /// Zero-based file index.
    pub file: usize,
    /// One-based source line.
    pub line: usize,
}

/// A selection on one side, including both endpoint lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// Zero-based file index.
    pub file: usize,
    /// Source side.
    pub side: Side,
    /// First selected line.
    pub anchor: usize,
    /// Moving end of selection.
    pub end: usize,
}

/// A review on a source range.
#[derive(Clone, Debug)]
pub struct Annotation {
    /// Reviewed lines.
    pub span: Span,
    /// Reviewer text.
    pub text: String,
    /// Whether the reviewer marked the note resolved.
    pub resolved: bool,
}

/// Source and view state for a patch review.
#[derive(Clone, Debug, Default)]
pub struct Document {
    /// Ordered source entries.
    pub files: Vec<File>,
    /// Review notes anchored to source, independent of layout.
    pub notes: Vec<Annotation>,
    /// Render side by side.
    pub split: bool,
    /// Selected source range.
    pub selection: Option<Span>,
    /// Current merge resolution. Set to unresolved to undo.
    pub choice: Choice,
    /// Number of unchanged pairs on each side. None shows all supplied context.
    pub context: Option<usize>,
    /// Override context without replacing the setting.
    pub expanded: bool,
    closed: BTreeSet<String>,
    revealed: Vec<(usize, usize, Range<usize>)>,
}

impl Document {
    /// Open all files with three surrounding lines per change.
    #[must_use]
    pub fn new(files: Vec<File>) -> Self {
        Self {
            files,
            context: Some(3),
            ..Self::default()
        }
    }

    /// Disclosure applies to each occurrence of the same source path.
    pub fn toggle_file(&mut self, index: usize) {
        if let Some(file) = self.files.get(index) {
            if !self.closed.remove(&file.path) {
                self.closed.insert(file.path.clone());
            }
        }
    }
    /// Test if the file content is visible.
    #[must_use]
    pub fn open(&self, file: &File) -> bool {
        !self.closed.contains(&file.path)
    }

    /// Collect only the selected side. Never join two ranges across missing source.
    #[must_use]
    pub fn selected_text(&self) -> Option<String> {
        let span = self.selection?;
        let (first, last) = (span.anchor.min(span.end), span.end.max(span.anchor));
        let mut text = Vec::new();
        let mut expected = first..=last;
        for (a, b, row) in self
            .files
            .get(span.file)?
            .hunks
            .iter()
            .flat_map(Hunk::numbered)
        {
            let line = if span.side == Side::Old { a } else { b };
            if let Some(number) = line.filter(|n| (first..=last).contains(n)) {
                if expected.next() != Some(number) {
                    return None;
                }
                text.push(row.source(span.side)?);
            }
        }
        expected.is_empty().then(|| text.join("\n"))
    }

    /// Match case-insensitive source text and return byte ranges from the original string.
    #[must_use]
    pub fn matches(text: &str, query: &str) -> Vec<Range<usize>> {
        if query.is_empty() {
            return Vec::new();
        }
        let mut folded = String::new();
        let mut offsets = Vec::new();
        for (start, c) in text.char_indices() {
            for lower in c.to_lowercase() {
                folded.push(lower);
                offsets.resize(folded.len(), (start, start + c.len_utf8()));
            }
        }
        let needle = query.to_lowercase();
        folded
            .match_indices(&needle)
            .map(|(i, _)| offsets[i].0..offsets[i + needle.len() - 1].1)
            .collect()
    }
}

//! Named message content, attachment actions, and document state.

use alloc::{
    borrow::Cow,
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::ops::Range;

use foundation_ui_traits::{Html, HtmlText};

use super::{
    collections::{named, scroll_rows, text},
    Button, TextInput, Textarea,
};
use crate::shared::attachment::{AttachmentAttempt, AttachmentRetry, AttachmentStatus};

/// One named attachment with separate retry and remove actions.
#[derive(Clone, Debug)]
pub struct Attachment {
    name: Cow<'static, str>,
    file: HtmlText,
    retry: Button,
    remove: Button,
    state: AttachmentRetry,
}

impl Attachment {
    /// Create a failed attachment that the user can retry or remove.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        file: impl Into<HtmlText>,
        retry_label: impl Into<HtmlText>,
        remove_label: impl Into<HtmlText>,
        retry_action: impl Into<Cow<'static, str>>,
        remove_action: impl Into<Cow<'static, str>>,
    ) -> Self {
        let name = name.into();
        Self {
            file: file.into(),
            retry: Button::new(format!("{name}-retry"), retry_label, retry_action),
            remove: Button::new(format!("{name}-remove"), remove_label, remove_action),
            name,
            state: AttachmentRetry::default(),
        }
    }

    /// Start one retry and return its identity.
    pub fn retry(&mut self) -> Option<AttachmentAttempt> {
        self.state.retry()
    }

    /// Resolve the current attempt. Existing or removed files ignore late results.
    pub fn complete(&mut self, attempt: AttachmentAttempt, succeeded: bool) -> bool {
        self.state.complete(attempt, succeeded)
    }

    /// Remove this attachment and invalidate its active attempt.
    pub fn remove(&mut self) {
        self.state.remove();
    }

    /// Return the current transfer status.
    #[must_use]
    pub const fn status(&self) -> AttachmentStatus {
        self.state.status()
    }

    /// Render the file and available actions. Removed files have no view.
    #[must_use]
    pub fn render(&self) -> Option<Html> {
        let status = self.status();
        if status == AttachmentStatus::Removed {
            return None;
        }
        let mut group = named("Stack", self.name.clone(), Some(self.file.clone()));
        group.children.push(text(self.file.clone()));
        if status != AttachmentStatus::Attached {
            group
                .children
                .push(self.retry.render(status == AttachmentStatus::Failed));
        }
        group.children.push(self.remove.render(true));
        Some(group)
    }
}

/// Named message text with application-owned reactions.
#[derive(Clone, Debug)]
pub struct Bubble {
    name: Cow<'static, str>,
    content: Html,
    class: Option<HtmlText>,
    reactions: Vec<Html>,
}

impl Bubble {
    /// Define the bubble name and message text.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, content: impl Into<HtmlText>) -> Self {
        let name = name.into();
        let mut body = text(content.into());
        body.attributes
            .push(("id".into(), format!("{name}-text").into()));
        Self::rich(name, body)
    }

    /// Use the supplied content as the first child of the message.
    #[must_use]
    pub fn rich(name: impl Into<Cow<'static, str>>, content: Html) -> Self {
        Self {
            name: name.into(),
            content,
            class: None,
            reactions: Vec::new(),
        }
    }

    /// Apply the supplied style classes to the message surface.
    #[must_use]
    pub fn class(mut self, classes: impl Into<HtmlText>) -> Self {
        self.class = Some(classes.into());
        self
    }

    /// Add a named reaction with its current selected state.
    #[must_use]
    pub fn with_reaction(mut self, reaction: Html) -> Self {
        self.reactions.push(reaction);
        self
    }

    /// Render the message and the supplied reactions in reading order.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut group = named("Stack", self.name.clone(), None);
        if let Some(classes) = &self.class {
            group.attributes.push(("class".into(), classes.clone()));
        }
        group.children.push(self.content.clone());
        group.children.extend(self.reactions.iter().cloned());
        group
    }
}

/// Copies the current bound button value after a successful desktop action.
pub const CLIPBOARD_VALUE_CLASS: &str = "clipboard-copy-value";

/// A named copy command that carries the displayed application value.
#[derive(Clone, Debug)]
pub struct Clipboard(Button);

impl Clipboard {
    /// Create a copy command and set its registered application action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self(Button::new(name, label, action))
    }

    /// Render a copy command for the current content.
    #[must_use]
    pub fn render(&self, value: impl Into<HtmlText>) -> Html {
        let mut button = self
            .0
            .clone()
            .append_class(CLIPBOARD_VALUE_CLASS)
            .render(true);
        button.attributes.push(("value".into(), value.into()));
        button
    }

    /// Use a custom button face while keeping the accessible label and exact copy value.
    #[must_use]
    pub fn render_with_content(
        &self,
        value: impl Into<HtmlText>,
        content: Html,
        classes: &str,
    ) -> Html {
        self.0
            .clone()
            .with_utility_classes(String::from(classes))
            .append_class(CLIPBOARD_VALUE_CLASS)
            .with_value(value)
            .render_with_content(content, true)
    }

    /// Send the action's text to the caller's clipboard writer.
    pub fn copy<T>(&self, value: &str, write: impl FnOnce(&str) -> T) -> T {
        write(value)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Change {
    Context,
    Removed,
    Added,
}

/// One text line and its relationship to the compared versions.
#[derive(Clone, Debug)]
pub struct DiffLine {
    content: HtmlText,
    change: Change,
}

impl DiffLine {
    /// Create an unchanged line.
    #[must_use]
    pub fn context(content: impl Into<HtmlText>) -> Self {
        Self {
            content: content.into(),
            change: Change::Context,
        }
    }

    /// Create a line removed from the new content.
    #[must_use]
    pub fn removed(content: impl Into<HtmlText>) -> Self {
        Self {
            content: content.into(),
            change: Change::Removed,
        }
    }

    /// Create a line added to the new content.
    #[must_use]
    pub fn added(content: impl Into<HtmlText>) -> Self {
        Self {
            content: content.into(),
            change: Change::Added,
        }
    }
}

/// Marks a named document whose text can be selected and copied.
pub const SELECTABLE_DOCUMENT_CLASS: &str = "selectable-document";

/// Marks the selected change in a rendered diff.
pub const DIFF_CURRENT_CLASS: &str = "diff-current";

/// A named ordered diff with navigation between changes.
#[derive(Clone, Debug)]
pub struct Diff {
    name: Cow<'static, str>,
    lines: Vec<DiffLine>,
    current: Option<usize>,
}

impl Diff {
    /// Create a diff from an ordered set of document changes.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        lines: impl IntoIterator<Item = DiffLine>,
    ) -> Self {
        Self {
            name: name.into(),
            lines: lines.into_iter().collect(),
            current: None,
        }
    }

    /// Return the zero-based index of the current change.
    #[must_use]
    pub const fn current_change(&self) -> Option<usize> {
        self.current
    }

    /// Visit the next change without passing the end of the document.
    pub fn next_change(&mut self) -> Option<usize> {
        let start = self.current.map_or(0, |index| index + 1);
        let found = self
            .lines
            .iter()
            .enumerate()
            .skip(start)
            .find(|(_, line)| line.change != Change::Context);
        self.visit(found.map(|(index, _)| index))
    }

    /// Visit the previous change without passing the start of the document.
    pub fn previous_change(&mut self) -> Option<usize> {
        let end = self.current.unwrap_or(self.lines.len());
        let found = self.lines[..end]
            .iter()
            .enumerate()
            .rfind(|(_, line)| line.change != Change::Context);
        self.visit(found.map(|(index, _)| index))
    }

    fn visit(&mut self, index: Option<usize>) -> Option<usize> {
        if let Some(index) = index {
            self.current = Some(index);
        }
        index
    }

    /// Render named change controls around the ordered diff.
    #[must_use]
    pub fn render_navigation(
        &self,
        previous: impl Into<HtmlText>,
        next: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Html {
        let action = action.into();
        let first = self.current.unwrap_or(self.lines.len());
        let next_start = self.current.map_or(0, |index| index + 1);
        let previous_available = self.lines[..first]
            .iter()
            .any(|line| line.change != Change::Context);
        let next_available = self.lines[next_start..]
            .iter()
            .any(|line| line.change != Change::Context);
        let mut view = named("Stack", format!("{}-navigation", self.name), None);
        view.children.extend([
            self.render_lines(true),
            Button::new(format!("{}-previous", self.name), previous, action.clone())
                .with_value("previous")
                .render(previous_available),
            Button::new(format!("{}-next", self.name), next, action)
                .with_value("next")
                .render(next_available),
        ]);
        view
    }

    /// Render the ordered lines with their change type.
    #[must_use]
    pub fn render(&self) -> Html {
        self.render_lines(false)
    }

    fn render_lines(&self, interactive: bool) -> Html {
        let mut diff = named("Stack", self.name.clone(), None);
        if interactive {
            diff.attributes
                .push(("class".into(), SELECTABLE_DOCUMENT_CLASS.into()));
        }
        for (index, line) in self.lines.iter().enumerate() {
            let mut node = text(line.content.clone());
            let kind = match line.change {
                Change::Context => "diff-line diff-context",
                Change::Removed => "diff-line diff-removed",
                Change::Added => "diff-line diff-added",
            };
            let classes = if interactive && self.current == Some(index) {
                format!("{kind} {DIFF_CURRENT_CLASS}")
            } else {
                String::from(kind)
            };
            if interactive {
                node.attributes
                    .push(("id".into(), format!("{}-line-{index}", self.name).into()));
            }
            node.attributes.push(("class".into(), classes.into()));
            diff.children.push(node);
        }
        diff
    }
}

/// Two read-only lines from the same position in two document revisions.
#[derive(Clone, Debug)]
pub struct EditorDiff {
    name: Cow<'static, str>,
    before: Vec<HtmlText>,
    after: Vec<HtmlText>,
    line: usize,
}

impl EditorDiff {
    /// Define the two revisions. A removed or added line can have a blank peer.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        before: impl IntoIterator<Item = impl Into<HtmlText>>,
        after: impl IntoIterator<Item = impl Into<HtmlText>>,
    ) -> Self {
        Self {
            name: name.into(),
            before: before.into_iter().map(Into::into).collect(),
            after: after.into_iter().map(Into::into).collect(),
            line: 0,
        }
    }

    /// Reveal the corresponding lines when either revision has a line at the index.
    pub fn reveal(&mut self, index: usize) -> bool {
        if index >= self.before.len().max(self.after.len()) || index == self.line {
            return false;
        }
        self.line = index;
        true
    }

    /// Move to the next pair of lines.
    pub const NEXT: &'static str = "next";

    /// Move to the previous pair of lines.
    pub const PREVIOUS: &'static str = "previous";

    /// Apply one named revision navigation request.
    pub fn navigate(&mut self, direction: &str) -> bool {
        let target = match direction {
            Self::NEXT => self.line.checked_add(1),
            Self::PREVIOUS => self.line.checked_sub(1),
            _ => None,
        };
        target.is_some_and(|line| self.reveal(line))
    }

    /// Render aligned revisions and named controls for their shared line position.
    #[must_use]
    pub fn render_navigation(
        &self,
        previous: impl Into<HtmlText>,
        next: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Html {
        let action = action.into();
        let mut group = named("Stack", format!("{}-navigation", self.name), None);
        group.children.extend([
            self.render(),
            Button::new(format!("{}-previous", self.name), previous, action.clone())
                .with_value(Self::PREVIOUS)
                .render(self.line > 0),
            Button::new(format!("{}-next", self.name), next, action)
                .with_value(Self::NEXT)
                .render(self.line + 1 < self.before.len().max(self.after.len())),
        ]);
        group
    }

    /// Render aligned read-only lines in one named viewport.
    ///
    /// Keep the line names stable when the caller changes the line-number gutter.
    #[must_use]
    pub fn render_scroll(&self, show_line_numbers: bool) -> Html {
        self.render_scroll_rows(show_line_numbers, false)
    }

    /// Render named column headings above one viewport for both revisions.
    #[must_use]
    pub fn render_labeled_scroll(
        &self,
        show_line_numbers: bool,
        original: impl Into<HtmlText>,
        modified: impl Into<HtmlText>,
    ) -> Html {
        let mut heading = named("Stack", format!("{}-heading", self.name), None);
        heading.attributes.extend([
            ("axis".into(), "horizontal".into()),
            ("class".into(), "editor-diff-row editor-diff-heading".into()),
        ]);
        heading.children.extend([
            Self::revision_cell(format!("{}-heading-gutter", self.name), "".into()),
            Self::revision_cell(format!("{}-original-heading", self.name), original.into()),
            Self::revision_cell(format!("{}-modified-heading", self.name), modified.into()),
        ]);
        Self::style_columns(&mut heading);
        let mut comparison = named("Stack", format!("{}-comparison", self.name), None);
        comparison
            .attributes
            .push(("class".into(), "editor-diff-comparison".into()));
        comparison
            .children
            .extend([heading, self.render_scroll_rows(show_line_numbers, true)]);
        comparison
    }

    fn render_scroll_rows(&self, show_line_numbers: bool, labeled: bool) -> Html {
        let rows = (0..self.before.len().max(self.after.len())).map(|index| {
            let mut row = named("Stack", format!("{}-row-{index}", self.name), None);
            row.attributes.push(("axis".into(), "horizontal".into()));
            if labeled {
                let number = if show_line_numbers {
                    (index + 1).to_string().into()
                } else {
                    "".into()
                };
                row.children.push(Self::revision_cell(
                    format!("{}-line-number-{index}", self.name),
                    number,
                ));
            } else if show_line_numbers {
                row.children.push(text((index + 1).to_string().into()));
            }
            for (suffix, lines) in [("before", &self.before), ("after", &self.after)] {
                row.children.push(Self::revision_cell(
                    format!("{}-{suffix}-{index}", self.name),
                    lines.get(index).cloned().unwrap_or_else(|| "".into()),
                ));
            }
            if labeled {
                row.attributes
                    .push(("class".into(), "editor-diff-row".into()));
                Self::style_columns(&mut row);
            }
            row
        });
        let mut viewport = scroll_rows(self.name.clone(), rows);
        if let Some((_, classes)) = viewport
            .attributes
            .iter_mut()
            .find(|(name, _)| name.name() == Some("class"))
        {
            let layout = if labeled { " editor-diff-viewport" } else { "" };
            *classes = format!("{} {SELECTABLE_DOCUMENT_CLASS}{layout}", classes.as_ref()).into();
        }
        viewport
    }

    fn revision_cell(name: String, label: HtmlText) -> Html {
        let mut cell = text(label);
        cell.attributes.push(("id".into(), name.into()));
        cell
    }

    fn style_columns(row: &mut Html) {
        let content = core::mem::take(&mut row.children);
        row.children.extend(
            content
                .into_iter()
                .zip([
                    "editor-diff-gutter",
                    "editor-diff-cell editor-diff-original",
                    "editor-diff-cell editor-diff-modified",
                ])
                .map(|(child, class)| {
                    let mut column = Html::view_element(
                        "Stack",
                        alloc::vec![("class".into(), class.into())],
                        false,
                    );
                    column.children.push(child);
                    column
                }),
        );
    }

    /// Render the two read-only lines at the shared document position.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut group = named("Stack", self.name.clone(), None);
        group.attributes.push(("axis".into(), "horizontal".into()));
        let pane = |suffix, lines: &[HtmlText]| {
            let mut line = text(lines.get(self.line).cloned().unwrap_or_else(|| "".into()));
            line.attributes.extend([
                ("id".into(), format!("{}-{suffix}", self.name).into()),
                ("enabled".into(), "false".into()),
            ]);
            line
        };
        group
            .children
            .extend([pane("before", &self.before), pane("after", &self.after)]);
        group
    }
}

/// Marks a named textarea that keeps document selection and history.
pub const EDITOR_CLASS: &str = "document-editor";

/// A named editable document and its current text.
#[derive(Clone, Debug)]
pub struct Editor {
    name: Cow<'static, str>,
    label: HtmlText,
    content: String,
    submit: Cow<'static, str>,
    read_only: bool,
}

impl Editor {
    /// Define the field's name, accessible label, initial content, and submit action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        content: impl Into<String>,
        submit: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            content: content.into(),
            submit: submit.into(),
            read_only: false,
        }
    }

    /// Apply a text edit if the range is valid UTF-8 and edits are allowed.
    pub fn replace(&mut self, range: Range<usize>, text: &str) -> bool {
        if self.read_only
            || self
                .content
                .get(range.clone())
                .is_none_or(|current| current == text)
        {
            return false;
        }
        self.content.replace_range(range, text);
        true
    }

    /// Allow or prevent further edits and submissions.
    pub const fn set_read_only(&mut self, read_only: bool) {
        self.read_only = read_only;
    }

    /// Render the current document value with its available actions.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut editor = Textarea::new(self.name.clone(), self.label.clone())
            .with_submit(self.submit.clone())
            .render(self.content.clone(), !self.read_only);
        editor
            .attributes
            .push(("class".into(), EDITOR_CLASS.into()));
        editor
    }

    /// Send each edit to the document. Enter adds a line break.
    #[must_use]
    pub fn render_live(&self, change: impl Into<Cow<'static, str>>, classes: &str) -> Html {
        let mut editor = TextInput::new(self.name.clone(), self.label.clone())
            .with_change(change)
            .render_as("Textarea", self.content.clone(), true);
        let lock = if self.read_only {
            crate::shared::input_format::READ_ONLY
        } else {
            ""
        };
        editor.attributes.push((
            "class".into(),
            format!("{EDITOR_CLASS} {classes} {lock}").into(),
        ));
        editor
    }
}

/// A named message with separate content and action parts.
#[derive(Clone, Debug)]
pub struct Message {
    name: Cow<'static, str>,
    sender: HtmlText,
    bubbles: Vec<Html>,
    actions: Vec<Html>,
}

impl Message {
    /// Define the message key and sender.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, sender: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            sender: sender.into(),
            bubbles: Vec::new(),
            actions: Vec::new(),
        }
    }

    /// Add a bubble in message reading order.
    #[must_use]
    pub fn with_bubble(mut self, bubble: Html) -> Self {
        self.bubbles.push(bubble);
        self
    }

    /// Add a named action to this message.
    #[must_use]
    pub fn with_action(mut self, action: Html) -> Self {
        self.actions.push(action);
        self
    }

    /// Render the sender, message parts, and commands in reading order.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut group = named("Stack", self.name.clone(), Some(self.sender.clone()));
        group.children.push(text(self.sender.clone()));
        group.children.extend(self.bubbles.iter().cloned());
        group.children.extend(self.actions.iter().cloned());
        group
    }
}

/// A named conversation that keeps reading and streaming state by message key.
#[derive(Clone, Debug)]
pub struct MessageScroller {
    name: Cow<'static, str>,
    messages: Vec<(String, String)>,
    reading: Option<String>,
}

impl MessageScroller {
    /// Create the conversation in chronological order.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        messages: impl IntoIterator<Item = (impl Into<String>, String)>,
    ) -> Self {
        let mut result = Self {
            name: name.into(),
            messages: Vec::new(),
            reading: None,
        };
        for (key, message) in messages {
            let key = key.into();
            if !result.contains(&key) {
                result.messages.push((key, message));
            }
        }
        result
    }

    /// Record the stable key of the message in the current reading position.
    pub fn reading(&mut self, key: &str) -> bool {
        if self.reading.as_deref() == Some(key) || !self.contains(key) {
            return false;
        }
        self.reading = Some(String::from(key));
        true
    }

    /// Return the message key in the current reading position.
    #[must_use]
    pub fn reading_key(&self) -> Option<&str> {
        self.reading.as_deref()
    }

    /// Add one older message. An existing message keeps its identity and content.
    pub fn prepend(&mut self, key: impl Into<String>, content: impl Into<String>) -> bool {
        let key = key.into();
        if self.contains(&key) {
            return false;
        }
        self.messages.insert(0, (key, content.into()));
        true
    }

    /// Extend a streaming response in its current row.
    pub fn append_chunk(&mut self, key: &str, chunk: &str) -> bool {
        let Some((_, message)) = self
            .messages
            .iter_mut()
            .find(|(existing, _)| existing == key)
        else {
            return false;
        };
        if chunk.is_empty() {
            return false;
        }
        message.push_str(chunk);
        true
    }

    /// Render one ordered row per message key inside a desktop scroll region.
    #[must_use]
    pub fn render(&self) -> Html {
        scroll_rows(
            self.name.clone(),
            self.messages.iter().map(|(key, content)| {
                let mut node = text(content.clone().into());
                node.attributes.push(("id".into(), key.clone().into()));
                node
            }),
        )
    }

    fn contains(&self, key: &str) -> bool {
        self.messages.iter().any(|(existing, _)| existing == key)
    }
}

//! Reusable `DiffView` component composing toolbar, collapsible files, hunks, and review actions.

use alloc::{
    borrow::{Cow, ToOwned},
    format,
    string::String,
    vec,
    vec::Vec,
};
use core::ops::Range;

use foundation_ui_traits::{Html, HtmlText};

use super::{
    dom::{
        filler, sized_icon, spacer, stack, text_node, DiffActionConfig, DiffLineIdOverride,
        DiffWarning,
    },
    options::{DiffHunkSeparator, DiffViewState},
    toolbar::{DiffCustomSubmenu, DiffToolbar, DiffToolbarLabels},
    File, Hunk, Side,
};
use crate::components::{
    collections::{Scrollbar, ScrollbarAxis},
    messages::{Clipboard, SELECTABLE_DOCUMENT_CLASS},
    navigation::{Separator, SeparatorAxis},
};

/// Reusable interactive patch viewer supporting unified and split modes, search, folding, and review notes.
#[derive(Clone, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "DiffView exposes independent feature toggles for toolbar, file status, comments, actions bar, and horizontal scroll"
)]
pub struct DiffView {
    id: Cow<'static, str>,
    pub(super) actions: DiffActionConfig,
    toolbar: Option<DiffToolbar>,
    header: Option<Html>,
    footer: Option<Html>,
    show_file_status: bool,
    pub(super) comments_enabled: bool,
    show_actions_bar: bool,
    add_comment_command: Cow<'static, str>,
    horizontal_scroll: bool,
    mobile: bool,
    frame_height: Cow<'static, str>,
    pub(super) default_author: HtmlText,
    pub(super) current_branch_label: HtmlText,
    pub(super) incoming_branch_label: HtmlText,
    warnings: Vec<DiffWarning>,
    line_id_overrides: Vec<DiffLineIdOverride>,
}

impl DiffView {
    /// Create a `DiffView` with a root element identifier and action configuration.
    #[must_use]
    pub fn new(id: impl Into<Cow<'static, str>>, actions: DiffActionConfig) -> Self {
        let toolbar = DiffToolbar::new(actions.clone());
        Self {
            id: id.into(),
            actions,
            toolbar: Some(toolbar),
            header: None,
            footer: None,
            show_file_status: true,
            comments_enabled: true,
            show_actions_bar: false,
            add_comment_command: Cow::Borrowed("add-comment-21"),
            horizontal_scroll: false,
            mobile: false,
            frame_height: Cow::Borrowed("512"),
            default_author: "Alex".into(),
            current_branch_label: "HEAD".into(),
            incoming_branch_label: "incoming".into(),
            warnings: Vec::new(),
            line_id_overrides: Vec::new(),
        }
    }

    /// Replace the default toolbar with a customized [`DiffToolbar`].
    #[must_use]
    pub fn with_toolbar(mut self, toolbar: DiffToolbar) -> Self {
        self.toolbar = Some(toolbar);
        self
    }

    /// Omit the built-in toolbar row.
    #[must_use]
    pub fn without_toolbar(mut self) -> Self {
        self.toolbar = None;
        self
    }

    /// Override labels on the built-in toolbar.
    #[must_use]
    pub fn with_toolbar_labels(mut self, labels: DiffToolbarLabels) -> Self {
        if let Some(toolbar) = self.toolbar.take() {
            self.toolbar = Some(toolbar.with_labels(labels));
        }
        self
    }

    /// Attach a custom leading submenu to the built-in toolbar Options popover.
    #[must_use]
    pub fn with_custom_submenu(mut self, submenu: DiffCustomSubmenu) -> Self {
        if let Some(toolbar) = self.toolbar.take() {
            self.toolbar = Some(toolbar.with_custom_submenu(submenu));
        }
        self
    }

    /// Place an optional heading node between the toolbar and the patch frame.
    #[must_use]
    pub fn with_header(mut self, header: Html) -> Self {
        self.header = Some(header);
        self
    }

    /// Append an optional trailing node after the actions bar and warning toast.
    #[must_use]
    pub fn with_footer(mut self, footer: Html) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Control whether non-empty file status badges appear in file headers.
    #[must_use]
    pub const fn with_show_file_status(mut self, show: bool) -> Self {
        self.show_file_status = show;
        self
    }

    /// Enable or disable per-line hover comment buttons.
    #[must_use]
    pub const fn with_comments_enabled(mut self, enabled: bool) -> Self {
        self.comments_enabled = enabled;
        self
    }

    /// Show or hide the bottom actions bar (add comment, select all, copy selected source).
    #[must_use]
    pub const fn with_show_actions_bar(mut self, show: bool) -> Self {
        self.show_actions_bar = show;
        self
    }

    /// Override the command suffix for the actions bar "Add comment" button.
    #[must_use]
    pub fn with_add_comment_command(mut self, command: impl Into<Cow<'static, str>>) -> Self {
        self.add_comment_command = command.into();
        self
    }

    /// Enable horizontal scrolling on the patch viewport when line wrapping is off.
    #[must_use]
    pub const fn with_horizontal_scroll(mut self, enabled: bool) -> Self {
        self.horizontal_scroll = enabled;
        self
    }

    /// Adapt diff mode default and toolbar wrapping for compact mobile viewports.
    #[must_use]
    pub const fn with_mobile(mut self, mobile: bool) -> Self {
        self.mobile = mobile;
        self
    }

    /// Override the patch frame height in logical pixels (defaults to `"512"`).
    #[must_use]
    pub fn with_frame_height(mut self, height: impl Into<Cow<'static, str>>) -> Self {
        self.frame_height = height.into();
        self
    }

    /// Override the author name displayed on review comment cards.
    #[must_use]
    pub fn with_default_author(mut self, author: impl Into<HtmlText>) -> Self {
        self.default_author = author.into();
        self
    }

    /// Override the current and incoming branch labels displayed on merge conflict bars.
    #[must_use]
    pub fn with_conflict_labels(
        mut self,
        current: impl Into<HtmlText>,
        incoming: impl Into<HtmlText>,
    ) -> Self {
        self.current_branch_label = current.into();
        self.incoming_branch_label = incoming.into();
        self
    }

    /// Attach a warning marker to a specific file, side, and line number.
    #[must_use]
    pub fn with_warning(mut self, warning: DiffWarning) -> Self {
        self.warnings.push(warning);
        self
    }

    /// Override the rendered element identifier for a specific row and side.
    #[must_use]
    pub fn with_line_id_override(
        mut self,
        file: usize,
        hunk: usize,
        row: usize,
        side: Side,
        id: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.line_id_overrides.push(DiffLineIdOverride {
            file,
            hunk,
            row,
            side,
            id: id.into(),
        });
        self
    }

    pub(super) fn warning_at(&self, file: usize, side: Side, line: usize) -> Option<&DiffWarning> {
        self.warnings
            .iter()
            .find(|w| w.file == file && w.side == side && w.line == line)
    }

    pub(super) fn line_id_override(
        &self,
        file: usize,
        hunk: usize,
        row: usize,
        side: Option<Side>,
    ) -> Option<&str> {
        let side = side?;
        self.line_id_overrides
            .iter()
            .find(|o| o.file == file && o.hunk == hunk && o.row == row && o.side == side)
            .map(|o| o.id.as_ref())
    }

    pub(super) const fn effective_split(&self, state: &DiffViewState) -> bool {
        if self.mobile && !state.is_mode_explicit() {
            false
        } else {
            state.doc.split
        }
    }

    /// Render the complete `DiffView` tree for `state`.
    #[must_use]
    pub fn render(&self, state: &DiffViewState) -> Html {
        let mut children = Vec::new();
        if let Some(toolbar) = &self.toolbar {
            children.push(toolbar.render_for_layout(
                state,
                self.effective_split(state),
                self.mobile,
            ));
            if self.header.is_some() {
                children.push(spacer(None, Some("15")));
            } else {
                children.push(spacer(None, Some("12")));
            }
        }
        if let Some(header) = &self.header {
            children.push(header.clone());
            children.push(spacer(None, Some("12")));
        }
        children.push(self.render_patch(state));
        if self.show_actions_bar {
            children.push(self.render_actions_bar(state));
        }
        if let Some(message) = &state.warning_notice {
            children.push(stack(
                [
                    ("id", self.actions.id("warning-toast").into()),
                    ("class", "att-toast".into()),
                ],
                vec![text_node(
                    Some(self.actions.id("warning-toast-text")),
                    None,
                    message.clone(),
                )],
            ));
        }
        if let Some(footer) = &self.footer {
            children.push(footer.clone());
        }
        stack(
            [
                ("id", self.id.clone().into()),
                ("class", "example-block".into()),
                ("spacing", "0".into()),
            ],
            children,
        )
    }

    fn render_patch(&self, state: &DiffViewState) -> Html {
        let mut files = Vec::new();
        for (file_idx, file) in state.doc.files.iter().enumerate() {
            files.push(self.render_file(state, file_idx, file));
        }
        let body = stack(
            [
                ("id", self.actions.id("document").into()),
                ("class", SELECTABLE_DOCUMENT_CLASS.into()),
                ("width", "100%".into()),
                ("spacing", "0".into()),
            ],
            files,
        );
        let axis = if self.horizontal_scroll && !state.options.wrap_long_lines {
            ScrollbarAxis::Both
        } else {
            ScrollbarAxis::Vertical
        };
        let scroll_id = self.actions.id("scroll");
        let scroll = Scrollbar::new(&scroll_id, 100, 24)
            .with_axis(axis)
            .render(body);
        stack(
            [
                ("id", self.actions.id("frame").into()),
                ("class", "kit-menu-popup diff-frame-surface".into()),
                ("width", "100%".into()),
                ("height", self.frame_height.clone().into()),
                ("padding", "0".into()),
                ("spacing", "0".into()),
            ],
            vec![scroll],
        )
    }

    fn render_file(&self, state: &DiffViewState, file_idx: usize, file: &File) -> Html {
        let open = state.doc.open(file);
        let mut file_children = vec![self.render_file_header(file_idx, file, open)];
        if open {
            file_children.extend(self.render_file_body(state, file_idx, file));
        }

        stack(
            [
                ("id", self.actions.id(&format!("file-{file_idx}")).into()),
                ("width", "100%".into()),
                ("spacing", "0".into()),
            ],
            file_children,
        )
    }

    fn render_file_header(&self, file_idx: usize, file: &File, open: bool) -> Html {
        let arrow = if open {
            self.actions.icon_path("chevron-down.svg")
        } else {
            self.actions.icon_path("chevron-right.svg")
        };
        let icon = sized_icon(
            self.actions.id(&format!("file-{file_idx}-chevron")),
            "",
            "icon-tint kit-menu-ink",
            arrow,
            "14",
        );
        let toggle = self
            .actions
            .button(
                &format!("file-{file_idx}-toggle"),
                format!("Collapse {}", file.path),
            )
            .with_utility_classes("co-action co-square button-inline-medium")
            .render_with_content(icon, true);

        let (added, removed) = file.totals();
        let show_totals = !file.hunks.is_empty() && (added > 0 || removed > 0);
        let mut header_children = vec![
            toggle,
            text_node(
                Some(self.actions.id(&format!("file-{file_idx}-path"))),
                Some("kit-alert-heading".into()),
                file.path.clone(),
            ),
        ];
        if !file.status.is_empty() && self.show_file_status {
            header_children.push(text_node(
                Some(self.actions.id(&format!("file-{file_idx}-status"))),
                Some("kit-menu-muted kit-menu-small".into()),
                file.status.clone(),
            ));
        }
        header_children.push(filler());
        if show_totals {
            header_children.push(stack(
                [
                    ("axis", "horizontal".into()),
                    ("spacing", "6".into()),
                    ("align", "center".into()),
                ],
                vec![
                    text_node(
                        Some(self.actions.id(&format!("file-{file_idx}-added"))),
                        Some("kit-menu-muted kit-menu-small".into()),
                        format!("+{added}"),
                    ),
                    text_node(
                        Some(self.actions.id(&format!("file-{file_idx}-removed"))),
                        Some("kit-menu-muted kit-menu-small".into()),
                        format!("−{removed}"),
                    ),
                    spacer(Some("8"), None),
                ],
            ));
        }

        stack(
            [
                (
                    "id",
                    self.actions.id(&format!("file-{file_idx}-header")).into(),
                ),
                (
                    "class",
                    "color-fill-fafafaFF-202020FF description-bottom".into(),
                ),
                ("axis", "horizontal".into()),
                ("align", "center".into()),
                ("spacing", "8".into()),
                ("padding", "4".into()),
                ("height", "32".into()),
                ("width", "100%".into()),
            ],
            header_children,
        )
    }

    fn render_file_body(&self, state: &DiffViewState, file_idx: usize, file: &File) -> Vec<Html> {
        let mut body = Vec::new();
        if file.hunks.is_empty() {
            for (m, meta) in file.metadata.iter().enumerate() {
                body.push(stack(
                    [("padding", "6".into()), ("width", "100%".into())],
                    vec![text_node(
                        Some(self.actions.id(&format!("file-{file_idx}-meta-{m}"))),
                        Some("kit-menu-muted kit-menu-small".into()),
                        meta.clone(),
                    )],
                ));
            }
            body.push(stack(
                [("padding", "8".into()), ("width", "100%".into())],
                vec![text_node(
                    Some(self.actions.id(&format!("file-{file_idx}-no-changes"))),
                    Some("kit-menu-muted".into()),
                    "No text changes in this patch",
                )],
            ));
            return body;
        }
        for (hunk_idx, hunk) in file.hunks.iter().enumerate() {
            body.extend(self.render_hunk(state, file_idx, file, hunk_idx, hunk));
        }
        if file.missing_newline.is_some() {
            body.push(stack(
                [("padding", "6".into()), ("width", "100%".into())],
                vec![text_node(
                    Some(self.actions.id(&format!("file-{file_idx}-missing-newline"))),
                    Some("kit-menu-muted kit-menu-small".into()),
                    "No newline at end of file",
                )],
            ));
        }
        body
    }

    fn render_hunk(
        &self,
        state: &DiffViewState,
        file_idx: usize,
        file: &File,
        hunk_idx: usize,
        hunk: &Hunk,
    ) -> Vec<Html> {
        let mut out = Vec::new();
        let numbered: Vec<_> = hunk.numbered().collect();
        let ranges = state.doc.visible(file_idx, hunk_idx);
        let mut cursor = 0usize;

        for (seg_idx, range) in ranges.iter().enumerate() {
            if seg_idx == 0 && range.start == 0 {
                let hidden_before = if hunk_idx == 0 {
                    hunk.old.saturating_sub(1)
                } else {
                    let prev = &file.hunks[hunk_idx - 1];
                    let prev_old_count = prev
                        .rows
                        .iter()
                        .filter(|p| p.source(Side::Old).is_some())
                        .count();
                    hunk.old.saturating_sub(prev.old + prev_old_count)
                };
                if !hunk.header.is_empty() || hidden_before > 0 {
                    out.push(self.render_hunk_separator(
                        state,
                        file_idx,
                        hunk_idx,
                        seg_idx,
                        &hunk.header,
                        hidden_before,
                    ));
                }
            } else if range.start > cursor {
                let gap = cursor..range.start;
                out.push(self.render_fold_gap(
                    state,
                    file_idx,
                    hunk_idx,
                    seg_idx,
                    gap,
                    cursor == 0,
                    false,
                    &hunk.header,
                ));
            }
            cursor = range.end;
            out.extend(self.render_rows(state, file_idx, hunk_idx, &numbered, range.clone()));
        }
        if cursor < numbered.len() {
            let gap = cursor..numbered.len();
            out.push(self.render_fold_gap(
                state,
                file_idx,
                hunk_idx,
                ranges.len(),
                gap,
                false,
                true,
                &hunk.header,
            ));
        }
        out
    }

    fn render_hunk_separator(
        &self,
        state: &DiffViewState,
        file_idx: usize,
        hunk_idx: usize,
        seg_idx: usize,
        header: &str,
        hidden_count: usize,
    ) -> Html {
        let id = self
            .actions
            .id(&format!("sep-{file_idx}-{hunk_idx}-{seg_idx}"));
        match state.options.separator {
            DiffHunkSeparator::HunkHeader => stack(
                [
                    ("id", format!("{id}-row").into()),
                    ("class", "color-fill-fafafaFF-202020FF".into()),
                    ("padding", "2".into()),
                    ("height", "24".into()),
                    ("width", "100%".into()),
                ],
                vec![text_node(
                    Some(id),
                    Some("kit-menu-muted kit-menu-small".into()),
                    header.to_owned(),
                )],
            ),
            DiffHunkSeparator::HiddenLineCount => stack(
                [
                    ("id", format!("{id}-row").into()),
                    ("class", "color-fill-fafafaFF-202020FF".into()),
                    ("padding", "2".into()),
                    ("height", "24".into()),
                    ("width", "100%".into()),
                ],
                vec![text_node(
                    Some(id),
                    Some("kit-menu-muted kit-menu-small".into()),
                    format!("{hidden_count} lines not in patch"),
                )],
            ),
            DiffHunkSeparator::Divider => Separator::new(id, SeparatorAxis::Horizontal, false)
                .with_utility_classes("kit-menu-rule")
                .render(None),
            DiffHunkSeparator::None => stack([("id", id.into())], Vec::new()),
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "Fold rendering needs state, file, hunk, gap bounds, edge flags, and hunk header"
    )]
    fn render_fold_gap(
        &self,
        state: &DiffViewState,
        file_idx: usize,
        hunk_idx: usize,
        seg_idx: usize,
        gap: Range<usize>,
        at_start: bool,
        at_end: bool,
        header: &str,
    ) -> Html {
        let count = gap.len();
        let step = state.options.fold_step.max(1);
        let id = self
            .actions
            .id(&format!("fold-{file_idx}-{hunk_idx}-{seg_idx}"));
        let mut children = Vec::new();
        if !at_start {
            let down_end = (gap.start + step).min(gap.end);
            children.push(
                self.actions
                    .button(
                        &format!("fold-{file_idx}-{hunk_idx}-{}-{down_end}", gap.start),
                        "Expand down",
                    )
                    .with_utility_classes("kit-menu-button toolbar-item-xsmall")
                    .render(true),
            );
        }
        if !at_start && !at_end && count > step {
            let icon = sized_icon(
                format!("{id}-all-icon"),
                "",
                "icon-tint kit-menu-ink",
                self.actions.icon_path("chevrons-up-down.svg"),
                "14",
            );
            children.push(
                self.actions
                    .button(
                        &format!("fold-{file_idx}-{hunk_idx}-{}-{}", gap.start, gap.end),
                        "Expand all hidden",
                    )
                    .with_utility_classes("kit-menu-button toolbar-item-xsmall")
                    .render_with_content(icon, true),
            );
        }
        if !at_end {
            let up_start = gap.end.saturating_sub(step).max(gap.start);
            children.push(
                self.actions
                    .button(
                        &format!("fold-{file_idx}-{hunk_idx}-{up_start}-{}", gap.end),
                        "Expand up",
                    )
                    .with_utility_classes("kit-menu-button toolbar-item-xsmall")
                    .render(true),
            );
        }
        let text = match state.options.separator {
            DiffHunkSeparator::HunkHeader if !header.is_empty() => header.to_owned(),
            DiffHunkSeparator::Divider | DiffHunkSeparator::None => String::new(),
            _ => format!("{count} lines not in patch"),
        };
        children.push(text_node(
            None,
            Some("kit-menu-muted kit-menu-small".into()),
            text,
        ));
        stack(
            [
                ("id", id.into()),
                ("class", "color-fill-f5f5f5FF-262626FF".into()),
                ("axis", "horizontal".into()),
                ("align", "center".into()),
                ("spacing", "8".into()),
                ("padding", "4".into()),
                ("width", "100%".into()),
            ],
            children,
        )
    }

    fn render_actions_bar(&self, state: &DiffViewState) -> Html {
        let add_comment = self
            .actions
            .button(self.add_comment_command.as_ref(), "Add comment")
            .with_utility_classes("kit-menu-button toolbar-item-xsmall")
            .render(true);
        let select_all = self
            .actions
            .button("select-all", "Select all")
            .with_utility_classes("kit-menu-button toolbar-item-xsmall")
            .render(true);
        let selected = state.doc.selected_text().unwrap_or_default();
        let copy = Clipboard::new(
            self.actions.id("copy"),
            "Copy selected source",
            self.actions.field_action.clone(),
        )
        .render(selected);
        stack(
            [
                ("id", self.actions.id("actions-bar").into()),
                ("class", "kit-combo-commands editor-gutter-actions".into()),
                ("axis", "horizontal".into()),
                ("align", "center".into()),
                ("spacing", "8".into()),
                ("width", "100%".into()),
            ],
            vec![add_comment, select_all, copy],
        )
    }
}

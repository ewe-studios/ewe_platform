//! Row, conflict block, source highlight, and review comment renderers for [`super::DiffView`].

use alloc::{
    borrow::ToOwned,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::ops::Range;

use foundation_ui_traits::Html;

use super::{
    dom::{filler, sized_icon, spacer, stack, text_node, DiffWarning},
    options::{DiffChangeIndicator, DiffCommentComposer, DiffViewState},
    view::DiffView,
    Choice, Document, Pair, Position, Side,
};
use crate::components::{messages::DIFF_CURRENT_CLASS, Textarea};

impl DiffView {
    pub(super) fn render_rows(
        &self,
        state: &DiffViewState,
        file_idx: usize,
        hunk_idx: usize,
        numbered: &[(Option<usize>, Option<usize>, &Pair)],
        range: Range<usize>,
    ) -> Vec<Html> {
        let mut out = Vec::new();
        let mut conflict_rendered = false;

        for row_idx in range {
            let (old_num, new_num, pair) = numbered[row_idx];
            if matches!(pair, Pair::Conflict(_, _)) {
                if !conflict_rendered {
                    conflict_rendered = true;
                    out.extend(self.render_conflict_block(state, numbered));
                }
                continue;
            }
            out.extend(
                self.render_pair_row(state, file_idx, hunk_idx, row_idx, old_num, new_num, pair),
            );
        }
        out
    }

    #[allow(clippy::too_many_lines)]
    #[expect(
        clippy::too_many_arguments,
        reason = "Pair row rendering needs state, file, hunk, row indices, line numbers, and pair data"
    )]
    fn render_pair_row(
        &self,
        state: &DiffViewState,
        file_idx: usize,
        hunk_idx: usize,
        row_idx: usize,
        old_num: Option<usize>,
        new_num: Option<usize>,
        pair: &Pair,
    ) -> Vec<Html> {
        let mut out = Vec::new();
        let (left, right, inline) = match pair {
            Pair::Same(line) => (
                Some((None, line.as_str())),
                Some((None, line.as_str())),
                (None, None),
            ),
            Pair::Removed(line) => (Some((Some(Side::Old), line.as_str())), None, (None, None)),
            Pair::Added(line) => (None, Some((Some(Side::New), line.as_str())), (None, None)),
            Pair::Edit(old, new) => {
                let (old_hi, new_hi) = state.inline_ranges(old, new);
                (
                    Some((Some(Side::Old), old.as_str())),
                    Some((Some(Side::New), new.as_str())),
                    (old_hi, new_hi),
                )
            }
            Pair::Conflict(_, _) => return out,
        };
        if self.effective_split(state) {
            out.push(self.render_split_pair(
                state, file_idx, hunk_idx, row_idx, old_num, new_num, left, right, inline,
            ));
            if let Some(line) = old_num {
                out.extend(self.render_notes(state, file_idx, Side::Old, line));
            }
            if let Some(line) = new_num {
                out.extend(self.render_notes(state, file_idx, Side::New, line));
            }
        } else {
            match pair {
                Pair::Same(line) => {
                    out.push(self.render_single_row(
                        state, file_idx, hunk_idx, row_idx, old_num, new_num, None, line, None,
                    ));
                    if let Some(line) = old_num {
                        out.extend(self.render_notes(state, file_idx, Side::Old, line));
                    }
                    if let Some(line) = new_num {
                        out.extend(self.render_notes(state, file_idx, Side::New, line));
                    }
                }
                Pair::Removed(line) => {
                    out.push(self.render_single_row(
                        state,
                        file_idx,
                        hunk_idx,
                        row_idx,
                        old_num,
                        None,
                        Some(Side::Old),
                        line,
                        None,
                    ));
                    if let Some(line) = old_num {
                        out.extend(self.render_notes(state, file_idx, Side::Old, line));
                    }
                }
                Pair::Added(line) => {
                    out.push(self.render_single_row(
                        state,
                        file_idx,
                        hunk_idx,
                        row_idx,
                        None,
                        new_num,
                        Some(Side::New),
                        line,
                        None,
                    ));
                    if let Some(line) = new_num {
                        out.extend(self.render_notes(state, file_idx, Side::New, line));
                    }
                }
                Pair::Edit(old, new) => {
                    out.push(self.render_single_row(
                        state,
                        file_idx,
                        hunk_idx,
                        row_idx,
                        old_num,
                        None,
                        Some(Side::Old),
                        old,
                        inline.0,
                    ));
                    if let Some(line) = old_num {
                        out.extend(self.render_notes(state, file_idx, Side::Old, line));
                    }
                    out.push(self.render_single_row(
                        state,
                        file_idx,
                        hunk_idx,
                        row_idx,
                        None,
                        new_num,
                        Some(Side::New),
                        new,
                        inline.1,
                    ));
                    if let Some(line) = new_num {
                        out.extend(self.render_notes(state, file_idx, Side::New, line));
                    }
                }
                Pair::Conflict(_, _) => {}
            }
        }
        out
    }

    fn render_conflict_block(
        &self,
        state: &DiffViewState,
        numbered: &[(Option<usize>, Option<usize>, &Pair)],
    ) -> Vec<Html> {
        let conflicts: Vec<_> = numbered
            .iter()
            .filter_map(|(_, _, pair)| match pair {
                Pair::Conflict(a, b) => Some((a.as_str(), b.as_str(), *pair)),
                _ => None,
            })
            .collect();
        if state.doc.choice == Choice::Unresolved {
            self.render_unresolved_conflict(&conflicts)
        } else {
            self.render_resolved_conflict(state, &conflicts)
        }
    }

    fn render_unresolved_conflict(&self, conflicts: &[(&str, &str, &Pair)]) -> Vec<Html> {
        let mut out = Vec::new();
        let accept_cur = self
            .actions
            .button("conflict-current", "Accept Current")
            .with_utility_classes("kit-menu-button toolbar-item-xsmall")
            .render(true);
        let accept_inc = self
            .actions
            .button("conflict-incoming", "Accept Incoming")
            .with_utility_classes("kit-menu-button toolbar-item-xsmall")
            .render(true);
        let accept_both = self
            .actions
            .button("conflict-both", "Accept Both")
            .with_utility_classes("kit-menu-button toolbar-item-xsmall")
            .render(true);
        out.push(stack(
            [
                ("id", self.actions.id("conflict-current-bar").into()),
                ("class", "color-fill-e2f7e8FF-1e3a29FF".into()),
                ("axis", "horizontal".into()),
                ("align", "center".into()),
                ("spacing", "8".into()),
                ("padding", "6".into()),
                ("width", "100%".into()),
            ],
            vec![
                text_node(
                    None,
                    Some("kit-alert-heading kit-menu-small".into()),
                    "Current change",
                ),
                text_node(
                    None,
                    Some("kit-menu-muted kit-menu-small".into()),
                    self.current_branch_label.clone(),
                ),
                filler(),
                accept_cur,
                accept_inc,
                accept_both,
            ],
        ));
        for (idx, (cur, _, _)) in conflicts.iter().enumerate() {
            out.push(stack(
                [
                    ("id", self.actions.id(&format!("conflict-cur-{idx}")).into()),
                    ("class", "color-fill-e2f7e8FF-1e3a29FF".into()),
                    ("padding", "4".into()),
                    ("width", "100%".into()),
                ],
                vec![text_node(
                    None,
                    Some("editor-diff-code".into()),
                    (*cur).to_owned(),
                )],
            ));
        }
        out.push(stack(
            [
                ("id", self.actions.id("conflict-incoming-bar").into()),
                ("class", "color-fill-e3ebfaFF-303e56FF".into()),
                ("axis", "horizontal".into()),
                ("align", "center".into()),
                ("spacing", "8".into()),
                ("padding", "6".into()),
                ("width", "100%".into()),
            ],
            vec![
                text_node(
                    None,
                    Some("kit-alert-heading kit-menu-small".into()),
                    "Incoming change",
                ),
                text_node(
                    None,
                    Some("kit-menu-muted kit-menu-small".into()),
                    self.incoming_branch_label.clone(),
                ),
            ],
        ));
        for (idx, (_, inc, _)) in conflicts.iter().enumerate() {
            out.push(stack(
                [
                    ("id", self.actions.id(&format!("conflict-inc-{idx}")).into()),
                    ("class", "color-fill-e3ebfaFF-303e56FF".into()),
                    ("padding", "4".into()),
                    ("width", "100%".into()),
                ],
                vec![text_node(
                    None,
                    Some("editor-diff-code".into()),
                    (*inc).to_owned(),
                )],
            ));
        }
        out
    }

    fn render_resolved_conflict(
        &self,
        state: &DiffViewState,
        conflicts: &[(&str, &str, &Pair)],
    ) -> Vec<Html> {
        let mut out = Vec::new();
        let banner = match state.doc.choice {
            Choice::Current => "Accepted current change",
            Choice::Incoming => "Accepted incoming change",
            Choice::Both => "Accepted both changes",
            Choice::Unresolved => unreachable!(),
        };
        let undo = self
            .actions
            .button("conflict-undo", "Undo")
            .with_utility_classes("kit-menu-button toolbar-item-xsmall")
            .render(true);
        out.push(stack(
            [
                ("id", self.actions.id("conflict-resolved-bar").into()),
                ("class", "color-fill-f5f5f5FF-262626FF".into()),
                ("axis", "horizontal".into()),
                ("align", "center".into()),
                ("spacing", "8".into()),
                ("padding", "6".into()),
                ("width", "100%".into()),
            ],
            vec![
                text_node(
                    Some(self.actions.id("conflict-status")),
                    Some("kit-menu-muted kit-menu-small".into()),
                    banner,
                ),
                filler(),
                undo,
            ],
        ));
        let mut line_no = 0usize;
        let resolved_blocks: Vec<Vec<&str>> = conflicts
            .iter()
            .map(|(_, _, pair)| pair.resolved(state.doc.choice))
            .collect();
        let count = if state.doc.choice == Choice::Both {
            2
        } else {
            1
        };
        for pass in 0..count {
            for block in &resolved_blocks {
                if let Some(line) = block.get(pass) {
                    line_no += 1;
                    out.push(stack(
                        [
                            (
                                "id",
                                self.actions
                                    .id(&format!("conflict-kept-row-{line_no}"))
                                    .into(),
                            ),
                            ("padding", "4".into()),
                            ("width", "100%".into()),
                        ],
                        vec![text_node(
                            Some(self.actions.id(&format!("conflict-kept-{line_no}"))),
                            Some("editor-diff-code".into()),
                            (*line).to_owned(),
                        )],
                    ));
                }
            }
        }
        out
    }

    fn row_code_class(side: Option<Side>, is_current: bool) -> String {
        match side {
            Some(Side::Old) if is_current => format!("diff-line diff-removed {DIFF_CURRENT_CLASS}"),
            Some(Side::Old) => "diff-line diff-removed".to_owned(),
            Some(Side::New) if is_current => format!("diff-line diff-added {DIFF_CURRENT_CLASS}"),
            Some(Side::New) => "diff-line diff-added".to_owned(),
            None => "diff-line diff-context".to_owned(),
        }
    }

    fn row_fill(
        state: &DiffViewState,
        side: Option<Side>,
        is_warning: bool,
        selected: bool,
    ) -> &'static str {
        if selected {
            return "color-fill-e3ebfaFF-303e56FF";
        }
        if !state.options.tint_changed_lines {
            return "color-fill-ffffffFF-171717FF";
        }
        if is_warning {
            return "color-fill-e2e8b8FF-3a3b1eFF";
        }
        match side {
            Some(Side::Old) => "color-fill-fae6e7FF-3f2024FF",
            Some(Side::New) => "color-fill-e2f7e8FF-1e3a29FF",
            None => "color-fill-ffffffFF-171717FF",
        }
    }

    #[allow(clippy::too_many_lines)]
    #[expect(
        clippy::too_many_arguments,
        reason = "Row renderer maps state, file, hunk, line numbers, side, text, and inline emphasis"
    )]
    fn render_single_row(
        &self,
        state: &DiffViewState,
        file_idx: usize,
        hunk_idx: usize,
        row_idx: usize,
        old_num: Option<usize>,
        new_num: Option<usize>,
        side: Option<Side>,
        text: &str,
        inline: Option<Range<usize>>,
    ) -> Html {
        let active_line = new_num.or(old_num).unwrap_or(0);
        let is_current = state.current_change
            == Some(Position {
                file: file_idx,
                line: active_line,
            })
            && side.is_some();

        let warning = side.and_then(|s| self.warning_at(file_idx, s, active_line));
        let is_warning = warning.is_some();

        let hover = if state.options.highlight_hovered_line {
            "hover-group dropdown-ghost"
        } else {
            "hover-group"
        };
        let selected = match side {
            Some(side) => state.is_selected(file_idx, side, active_line),
            None => {
                old_num.is_some_and(|n| state.is_selected(file_idx, Side::Old, n))
                    || new_num.is_some_and(|n| state.is_selected(file_idx, Side::New, n))
            }
        };
        let at_selection_end = match side {
            Some(side) => state.is_selection_end(file_idx, side, active_line),
            None => {
                old_num.is_some_and(|n| state.is_selection_end(file_idx, Side::Old, n))
                    || new_num.is_some_and(|n| state.is_selection_end(file_idx, Side::New, n))
            }
        };
        let sel_bg = Self::row_fill(state, side, is_warning, selected);

        let old_label = old_num.map_or_else(String::new, |n| n.to_string());
        let new_label = new_num.map_or_else(String::new, |n| n.to_string());
        let target_side = match side {
            Some(Side::Old) => "old",
            _ => "new",
        };
        let code_id = self
            .line_id_override(file_idx, hunk_idx, row_idx, side)
            .map_or_else(
                || {
                    self.actions
                        .id(&format!("code-{file_idx}-{target_side}-{active_line}"))
                },
                ToOwned::to_owned,
            );
        if state.uses_compact_unchanged_rows()
            && side.is_none()
            && inline.is_none()
            && !is_current
            && !selected
            && Document::matches(text, &state.query).is_empty()
        {
            let gutter = format!("{old_label:>4} {new_label:>4}");
            return stack(
                [("axis", "horizontal".into()), ("spacing", "4".into())],
                vec![
                    text_node(None, Some("editor-diff-gutter".into()), gutter),
                    text_node(
                        Some(code_id),
                        Some("editor-diff-code".into()),
                        text.to_owned(),
                    ),
                ],
            );
        }
        let old_node = self.single_gutter(
            file_idx,
            "old",
            old_num,
            side != Some(Side::New),
            &old_label,
        );
        let new_node = self.single_gutter(
            file_idx,
            "new",
            new_num,
            side != Some(Side::Old),
            &new_label,
        );

        let warning_slot = warning.map_or_else(
            || spacer(Some("14"), Some("14")),
            |w| self.render_warning_button(w),
        );
        let ind = Self::render_indicator(state, side);
        let code_class = Self::row_code_class(side, is_current);
        let code = Self::render_source_text(state, &code_id, &code_class, text, inline, side);

        let mut children = vec![
            spacer(Some("10"), None),
            old_node,
            spacer(Some("8"), None),
            new_node,
            warning_slot,
            ind,
        ];
        if is_current {
            children.push(stack(
                [
                    ("id", format!("{code_id}-current").into()),
                    ("class", "color-fill-3b82f6FF-60a5faFF".into()),
                    ("width", "2".into()),
                    ("height", "16".into()),
                ],
                Vec::new(),
            ));
        }
        children.push(code);
        if self.comments_enabled && active_line > 0 {
            children.push(self.render_hover_comment_button(
                file_idx,
                target_side,
                active_line,
                at_selection_end,
                "kit-diff-add-unified",
            ));
        }

        let row_id = self.actions.id(&format!(
            "row-{file_idx}-{hunk_idx}-{row_idx}-{target_side}"
        ));
        let row_class = format!("{sel_bg} {hover}");
        let mut row = stack(
            [
                ("id", row_id.into()),
                ("class", row_class.into()),
                ("axis", "horizontal".into()),
                ("align", "center".into()),
                ("spacing", "4".into()),
                ("width", "100%".into()),
            ],
            children,
        );
        if !state.options.wrap_long_lines {
            row.attributes.push(("height".into(), "21".into()));
        }
        row
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "Split row renders both sides with aligned gutters and inline highlights"
    )]
    fn render_split_pair(
        &self,
        state: &DiffViewState,
        file_idx: usize,
        hunk_idx: usize,
        row_idx: usize,
        old_num: Option<usize>,
        new_num: Option<usize>,
        left: Option<(Option<Side>, &str)>,
        right: Option<(Option<Side>, &str)>,
        inline: (Option<Range<usize>>, Option<Range<usize>>),
    ) -> Html {
        let right_side = right.and_then(|(s, _)| s);
        let warning = new_num
            .filter(|_| right_side == Some(Side::New))
            .and_then(|line| self.warning_at(file_idx, Side::New, line));
        let is_warning = warning.is_some();

        let old_selected = old_num.is_some_and(|line| state.is_selected(file_idx, Side::Old, line));
        let new_selected = new_num.is_some_and(|line| state.is_selected(file_idx, Side::New, line));
        let old_bg = Self::row_fill(state, left.and_then(|(s, _)| s), false, old_selected);
        let new_bg = Self::row_fill(state, right_side, is_warning, new_selected);
        let hover = if state.options.highlight_hovered_line {
            "hover-group dropdown-ghost"
        } else {
            "hover-group"
        };

        let (left_mark, left_node) = match left {
            Some((side, text)) => {
                let id = self
                    .line_id_override(file_idx, hunk_idx, row_idx, side)
                    .map_or_else(
                        || {
                            self.actions
                                .id(&format!("code-{file_idx}-old-{}", old_num.unwrap_or(0)))
                        },
                        ToOwned::to_owned,
                    );
                Self::render_split_code(state, file_idx, old_num, side, text, inline.0, &id)
            }
            None => (None, None),
        };
        let (right_mark, right_node) = match right {
            Some((side, text)) => {
                let id = self
                    .actions
                    .id(&format!("code-{file_idx}-new-{}", new_num.unwrap_or(0)));
                Self::render_split_code(state, file_idx, new_num, side, text, inline.1, &id)
            }
            None => (None, None),
        };

        let mut left_children = vec![
            self.split_gutter(file_idx, "old", old_num),
            Self::render_indicator(state, left.and_then(|(s, _)| s)),
        ];
        left_children.extend(left_mark);
        left_children.extend(left_node);
        left_children.extend(self.split_comment_button(state, file_idx, Side::Old, old_num, false));

        let mut right_children = vec![self.split_gutter(file_idx, "new", new_num)];
        right_children.extend(warning.map(|w| self.render_warning_button(w)));
        right_children.push(Self::render_indicator(state, right_side));
        right_children.extend(right_mark);
        right_children.extend(right_node);
        right_children.extend(self.split_comment_button(
            state,
            file_idx,
            Side::New,
            new_num,
            is_warning,
        ));

        let left_pane = self.render_split_pane(
            "left",
            file_idx,
            hunk_idx,
            row_idx,
            old_bg,
            hover,
            left_children,
        );
        let right_pane = self.render_split_pane(
            "right",
            file_idx,
            hunk_idx,
            row_idx,
            new_bg,
            hover,
            right_children,
        );

        let mut row = stack(
            [
                (
                    "id",
                    self.actions
                        .id(&format!("split-{file_idx}-{hunk_idx}-{row_idx}"))
                        .into(),
                ),
                ("axis", "horizontal".into()),
                ("width", "100%".into()),
                ("spacing", "1".into()),
            ],
            vec![left_pane, right_pane],
        );
        if !state.options.wrap_long_lines {
            row.attributes.push(("height".into(), "21".into()));
        }
        row
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "Split pane wraps left or right cell children with row background and hover classes"
    )]
    fn render_split_pane(
        &self,
        side_label: &str,
        file_idx: usize,
        hunk_idx: usize,
        row_idx: usize,
        bg: &str,
        hover: &str,
        children: Vec<Html>,
    ) -> Html {
        stack(
            [
                (
                    "id",
                    self.actions
                        .id(&format!(
                            "split-{side_label}-{file_idx}-{hunk_idx}-{row_idx}"
                        ))
                        .into(),
                ),
                ("class", format!("example-notice-body {bg} {hover}").into()),
                ("axis", "horizontal".into()),
                ("align", "center".into()),
                ("spacing", "4".into()),
            ],
            children,
        )
    }

    fn single_gutter(
        &self,
        file_idx: usize,
        side: &str,
        num: Option<usize>,
        interactive: bool,
        label: &str,
    ) -> Html {
        if let Some(n) = num.filter(|_| interactive) {
            let cmd = format!("select-{file_idx}-{side}-{n}");
            let copy_id = self.actions.id("copy");
            let select_all_id = self.actions.id("select-all");
            self.actions
                .button(&cmd, label.to_owned())
                .with_utility_classes(format!(
                    "co-action button-inline-medium editor-diff-gutter shortcut-mod-c-{copy_id} shortcut-mod-a-{select_all_id}"
                ))
                .render(true)
        } else {
            text_node(None, Some("editor-diff-gutter".into()), label.to_owned())
        }
    }

    fn split_gutter(&self, file_idx: usize, side: &str, num: Option<usize>) -> Html {
        if let Some(n) = num {
            let cmd = format!("select-{file_idx}-{side}-{n}");
            let copy_id = self.actions.id("copy");
            let select_all_id = self.actions.id("select-all");
            self.actions
                .button(&cmd, n.to_string())
                .with_utility_classes(format!(
                    "co-action button-inline-medium editor-diff-gutter shortcut-mod-c-{copy_id} shortcut-mod-a-{select_all_id}"
                ))
                .render(true)
        } else {
            text_node(None, Some("editor-diff-gutter".into()), "")
        }
    }

    fn render_split_code(
        state: &DiffViewState,
        file_idx: usize,
        num: Option<usize>,
        side: Option<Side>,
        text: &str,
        inline: Option<Range<usize>>,
        id: &str,
    ) -> (Option<Html>, Option<Html>) {
        let is_cur = state.current_change
            == Some(Position {
                file: file_idx,
                line: num.unwrap_or(0),
            })
            && side.is_some();
        let class = Self::row_code_class(side, is_cur);
        let mark = is_cur.then(|| {
            stack(
                [
                    ("id", format!("{id}-current").into()),
                    ("class", "color-fill-3b82f6FF-60a5faFF".into()),
                    ("width", "2".into()),
                    ("height", "16".into()),
                ],
                Vec::new(),
            )
        });
        (
            mark,
            Some(Self::render_source_text(
                state, id, &class, text, inline, side,
            )),
        )
    }

    fn split_comment_button(
        &self,
        state: &DiffViewState,
        file_idx: usize,
        side: Side,
        num: Option<usize>,
        is_warning: bool,
    ) -> Option<Html> {
        let line = self.comments_enabled.then_some(num).flatten()?;
        let side_name = if side == Side::Old { "old" } else { "new" };
        let placement = if is_warning {
            "kit-diff-add-split-warn"
        } else {
            "kit-diff-add-split"
        };
        let at_end = state.is_selection_end(file_idx, side, line);
        Some(self.render_hover_comment_button(file_idx, side_name, line, at_end, placement))
    }

    fn render_hover_comment_button(
        &self,
        file_idx: usize,
        side: &str,
        line: usize,
        always_visible: bool,
        placement_class: &str,
    ) -> Html {
        let icon = sized_icon(
            self.actions
                .id(&format!("add-comment-{file_idx}-{side}-{line}-icon")),
            "",
            "icon-tint kit-diff-add-icon",
            self.actions.icon_path("plus.svg"),
            "12",
        );
        let button = self
            .actions
            .button(
                &format!("add-comment-{file_idx}-{side}-{line}"),
                format!("Add comment on line {line}"),
            )
            .with_utility_classes("kit-diff-add-btn")
            .render_with_content(icon, true);
        let wrapper_class = if always_visible {
            placement_class.to_owned()
        } else {
            format!("hover-only {placement_class}")
        };
        stack([("class", wrapper_class.into())], vec![button])
    }

    fn render_warning_button(&self, warning: &DiffWarning) -> Html {
        let icon = sized_icon(
            self.actions.id(&format!("{}-icon", warning.command)),
            warning.label.clone(),
            "icon-tint kit-menu-ink",
            self.actions.icon_path("triangle-alert.svg"),
            "14",
        );
        self.actions
            .button(warning.command.as_ref(), warning.label.clone())
            .with_utility_classes("co-action co-square button-inline-medium kit-diff-warning-btn")
            .render_with_content(icon, true)
    }

    fn render_indicator(state: &DiffViewState, side: Option<Side>) -> Html {
        match (state.options.indicator, side) {
            (DiffChangeIndicator::Signs, Some(Side::Old)) => {
                text_node(None, Some("diff-sign kit-alert-error".into()), "−")
            }
            (DiffChangeIndicator::Signs, Some(Side::New)) => {
                text_node(None, Some("diff-sign kit-alert-success".into()), "+")
            }
            (DiffChangeIndicator::Bars, Some(Side::Old)) => stack(
                [
                    ("class", "color-fill-ef4444FF-ef4444FF".into()),
                    ("width", "3".into()),
                    ("height", "20".into()),
                ],
                Vec::new(),
            ),
            (DiffChangeIndicator::Bars, Some(Side::New)) => stack(
                [
                    ("class", "color-fill-22c55eFF-22c55eFF".into()),
                    ("width", "3".into()),
                    ("height", "20".into()),
                ],
                Vec::new(),
            ),
            _ => spacer(Some("14"), Some("20")),
        }
    }

    fn render_source_text(
        state: &DiffViewState,
        id: &str,
        base_class: &str,
        text: &str,
        inline: Option<Range<usize>>,
        side: Option<Side>,
    ) -> Html {
        let matches = Document::matches(text, &state.query);
        let code_class = if state.options.wrap_long_lines {
            format!("{base_class} example-notice-body editor-font-menlo editor-font-13")
        } else {
            format!("{base_class} editor-diff-code")
        };
        if matches.is_empty() && inline.is_none() {
            return text_node(
                Some(id.to_owned()),
                Some(code_class.into()),
                text.to_owned(),
            );
        }
        let inline_bg = match side {
            Some(Side::Old) => "color-fill-f5aeafFF-632b30FF",
            _ => "color-fill-a2da97FF-295b3cFF",
        };
        let seg_class = if state.options.wrap_long_lines {
            "editor-font-menlo editor-font-13 example-notice-body"
        } else {
            "editor-font-menlo editor-font-13"
        };
        if !matches.is_empty() {
            let mut segments = Vec::new();
            let mut pos = 0usize;
            for (m_idx, range) in matches.into_iter().enumerate() {
                if range.start > pos {
                    segments.push(text_node(
                        Some(format!("{id}-seg-{m_idx}")),
                        Some(seg_class.into()),
                        text[pos..range.start].to_owned(),
                    ));
                }
                segments.push(text_node(
                    Some(format!("{id}-match-{m_idx}")),
                    Some(format!("{seg_class} color-fill-eab30855-eab30855").into()),
                    text[range.clone()].to_owned(),
                ));
                pos = range.end;
            }
            if pos < text.len() {
                segments.push(text_node(
                    Some(format!("{id}-seg-end")),
                    Some(seg_class.into()),
                    text[pos..].to_owned(),
                ));
            }
            return stack(
                [
                    ("id", id.to_owned().into()),
                    ("class", code_class.into()),
                    ("axis", "horizontal".into()),
                    ("align", "center".into()),
                    ("spacing", "0".into()),
                ],
                segments,
            );
        }
        let range = inline.expect("Checked inline range");
        let before = &text[..range.start];
        let mid = &text[range.clone()];
        let after = &text[range.end..];
        let mut children = Vec::new();
        if !before.is_empty() {
            children.push(text_node(
                Some(format!("{id}-seg-before")),
                Some(seg_class.into()),
                before.to_owned(),
            ));
        }
        children.push(text_node(
            Some(format!("{id}-inline")),
            Some(format!("{seg_class} {inline_bg}").into()),
            mid.to_owned(),
        ));
        if !after.is_empty() {
            children.push(text_node(
                Some(format!("{id}-seg-after")),
                Some(seg_class.into()),
                after.to_owned(),
            ));
        }
        stack(
            [
                ("id", id.to_owned().into()),
                ("class", code_class.into()),
                ("axis", "horizontal".into()),
                ("align", "center".into()),
                ("spacing", "0".into()),
            ],
            children,
        )
    }

    fn render_notes(
        &self,
        state: &DiffViewState,
        file_idx: usize,
        side: Side,
        line: usize,
    ) -> Vec<Html> {
        let mut cards: Vec<Html> = state
            .doc
            .notes
            .iter()
            .enumerate()
            .filter(|(_, note)| {
                note.span.file == file_idx && note.span.side == side && note.span.end == line
            })
            .map(|(idx, note)| {
                let suffix = if idx == 0 {
                    String::new()
                } else {
                    format!("-{idx}")
                };
                let (status_label, action_cmd, action_label, body) = if note.resolved {
                    ("Resolved", format!("review-reopen{suffix}"), "Reopen", None)
                } else {
                    (
                        "Review comment",
                        format!("review-resolve{suffix}"),
                        "Resolve",
                        Some(note.text.clone()),
                    )
                };
                let btn = self
                    .actions
                    .button(&action_cmd, action_label)
                    .with_utility_classes("co-action button-inline-medium")
                    .render(true);
                let header_row = stack(
                    [
                        ("axis", "horizontal".into()),
                        ("align", "center".into()),
                        ("spacing", "8".into()),
                        ("width", "100%".into()),
                    ],
                    vec![
                        text_node(
                            Some(self.actions.id(&format!("review-{idx}-author"))),
                            Some("co-heading".into()),
                            self.default_author.clone(),
                        ),
                        text_node(
                            Some(self.actions.id(&format!("review-{idx}-status"))),
                            Some("kit-menu-muted kit-menu-small".into()),
                            status_label,
                        ),
                        filler(),
                        btn,
                        spacer(Some("12"), None),
                    ],
                );
                let mut card_children = vec![header_row];
                if let Some(text) = body {
                    card_children.push(text_node(
                        Some(self.actions.id(&format!("review-{idx}-body"))),
                        Some("kit-carousel-report".into()),
                        text,
                    ));
                }
                let mut card = stack(
                    [
                        ("id", self.actions.id(&format!("review-{idx}")).into()),
                        ("class", "diff-review-card".into()),
                        ("padding", "12".into()),
                        ("spacing", "14".into()),
                        ("width", "100%".into()),
                    ],
                    card_children,
                );
                if !note.resolved {
                    card.attributes.push(("height".into(), "80".into()));
                }
                card
            })
            .collect();
        if let Some(composer) = state.comment_composer.as_ref().filter(|composer| {
            composer.span.file == file_idx
                && composer.span.side == side
                && composer.span.end == line
        }) {
            cards.push(self.render_comment_composer(composer));
        }
        cards
    }

    fn render_comment_composer(&self, composer: &DiffCommentComposer) -> Html {
        let heading = if composer.span.anchor == composer.span.end {
            format!("Comment on line {}", composer.span.end)
        } else {
            format!(
                "Comment on lines {}–{}",
                composer.span.anchor, composer.span.end
            )
        };
        let mut textarea = Textarea::new(self.actions.id("comment-input"), "Add a comment")
            .with_placeholder("Add a comment...")
            .with_rows(3)
            .with_change(self.actions.field_action.clone())
            .with_local_selection()
            .with_utility_classes("diff-comment-textarea");
        if self.actions.attach_state {
            textarea = textarea.with_action_state();
        }
        let cancel_btn = self
            .actions
            .button("comment-cancel", "Cancel")
            .with_utility_classes("button-demo-small diff-comment-cancel")
            .render(true);
        let submit_btn = self
            .actions
            .button("comment-submit", "Submit")
            .with_utility_classes("button-demo-small diff-comment-submit")
            .render(true);
        let actions_row = stack(
            [
                ("id", self.actions.id("comment-actions").into()),
                ("axis", "horizontal".into()),
                ("align", "center".into()),
                ("spacing", "8".into()),
                ("width", "100%".into()),
            ],
            vec![filler(), cancel_btn, submit_btn],
        );
        stack(
            [
                ("id", self.actions.id("comment-composer").into()),
                ("class", "diff-review-card diff-comment-composer".into()),
                ("padding", "12".into()),
                ("spacing", "10".into()),
                ("width", "100%".into()),
            ],
            vec![
                text_node(
                    Some(self.actions.id("comment-composer-title")),
                    Some("kit-menu-muted kit-menu-small".into()),
                    heading,
                ),
                textarea.render(composer.draft.clone(), true),
                actions_row,
            ],
        )
    }
}

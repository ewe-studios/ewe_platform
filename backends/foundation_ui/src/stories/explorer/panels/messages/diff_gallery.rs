//! Render the Kit Diff gallery using `foundation_ui::components::diff`.

use std::ops::Range;

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{ActionError, ActionResult, Context as ActionContext, Interaction},
    view::template_types::Html,
};

use crate::{
    components::{
        Button, Switch, TextInput, TextInputSize,
        collections::{Scrollbar, ScrollbarAxis},
        diff::{
            Annotation, Choice, Document as DiffDocument, File, Hunk, Pair, Position, Side, Span,
        },
        menus::{Menu, MenuCheckSide, MenuCommand, MenuEntry, MenuIcons, MenuPopupPlacement},
        messages::{Clipboard, DIFF_CURRENT_CLASS, SELECTABLE_DOCUMENT_CLASS},
        navigation::{Separator, SeparatorAxis},
        overlays::Popover,
        visuals::{DrawingCommand, DrawingMark, Icon},
    },
    shared::ui_base::SwitchState,
    stories::explorer::document::{Document, input_error},
};

use super::{Samples, Site, Update, control, field_action, sample_actions};

const SEARCH_ID: &str = "diff-search";
const COPY_ID: &str = "diff-copy";
const SWITCH_TINT_ID: &str = "diff-switch-tint";
const SWITCH_HOVER_ID: &str = "diff-switch-hover";
const SWITCH_WRAP_ID: &str = "diff-switch-wrap";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Example {
    #[default]
    PullRequest,
    AddedFile,
    DeletedFile,
    Unicode,
    LongLines,
    LargeFile,
    RenamedFile,
    MissingFinalNewline,
    FileMode,
    MergeConflict,
    SourceFile,
}

impl Example {
    const ALL: [Self; 11] = [
        Self::PullRequest,
        Self::AddedFile,
        Self::DeletedFile,
        Self::Unicode,
        Self::LongLines,
        Self::LargeFile,
        Self::RenamedFile,
        Self::MissingFinalNewline,
        Self::FileMode,
        Self::MergeConflict,
        Self::SourceFile,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::PullRequest => "Pull request",
            Self::AddedFile => "Added file",
            Self::DeletedFile => "Deleted file",
            Self::Unicode => "Unicode",
            Self::LongLines => "Long lines",
            Self::LargeFile => "Large file",
            Self::RenamedFile => "Renamed file",
            Self::MissingFinalNewline => "Missing final newline",
            Self::FileMode => "File mode",
            Self::MergeConflict => "Merge conflict",
            Self::SourceFile => "Source file",
        }
    }

    fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum InlineMode {
    #[default]
    Words,
    Characters,
    WholeLines,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum HunkSeparator {
    #[default]
    HunkHeader,
    HiddenLineCount,
    Divider,
    None,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ChangeIndicator {
    #[default]
    Signs,
    Bars,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Submenu {
    Example,
    Context,
    InlineChanges,
    HunkSeparator,
    ChangeIndicator,
}

/// Interactive state for the desktop Diff gallery.
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The gallery stores independent display switches and menu flags"
)]
pub(super) struct Gallery {
    example: Example,
    doc: DiffDocument,
    inline_mode: InlineMode,
    separator: HunkSeparator,
    indicator: ChangeIndicator,
    tint_changed_lines: bool,
    highlight_hovered_line: bool,
    wrap_long_lines: bool,
    options_open: bool,
    submenu: Option<Submenu>,
    query: String,
    current_change: Option<Position>,
    warning_notice: Option<&'static str>,
}

impl Default for Gallery {
    fn default() -> Self {
        Self::for_example(Example::PullRequest)
    }
}

impl Gallery {
    fn for_example(example: Example) -> Self {
        let mut doc = build_document(example);
        doc.context = Some(3);
        Self {
            example,
            doc,
            inline_mode: InlineMode::Words,
            separator: HunkSeparator::HunkHeader,
            indicator: ChangeIndicator::Signs,
            tint_changed_lines: true,
            highlight_hovered_line: false,
            wrap_long_lines: false,
            options_open: false,
            submenu: None,
            query: String::new(),
            current_change: None,
            warning_notice: None,
        }
    }

    fn switch_example(&mut self, example: Example) {
        self.example = example;
        let split = self.doc.split;
        let context = self.doc.context;
        let mut doc = build_document(example);
        doc.split = split;
        doc.context = context;
        self.doc = doc;
        self.current_change = None;
        self.warning_notice = None;
        self.options_open = false;
        self.submenu = None;
    }

    pub(super) fn change(&mut self, command: &str) -> Result<Update, ErrorTrace<ActionError>> {
        match command {
            "next" => self.current_change = self.doc.next(self.current_change, true),
            "previous" => self.current_change = self.doc.next(self.current_change, false),
            "unchanged" => self.switch_example(Example::SourceFile),
            "reset" => *self = Self::default(),
            "mode-unified" => self.doc.split = false,
            "mode-split" => self.doc.split = true,
            "options" => {
                self.options_open = !self.options_open;
                if !self.options_open {
                    self.submenu = None;
                }
            }
            "sub-example" => self.toggle_submenu(Submenu::Example),
            "sub-context" => self.toggle_submenu(Submenu::Context),
            "sub-inline" => self.toggle_submenu(Submenu::InlineChanges),
            "sub-separator" => self.toggle_submenu(Submenu::HunkSeparator),
            "sub-indicator" => self.toggle_submenu(Submenu::ChangeIndicator),
            "review-resolve" => self.set_review_resolved(0, true),
            "review-reopen" => self.set_review_resolved(0, false),
            "warning-line-21" => {
                self.warning_notice = Some("2_u32.pow(attempt) overflows for attempts above 31");
            }
            "add-comment-21" => self.add_comment_21(),
            "conflict-current" => self.doc.choice = Choice::Current,
            "conflict-incoming" => self.doc.choice = Choice::Incoming,
            "conflict-both" => self.doc.choice = Choice::Both,
            "conflict-undo" => self.doc.choice = Choice::Unresolved,
            "select-all" => self.select_all_active_side(),
            _ => self.change_parameterized(command)?,
        }
        Ok(Update::Replace)
    }

    fn set_review_resolved(&mut self, index: usize, resolved: bool) {
        if let Some(note) = self.doc.notes.get_mut(index) {
            note.resolved = resolved;
        }
    }

    fn add_comment_at(&mut self, file: usize, side: Side, line: usize) {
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

    fn add_comment_21(&mut self) {
        let text = match self.doc.selection {
            Some(span) if span.file == 0 && span.side == Side::New && span.anchor != span.end => {
                let first = span.anchor.min(span.end);
                let last = span.anchor.max(span.end);
                format!("New comment on lines {first}–{last}.")
            }
            _ => "New comment on line 21.".to_owned(),
        };
        self.doc.notes.push(Annotation {
            span: Span {
                file: 0,
                side: Side::New,
                anchor: 21,
                end: 21,
            },
            text,
            resolved: false,
        });
    }

    fn select_all_active_side(&mut self) {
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

    fn change_parameterized(&mut self, command: &str) -> Result<(), ErrorTrace<ActionError>> {
        if let Some(rest) = command.strip_prefix("ex-") {
            let index = rest
                .parse::<usize>()
                .ok()
                .and_then(Example::from_index)
                .ok_or_else(|| input_error("Choose a valid diff example"))?;
            self.switch_example(index);
            return Ok(());
        }
        if let Some(rest) = command.strip_prefix("toggle-file-").or_else(|| {
            command
                .strip_prefix("file-")
                .and_then(|s| s.strip_suffix("-toggle"))
        }) {
            let index = rest
                .parse::<usize>()
                .map_err(|_| input_error("Choose a valid file"))?;
            self.doc.toggle_file(index);
            return Ok(());
        }
        if let Some(rest) = command.strip_prefix("review-resolve-") {
            let idx = rest
                .parse::<usize>()
                .map_err(|_| input_error("Choose a valid review comment"))?;
            self.set_review_resolved(idx, true);
            return Ok(());
        }
        if let Some(rest) = command.strip_prefix("review-reopen-") {
            let idx = rest
                .parse::<usize>()
                .map_err(|_| input_error("Choose a valid review comment"))?;
            self.set_review_resolved(idx, false);
            return Ok(());
        }
        if let Some(rest) = command.strip_prefix("add-comment-") {
            let mut parts = rest.split('-');
            let file = parts
                .next()
                .and_then(|v| v.parse::<usize>().ok())
                .ok_or_else(|| input_error("Invalid comment file"))?;
            let side = match parts.next() {
                Some("old") => Side::Old,
                Some("new") => Side::New,
                _ => return Err(input_error("Invalid comment side")),
            };
            let line = parts
                .next()
                .and_then(|v| v.parse::<usize>().ok())
                .ok_or_else(|| input_error("Invalid comment line"))?;
            self.add_comment_at(file, side, line);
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

    fn apply_display_option(&mut self, command: &str) -> Result<(), ErrorTrace<ActionError>> {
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
            "inline-words" => self.inline_mode = InlineMode::Words,
            "inline-chars" => self.inline_mode = InlineMode::Characters,
            "inline-whole" => self.inline_mode = InlineMode::WholeLines,
            "sep-header" => self.separator = HunkSeparator::HunkHeader,
            "sep-count" => self.separator = HunkSeparator::HiddenLineCount,
            "sep-divider" => self.separator = HunkSeparator::Divider,
            "sep-none" => self.separator = HunkSeparator::None,
            "ind-signs" => self.indicator = ChangeIndicator::Signs,
            "ind-bars" => self.indicator = ChangeIndicator::Bars,
            "ind-none" => self.indicator = ChangeIndicator::None,
            _ => return Err(input_error("Choose a named diff command")),
        }
        self.close_menus();
        Ok(())
    }

    fn toggle_submenu(&mut self, submenu: Submenu) {
        if self.submenu == Some(submenu) {
            self.submenu = None;
        } else {
            self.submenu = Some(submenu);
        }
    }

    fn close_menus(&mut self) {
        self.options_open = false;
        self.submenu = None;
    }

    fn apply_fold(&mut self, spec: &str) -> Result<(), ErrorTrace<ActionError>> {
        // Format: "{file}-{hunk}-{start}-{end}"
        let mut parts = spec.split('-');
        let file = parts
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .ok_or_else(|| input_error("Invalid fold file"))?;
        let hunk = parts
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .ok_or_else(|| input_error("Invalid fold hunk"))?;
        let start = parts
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .ok_or_else(|| input_error("Invalid fold start"))?;
        let end = parts
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .ok_or_else(|| input_error("Invalid fold end"))?;
        self.doc.expand(file, hunk, start..end);
        Ok(())
    }

    fn apply_selection(&mut self, spec: &str, extend: bool) -> Result<(), ErrorTrace<ActionError>> {
        // Format: "{file}-{old|new}-{line}"
        let mut parts = spec.split('-');
        let file = parts
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .ok_or_else(|| input_error("Invalid selection file"))?;
        let side = match parts.next() {
            Some("old") => Side::Old,
            Some("new") => Side::New,
            _ => return Err(input_error("Invalid selection side")),
        };
        let line = parts
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .ok_or_else(|| input_error("Invalid selection line"))?;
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

    pub(super) fn render<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let toolbar = self.render_toolbar::<SERVER>(ctx);
        let example_title = foundation_ui_runtime::html! {
            <Text id="diff-example-name" class="co-heading">{self.example.label()}</Text>
        };
        let patch = self.render_patch::<SERVER>(ctx);
        let warning_toast = self.warning_notice.map(|message| {
            foundation_ui_runtime::html! {
                <Stack id="diff-warning-toast" class="att-toast">
                    <Text id="diff-warning-toast-text">{message}</Text>
                </Stack>
            }
        });
        let actions_bar = self.render_actions_bar::<SERVER>();
        let hidden_controls = Self::render_hidden_controls::<SERVER>(ctx);
        foundation_ui_runtime::html! {
            <Stack id="diff-gallery" class="example-block" spacing="0">
                {toolbar}
                <Stack height="15"/>
                {example_title}
                <Stack height="12"/>
                {patch}
                {actions_bar}
                {warning_toast}
                {hidden_controls}
            </Stack>
        }
    }

    fn render_toolbar<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let unified = sample_actions::button::<SERVER, Samples<SERVER>>(
            "Diff",
            "mode-unified",
            foundation_i18n::text!(ctx, "Unified"),
        )
        .with_selected(!self.doc.split)
        .with_utility_classes(if self.doc.split {
            "toolbar-picker-trigger toolbar-item-small kit-diff-mode-btn joined-left selected-face"
        } else {
            "toolbar-picker-trigger toolbar-item-small kit-diff-mode-btn joined-left selected-face color-fill-f5f5f5FF-262626FF"
        })
        .render(true);

        let split = sample_actions::button::<SERVER, Samples<SERVER>>(
            "Diff",
            "mode-split",
            foundation_i18n::text!(ctx, "Split"),
        )
        .with_selected(self.doc.split)
        .with_utility_classes(if self.doc.split {
            "toolbar-picker-trigger toolbar-item-small kit-diff-mode-btn joined-right selected-face color-fill-f5f5f5FF-262626FF"
        } else {
            "toolbar-picker-trigger toolbar-item-small kit-diff-mode-btn joined-right selected-face"
        })
        .render(true);

        let has_changes = self.doc.next(None, true).is_some();
        let prev_icon = arrow_icon("diff-previous-icon", true);
        let next_icon = arrow_icon("diff-next-icon", false);
        let previous = sample_actions::button::<SERVER, Samples<SERVER>>(
            "Diff",
            "previous",
            foundation_i18n::text!(ctx, "Previous change"),
        )
        .with_utility_classes("toolbar-picker-trigger button-demo-small joined-left")
        .render_with_content(prev_icon, has_changes);

        let next = sample_actions::button::<SERVER, Samples<SERVER>>(
            "Diff",
            "next",
            foundation_i18n::text!(ctx, "Next change"),
        )
        .with_utility_classes("toolbar-picker-trigger button-demo-small joined-right")
        .render_with_content(next_icon, has_changes);

        let mut search_input = TextInput::new(SEARCH_ID, "Find in the diff")
            .with_placeholder("Find in the diff")
            .with_size(TextInputSize::XSmall)
            .with_change(field_action::<SERVER>())
            .with_submit(field_action::<SERVER>())
            .with_clear_on_escape()
            .with_local_selection()
            .with_utility_classes("toolbar-search-input");
        if SERVER {
            search_input = search_input.with_action_state();
        }
        let search_box = foundation_ui_runtime::html! {
            <Stack id="diff-search-box" class="toolbar-search-box" axis="horizontal" align="center" width="224" height="24">
                {search_input.render(self.query.clone())}
            </Stack>
        };

        let options_menu = self.render_options_menu::<SERVER>(ctx);
        foundation_ui_runtime::html! {
            <Stack id="diff-toolbar" class="example-block" axis="horizontal" align="center" spacing="8">
                <Stack id="diff-mode-group" axis="horizontal" spacing="0">{unified}{split}</Stack>
                <Stack id="diff-nav-group" axis="horizontal" spacing="0">{previous}{next}</Stack>
                <Stack class="kit-combo-fill"/>
                {search_box}
                {options_menu}
            </Stack>
        }
    }

    fn render_options_menu<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let trigger = sample_actions::button::<SERVER, Samples<SERVER>>(
            "Diff",
            "options",
            foundation_i18n::text!(ctx, "Options"),
        )
        .with_utility_classes("editor-diff-options");

        let popup = self
            .options_open
            .then(|| self.render_options_popup::<SERVER>());

        foundation_ui_runtime::html! {
            <Stack id="diff-options-wrap" class="menu" spacing="0">
                {trigger.render(true)}
                {popup}
            </Stack>
        }
    }

    #[allow(clippy::too_many_lines)]
    fn render_options_popup<const SERVER: bool>(&self) -> Html {
        let r1 = self.submenu_row::<SERVER>(
            "sub-example",
            "Example",
            Submenu::Example,
            Example::ALL
                .into_iter()
                .enumerate()
                .map(|(index, ex)| {
                    option_cmd::<SERVER>(
                        &format!("ex-{index}"),
                        ex.label(),
                        Some(self.example == ex),
                    )
                })
                .collect(),
        );
        let r2 = self.submenu_row::<SERVER>(
            "sub-context",
            "Context",
            Submenu::Context,
            vec![
                option_cmd::<SERVER>(
                    "ctx-three",
                    "Three context lines",
                    Some(self.doc.context == Some(3) && !self.doc.expanded),
                ),
                option_cmd::<SERVER>(
                    "ctx-all",
                    "All supplied context",
                    Some(self.doc.context.is_none()),
                ),
                MenuEntry::Separator,
                option_cmd::<SERVER>("ctx-expand", "Expand all", None),
                option_cmd::<SERVER>("ctx-collapse", "Collapse all", None),
            ],
        );
        let r3 = self.submenu_row::<SERVER>(
            "sub-inline",
            "Inline changes",
            Submenu::InlineChanges,
            vec![
                option_cmd::<SERVER>(
                    "inline-words",
                    "Words",
                    Some(self.inline_mode == InlineMode::Words),
                ),
                option_cmd::<SERVER>(
                    "inline-chars",
                    "Characters",
                    Some(self.inline_mode == InlineMode::Characters),
                ),
                option_cmd::<SERVER>(
                    "inline-whole",
                    "Whole lines",
                    Some(self.inline_mode == InlineMode::WholeLines),
                ),
            ],
        );
        let r4 = self.submenu_row::<SERVER>(
            "sub-separator",
            "Hunk separator",
            Submenu::HunkSeparator,
            vec![
                option_cmd::<SERVER>(
                    "sep-header",
                    "Hunk header",
                    Some(self.separator == HunkSeparator::HunkHeader),
                ),
                option_cmd::<SERVER>(
                    "sep-count",
                    "Hidden line count",
                    Some(self.separator == HunkSeparator::HiddenLineCount),
                ),
                option_cmd::<SERVER>(
                    "sep-divider",
                    "Divider",
                    Some(self.separator == HunkSeparator::Divider),
                ),
                option_cmd::<SERVER>(
                    "sep-none",
                    "None",
                    Some(self.separator == HunkSeparator::None),
                ),
            ],
        );
        let r5 = self.submenu_row::<SERVER>(
            "sub-indicator",
            "Change indicator",
            Submenu::ChangeIndicator,
            vec![
                option_cmd::<SERVER>(
                    "ind-signs",
                    "Signs",
                    Some(self.indicator == ChangeIndicator::Signs),
                ),
                option_cmd::<SERVER>(
                    "ind-bars",
                    "Bars",
                    Some(self.indicator == ChangeIndicator::Bars),
                ),
                option_cmd::<SERVER>(
                    "ind-none",
                    "None",
                    Some(self.indicator == ChangeIndicator::None),
                ),
            ],
        );
        let s1 = switch_row::<SERVER>(
            SWITCH_TINT_ID,
            "Tint changed lines",
            self.tint_changed_lines,
        );
        let s2 = switch_row::<SERVER>(
            SWITCH_HOVER_ID,
            "Highlight hovered line",
            self.highlight_hovered_line,
        );
        let s3 = switch_row::<SERVER>(SWITCH_WRAP_ID, "Wrap long lines", self.wrap_long_lines);
        let rule = Separator::new("diff-options-rule", SeparatorAxis::Horizontal, false)
            .with_utility_classes("kit-menu-rule")
            .render(None);
        let content = foundation_ui_runtime::html! {
            <Stack spacing="2">
                {r1}{r2}{r3}{r4}{r5}
                {rule}
                {s1}{s2}{s3}
            </Stack>
        };
        let mut popover = Popover::new("diff-options-menu", "Options")
            .with_anchor("diff-options")
            .with_utility_classes(
                "menu-entries kit-menu-popup kit-menu-short popup-top-right popup-dropdown popup-gap-4",
            );
        popover.open();
        popover.render(content).expect("Open diff options popover")
    }

    fn submenu_row<const SERVER: bool>(
        &self,
        command: &str,
        label: &str,
        sub: Submenu,
        items: Vec<MenuEntry>,
    ) -> Html {
        let mut cmd = MenuCommand::new(
            sample_actions::name("Diff", command),
            label.to_owned(),
            sample_actions::action::<SERVER, Samples<SERVER>>(),
            sample_actions::value("Diff", command),
        )
        .with_submenu_indicator(true);
        if SERVER {
            cmd = cmd.with_action_state();
        }
        let submenu = Menu::new(
            format!("diff-{command}-wrap"),
            label.to_owned(),
            Button::passive(format!("diff-{command}-stub"), label.to_owned()),
            items,
        )
        .with_rich_items(true)
        .with_check_side(MenuCheckSide::Left)
        .with_icons(MenuIcons::from_root("/explorer-media"))
        .with_popup_id(format!("diff-{command}-menu"))
        .with_popup_anchor(sample_actions::name("Diff", command))
        .with_popup_placement(MenuPopupPlacement::Branch)
        .with_popup_classes("kit-menu-popup kit-menu-subpanel");
        let row = cmd.render_rich(MenuCheckSide::Left, &MenuIcons::default());
        if self.submenu == Some(sub) {
            let popup = submenu.render_popup();
            foundation_ui_runtime::html! { <Stack spacing="0">{row}{popup}</Stack> }
        } else {
            row
        }
    }

    fn render_patch<const SERVER: bool>(&self, _ctx: &Ctx) -> Html {
        let mut children = Vec::new();
        for (file_idx, file) in self.doc.files.iter().enumerate() {
            children.push(self.render_file::<SERVER>(file_idx, file));
        }
        let body = foundation_ui_runtime::html! {
            <Stack id="diff-document" class={SELECTABLE_DOCUMENT_CLASS} width="100%" spacing="0">
                {children}
            </Stack>
        };
        let axis = if self.example == Example::LongLines && !self.wrap_long_lines {
            ScrollbarAxis::Both
        } else {
            ScrollbarAxis::Vertical
        };
        let scroll = Scrollbar::new("diff-scroll", 100, 24)
            .with_axis(axis)
            .render(body);
        foundation_ui_runtime::html! {
            <Stack id="diff-frame" class="kit-menu-popup diff-frame-surface" width="100%" height="512" padding="0" spacing="0">
                {scroll}
            </Stack>
        }
    }

    fn render_file<const SERVER: bool>(&self, file_idx: usize, file: &File) -> Html {
        let open = self.doc.open(file);
        let arrow = if open {
            "/explorer-media/chevron-down.svg"
        } else {
            "/explorer-media/chevron-right.svg"
        };
        let mut icon = Icon::new(format!("diff-file-{file_idx}-chevron"), "")
            .with_utility_classes("icon-tint kit-menu-ink")
            .render(arrow);
        icon.attributes.extend([
            ("width".into(), "14".into()),
            ("height".into(), "14".into()),
        ]);
        let toggle = sample_actions::button::<SERVER, Samples<SERVER>>(
            "Diff",
            &format!("file-{file_idx}-toggle"),
            format!("Collapse {}", file.path),
        )
        .with_utility_classes("co-action co-square button-inline-medium")
        .render_with_content(icon, true);

        let (added, removed) = file.totals();
        let show_totals = !file.hunks.is_empty() && (added > 0 || removed > 0);
        let status = (!file.status.is_empty() && self.example != Example::PullRequest).then(|| {
            foundation_ui_runtime::html! {
                <Text id={format!("diff-file-{file_idx}-status")} class="kit-menu-muted kit-menu-small">{file.status.clone()}</Text>
            }
        });
        let totals = show_totals.then(|| {
            let add_text = format!("+{added}");
            let rem_text = format!("−{removed}");
            foundation_ui_runtime::html! {
                <Stack axis="horizontal" spacing="6" align="center">
                    <Text id={format!("diff-file-{file_idx}-added")} class="kit-menu-muted kit-menu-small">{add_text}</Text>
                    <Text id={format!("diff-file-{file_idx}-removed")} class="kit-menu-muted kit-menu-small">{rem_text}</Text>
                    <Stack width="8"/>
                </Stack>
            }
        });

        let header = foundation_ui_runtime::html! {
            <Stack id={format!("diff-file-{file_idx}-header")} class="color-fill-fafafaFF-202020FF description-bottom" axis="horizontal" align="center" spacing="8" padding="4" height="32" width="100%">
                {toggle}
                <Text id={format!("diff-file-{file_idx}-path")} class="kit-alert-heading">{file.path.clone()}</Text>
                {status}
                <Stack class="kit-combo-fill"/>
                {totals}
            </Stack>
        };

        let mut body = Vec::new();
        if open {
            if file.hunks.is_empty() {
                for (m, meta) in file.metadata.iter().enumerate() {
                    body.push(foundation_ui_runtime::html! {
                        <Stack padding="6" width="100%">
                            <Text id={format!("diff-file-{file_idx}-meta-{m}")} class="kit-menu-muted kit-menu-small">{meta.clone()}</Text>
                        </Stack>
                    });
                }
                body.push(foundation_ui_runtime::html! {
                    <Stack padding="8" width="100%">
                        <Text id={format!("diff-file-{file_idx}-no-changes")} class="kit-menu-muted">{ "No text changes in this patch" }</Text>
                    </Stack>
                });
            } else {
                for (hunk_idx, hunk) in file.hunks.iter().enumerate() {
                    body.extend(self.render_hunk::<SERVER>(file_idx, hunk_idx, hunk));
                }
                if file.missing_newline.is_some() {
                    body.push(foundation_ui_runtime::html! {
                        <Stack padding="6" width="100%">
                            <Text id={format!("diff-file-{file_idx}-missing-newline")} class="kit-menu-muted kit-menu-small">{"No newline at end of file"}</Text>
                        </Stack>
                    });
                }
            }
        }

        foundation_ui_runtime::html! {
            <Stack id={format!("diff-file-{file_idx}")} width="100%" spacing="0">
                {header}
                {body}
            </Stack>
        }
    }

    fn render_hunk<const SERVER: bool>(
        &self,
        file_idx: usize,
        hunk_idx: usize,
        hunk: &Hunk,
    ) -> Vec<Html> {
        let mut out = Vec::new();
        let numbered: Vec<_> = hunk.numbered().collect();
        let ranges = self.doc.visible(file_idx, hunk_idx);
        let mut cursor = 0usize;

        for (seg_idx, range) in ranges.iter().enumerate() {
            if seg_idx == 0 && range.start == 0 {
                // Multi-hunk separator before the hunk start (e.g. Pull request hunks).
                let hidden_before = if hunk_idx == 0 {
                    hunk.old.saturating_sub(1)
                } else {
                    match self.example {
                        Example::PullRequest if file_idx == 0 && hunk_idx == 1 => 2,
                        Example::PullRequest if file_idx == 0 && hunk_idx == 2 => 4,
                        _ => 0,
                    }
                };
                if !hunk.header.is_empty() || hidden_before > 0 {
                    out.push(self.render_hunk_separator(
                        file_idx,
                        hunk_idx,
                        seg_idx,
                        &hunk.header,
                        hidden_before,
                    ));
                }
            } else if range.start > cursor {
                let gap = cursor..range.start;
                out.push(self.render_fold_gap::<SERVER>(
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
            out.extend(self.render_rows::<SERVER>(file_idx, hunk_idx, &numbered, range.clone()));
        }
        if cursor < numbered.len() {
            let gap = cursor..numbered.len();
            out.push(self.render_fold_gap::<SERVER>(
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
        file_idx: usize,
        hunk_idx: usize,
        seg_idx: usize,
        header: &str,
        hidden_count: usize,
    ) -> Html {
        let id = format!("diff-sep-{file_idx}-{hunk_idx}-{seg_idx}");
        match self.separator {
            HunkSeparator::HunkHeader => foundation_ui_runtime::html! {
                <Stack id={format!("{id}-row")} class="color-fill-fafafaFF-202020FF" padding="2" height="24" width="100%">
                    <Text id={id} class="kit-menu-muted kit-menu-small">{header.to_owned()}</Text>
                </Stack>
            },
            HunkSeparator::HiddenLineCount => {
                let label = format!("{hidden_count} lines not in patch");
                foundation_ui_runtime::html! {
                    <Stack id={format!("{id}-row")} class="color-fill-fafafaFF-202020FF" padding="2" height="24" width="100%">
                        <Text id={id} class="kit-menu-muted kit-menu-small">{label}</Text>
                    </Stack>
                }
            }
            HunkSeparator::Divider => Separator::new(id, SeparatorAxis::Horizontal, false)
                .with_utility_classes("kit-menu-rule")
                .render(None),
            HunkSeparator::None => foundation_ui_runtime::html! {
                <Stack id={id}/>
            },
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "Fold rendering needs file, hunk, gap bounds, edge flags, and hunk header"
    )]
    fn render_fold_gap<const SERVER: bool>(
        &self,
        file_idx: usize,
        hunk_idx: usize,
        seg_idx: usize,
        gap: Range<usize>,
        at_start: bool,
        at_end: bool,
        header: &str,
    ) -> Html {
        let count = gap.len();
        let id = format!("diff-fold-{file_idx}-{hunk_idx}-{seg_idx}");
        let mut actions = Vec::new();
        if !at_start {
            let down_end = (gap.start + 20).min(gap.end);
            actions.push(
                sample_actions::button::<SERVER, Samples<SERVER>>(
                    "Diff",
                    &format!("fold-{file_idx}-{hunk_idx}-{}-{down_end}", gap.start),
                    "Expand down",
                )
                .with_utility_classes("kit-menu-button toolbar-item-xsmall")
                .render(true),
            );
        }
        if !at_start && !at_end && count > 20 {
            let mut icon = Icon::new(format!("{id}-all-icon"), "")
                .with_utility_classes("icon-tint kit-menu-ink")
                .render("/explorer-media/chevrons-up-down.svg");
            icon.attributes.extend([
                ("width".into(), "14".into()),
                ("height".into(), "14".into()),
            ]);
            actions.push(
                sample_actions::button::<SERVER, Samples<SERVER>>(
                    "Diff",
                    &format!("fold-{file_idx}-{hunk_idx}-{}-{}", gap.start, gap.end),
                    "Expand all hidden",
                )
                .with_utility_classes("kit-menu-button toolbar-item-xsmall")
                .render_with_content(icon, true),
            );
        }
        if !at_end {
            let up_start = gap.end.saturating_sub(20).max(gap.start);
            actions.push(
                sample_actions::button::<SERVER, Samples<SERVER>>(
                    "Diff",
                    &format!("fold-{file_idx}-{hunk_idx}-{up_start}-{}", gap.end),
                    "Expand up",
                )
                .with_utility_classes("kit-menu-button toolbar-item-xsmall")
                .render(true),
            );
        }
        let text = match self.separator {
            HunkSeparator::HunkHeader if !header.is_empty() => header.to_owned(),
            HunkSeparator::Divider | HunkSeparator::None => String::new(),
            _ => format!("{count} lines not in patch"),
        };
        foundation_ui_runtime::html! {
            <Stack id={id} class="color-fill-f5f5f5FF-262626FF" axis="horizontal" align="center" spacing="8" padding="4" width="100%">
                {actions}
                <Text class="kit-menu-muted kit-menu-small">{text}</Text>
            </Stack>
        }
    }

    fn render_rows<const SERVER: bool>(
        &self,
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
                    out.extend(self.render_conflict_block::<SERVER>(numbered));
                }
                continue;
            }
            out.extend(
                self.render_pair_row::<SERVER>(file_idx, hunk_idx, row_idx, old_num, new_num, pair),
            );
        }
        out
    }

    #[allow(clippy::too_many_lines)]
    fn render_pair_row<const SERVER: bool>(
        &self,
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
                let (old_hi, new_hi) = self.inline_ranges(old, new);
                (
                    Some((Some(Side::Old), old.as_str())),
                    Some((Some(Side::New), new.as_str())),
                    (old_hi, new_hi),
                )
            }
            Pair::Conflict(_, _) => return out,
        };
        if self.doc.split {
            out.push(self.render_split_pair::<SERVER>(
                file_idx, hunk_idx, row_idx, old_num, new_num, left, right, inline,
            ));
            if let Some(line) = old_num {
                out.extend(self.render_notes::<SERVER>(file_idx, Side::Old, line));
            }
            if let Some(line) = new_num {
                out.extend(self.render_notes::<SERVER>(file_idx, Side::New, line));
            }
        } else {
            match pair {
                Pair::Same(line) => {
                    out.push(self.render_single_row::<SERVER>(
                        file_idx, hunk_idx, row_idx, old_num, new_num, None, line, None,
                    ));
                    if let Some(line) = old_num {
                        out.extend(self.render_notes::<SERVER>(file_idx, Side::Old, line));
                    }
                    if let Some(line) = new_num {
                        out.extend(self.render_notes::<SERVER>(file_idx, Side::New, line));
                    }
                }
                Pair::Removed(line) => {
                    out.push(self.render_single_row::<SERVER>(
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
                        out.extend(self.render_notes::<SERVER>(file_idx, Side::Old, line));
                    }
                }
                Pair::Added(line) => {
                    out.push(self.render_single_row::<SERVER>(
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
                        out.extend(self.render_notes::<SERVER>(file_idx, Side::New, line));
                    }
                }
                Pair::Edit(old, new) => {
                    out.push(self.render_single_row::<SERVER>(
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
                        out.extend(self.render_notes::<SERVER>(file_idx, Side::Old, line));
                    }
                    out.push(self.render_single_row::<SERVER>(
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
                        out.extend(self.render_notes::<SERVER>(file_idx, Side::New, line));
                    }
                }
                Pair::Conflict(_, _) => {}
            }
        }
        out
    }

    fn render_conflict_block<const SERVER: bool>(
        &self,
        numbered: &[(Option<usize>, Option<usize>, &Pair)],
    ) -> Vec<Html> {
        let mut out = Vec::new();
        let conflicts: Vec<_> = numbered
            .iter()
            .filter_map(|(_, _, pair)| match pair {
                Pair::Conflict(a, b) => Some((a.as_str(), b.as_str(), *pair)),
                _ => None,
            })
            .collect();
        if self.doc.choice == Choice::Unresolved {
            let accept_cur = sample_actions::button::<SERVER, Samples<SERVER>>(
                "Diff",
                "conflict-current",
                "Accept Current",
            )
            .with_utility_classes("kit-menu-button toolbar-item-xsmall")
            .render(true);
            let accept_inc = sample_actions::button::<SERVER, Samples<SERVER>>(
                "Diff",
                "conflict-incoming",
                "Accept Incoming",
            )
            .with_utility_classes("kit-menu-button toolbar-item-xsmall")
            .render(true);
            let accept_both = sample_actions::button::<SERVER, Samples<SERVER>>(
                "Diff",
                "conflict-both",
                "Accept Both",
            )
            .with_utility_classes("kit-menu-button toolbar-item-xsmall")
            .render(true);
            out.push(foundation_ui_runtime::html! {
                <Stack id="diff-conflict-current-bar" class="color-fill-e2f7e8FF-1e3a29FF" axis="horizontal" align="center" spacing="8" padding="6" width="100%">
                    <Text class="kit-alert-heading kit-menu-small">{"Current change"}</Text>
                    <Text class="kit-menu-muted kit-menu-small">{"HEAD"}</Text>
                    <Stack class="kit-combo-fill"/>
                    {accept_cur}{accept_inc}{accept_both}
                </Stack>
            });
            for (idx, (cur, _, _)) in conflicts.iter().enumerate() {
                out.push(foundation_ui_runtime::html! {
                    <Stack id={format!("diff-conflict-cur-{idx}")} class="color-fill-e2f7e8FF-1e3a29FF" padding="4" width="100%">
                        <Text class="editor-diff-code">{(*cur).to_owned()}</Text>
                    </Stack>
                });
            }
            out.push(foundation_ui_runtime::html! {
                <Stack id="diff-conflict-incoming-bar" class="color-fill-e3ebfaFF-303e56FF" axis="horizontal" align="center" spacing="8" padding="6" width="100%">
                    <Text class="kit-alert-heading kit-menu-small">{"Incoming change"}</Text>
                    <Text class="kit-menu-muted kit-menu-small">{"retry-backoff"}</Text>
                </Stack>
            });
            for (idx, (_, inc, _)) in conflicts.iter().enumerate() {
                out.push(foundation_ui_runtime::html! {
                    <Stack id={format!("diff-conflict-inc-{idx}")} class="color-fill-e3ebfaFF-303e56FF" padding="4" width="100%">
                        <Text class="editor-diff-code">{(*inc).to_owned()}</Text>
                    </Stack>
                });
            }
        } else {
            let banner = match self.doc.choice {
                Choice::Current => "Accepted current change",
                Choice::Incoming => "Accepted incoming change",
                Choice::Both => "Accepted both changes",
                Choice::Unresolved => unreachable!(),
            };
            let undo =
                sample_actions::button::<SERVER, Samples<SERVER>>("Diff", "conflict-undo", "Undo")
                    .with_utility_classes("kit-menu-button toolbar-item-xsmall")
                    .render(true);
            out.push(foundation_ui_runtime::html! {
                <Stack id="diff-conflict-resolved-bar" class="color-fill-f5f5f5FF-262626FF" axis="horizontal" align="center" spacing="8" padding="6" width="100%">
                    <Text id="diff-conflict-status" class="kit-menu-muted kit-menu-small">{banner}</Text>
                    <Stack class="kit-combo-fill"/>
                    {undo}
                </Stack>
            });
            let mut line_no = 0usize;
            let resolved_blocks: Vec<Vec<&str>> = conflicts
                .iter()
                .map(|(_, _, pair)| pair.resolved(self.doc.choice))
                .collect();
            let count = if self.doc.choice == Choice::Both {
                2
            } else {
                1
            };
            for pass in 0..count {
                for block in &resolved_blocks {
                    if let Some(line) = block.get(pass) {
                        line_no += 1;
                        out.push(foundation_ui_runtime::html! {
                            <Stack id={format!("diff-conflict-kept-row-{line_no}")} padding="4" width="100%">
                                <Text id={format!("diff-conflict-kept-{line_no}")} class="editor-diff-code">{(*line).to_owned()}</Text>
                            </Stack>
                        });
                    }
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

    fn single_row_fill(
        &self,
        side: Option<Side>,
        is_warning: bool,
        selected: bool,
    ) -> &'static str {
        if selected {
            return "color-fill-e3ebfaFF-303e56FF";
        }
        if !self.tint_changed_lines {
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
        reason = "Row renderer maps file, hunk, line numbers, side, text, and inline emphasis"
    )]
    fn render_single_row<const SERVER: bool>(
        &self,
        file_idx: usize,
        hunk_idx: usize,
        row_idx: usize,
        old_num: Option<usize>,
        new_num: Option<usize>,
        side: Option<Side>,
        text: &str,
        inline: Option<Range<usize>>,
    ) -> Html {
        let is_legacy_line_1 = self.example == Example::PullRequest
            && file_idx == 0
            && hunk_idx == 0
            && row_idx == 3
            && side == Some(Side::Old);
        let active_line = new_num.or(old_num).unwrap_or(0);
        let is_current = self.current_change
            == Some(Position {
                file: file_idx,
                line: active_line,
            })
            && side.is_some();

        let is_warning = self.example == Example::PullRequest
            && file_idx == 0
            && side == Some(Side::New)
            && new_num == Some(21);

        let hover = if self.highlight_hovered_line {
            "hover-group dropdown-ghost"
        } else {
            "hover-group"
        };
        let selected = match side {
            Some(side) => self.is_selected(file_idx, side, active_line),
            None => {
                old_num.is_some_and(|n| self.is_selected(file_idx, Side::Old, n))
                    || new_num.is_some_and(|n| self.is_selected(file_idx, Side::New, n))
            }
        };
        let at_selection_end = match side {
            Some(side) => self.is_selection_end(file_idx, side, active_line),
            None => {
                old_num.is_some_and(|n| self.is_selection_end(file_idx, Side::Old, n))
                    || new_num.is_some_and(|n| self.is_selection_end(file_idx, Side::New, n))
            }
        };
        let sel_bg = self.single_row_fill(side, is_warning, selected);

        let old_label = old_num.map_or_else(String::new, |n| n.to_string());
        let new_label = new_num.map_or_else(String::new, |n| n.to_string());
        let target_side = match side {
            Some(Side::Old) => "old",
            _ => "new",
        };
        let code_id = if is_legacy_line_1 {
            "diff-line-1".to_owned()
        } else {
            format!("diff-code-{file_idx}-{target_side}-{active_line}")
        };
        if self.example == Example::LargeFile
            && side.is_none()
            && inline.is_none()
            && !is_current
            && !selected
            && DiffDocument::matches(text, &self.query).is_empty()
        {
            let gutter = format!("{old_label:>4} {new_label:>4}");
            return foundation_ui_runtime::html! {
                <Stack axis="horizontal" spacing="4">
                    <Text class="editor-diff-gutter">{gutter}</Text>
                    <Text id={code_id} class="editor-diff-code">{text.to_owned()}</Text>
                </Stack>
            };
        }
        let old_node = Self::single_gutter::<SERVER>(
            file_idx,
            "old",
            old_num,
            side != Some(Side::New),
            &old_label,
        );
        let new_node = Self::single_gutter::<SERVER>(
            file_idx,
            "new",
            new_num,
            side != Some(Side::Old),
            &new_label,
        );

        let warning_slot = if is_warning {
            Self::render_warning_button::<SERVER>()
        } else {
            foundation_ui_runtime::html! { <Stack width="14" height="14"/> }
        };
        let ind = self.render_indicator(side);
        let code_class = Self::row_code_class(side, is_current);
        let current_mark = is_current.then(|| {
            foundation_ui_runtime::html! {
                <Stack id={format!("{code_id}-current")} class="color-fill-3b82f6FF-60a5faFF" width="2" height="16"/>
            }
        });
        let code = self.render_source_text(&code_id, &code_class, text, inline, side);
        let add_comment = (self.example == Example::PullRequest && active_line > 0).then(|| {
            Self::render_hover_comment_button::<SERVER>(
                file_idx,
                target_side,
                active_line,
                at_selection_end,
                "kit-diff-add-unified",
            )
        });
        let row_id = format!("diff-row-{file_idx}-{hunk_idx}-{row_idx}-{target_side}");
        let row_class = format!("{sel_bg} {hover}");
        let mut row = foundation_ui_runtime::html! {
            <Stack id={row_id} class={row_class} axis="horizontal" align="center" spacing="4" width="100%">
                <Stack width="10"/>
                {old_node}
                <Stack width="8"/>
                {new_node}
                {warning_slot}
                {ind}
                {current_mark}
                {code}
                {add_comment}
            </Stack>
        };
        if !self.wrap_long_lines {
            row.attributes.push(("height".into(), "21".into()));
        }
        row
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "Split row renders both sides with aligned gutters and inline highlights"
    )]
    fn render_split_pair<const SERVER: bool>(
        &self,
        file_idx: usize,
        hunk_idx: usize,
        row_idx: usize,
        old_num: Option<usize>,
        new_num: Option<usize>,
        left: Option<(Option<Side>, &str)>,
        right: Option<(Option<Side>, &str)>,
        inline: (Option<Range<usize>>, Option<Range<usize>>),
    ) -> Html {
        let pane_bg = |side: Option<Side>, warning: bool, selected: bool| {
            if selected {
                "color-fill-e3ebfaFF-303e56FF"
            } else if !self.tint_changed_lines {
                "color-fill-ffffffFF-171717FF"
            } else if warning {
                "color-fill-e2e8b8FF-3a3b1eFF"
            } else {
                match side {
                    Some(Side::Old) => "color-fill-fae6e7FF-3f2024FF",
                    Some(Side::New) => "color-fill-e2f7e8FF-1e3a29FF",
                    None => "color-fill-ffffffFF-171717FF",
                }
            }
        };
        let is_warning = self.example == Example::PullRequest
            && file_idx == 0
            && new_num == Some(21)
            && right.is_some_and(|(s, _)| s == Some(Side::New));
        let old_selected = old_num.is_some_and(|line| self.is_selected(file_idx, Side::Old, line));
        let new_selected = new_num.is_some_and(|line| self.is_selected(file_idx, Side::New, line));
        let old_bg = pane_bg(left.and_then(|(s, _)| s), false, old_selected);
        let new_bg = pane_bg(right.and_then(|(s, _)| s), is_warning, new_selected);
        let hover = if self.highlight_hovered_line {
            "hover-group dropdown-ghost"
        } else {
            "hover-group"
        };

        let (left_mark, left_node) = match left {
            Some((side, text)) => {
                let id = if self.example == Example::PullRequest
                    && file_idx == 0
                    && hunk_idx == 0
                    && row_idx == 3
                    && side == Some(Side::Old)
                {
                    "diff-line-1".to_owned()
                } else {
                    format!("diff-code-{file_idx}-old-{}", old_num.unwrap_or(0))
                };
                self.render_split_code(file_idx, old_num, side, text, inline.0, &id)
            }
            None => (None, None),
        };
        let (right_mark, right_node) = match right {
            Some((side, text)) => {
                let id = format!("diff-code-{file_idx}-new-{}", new_num.unwrap_or(0));
                self.render_split_code(file_idx, new_num, side, text, inline.1, &id)
            }
            None => (None, None),
        };

        let old_gutter = Self::split_gutter::<SERVER>(file_idx, "old", old_num);
        let new_gutter = Self::split_gutter::<SERVER>(file_idx, "new", new_num);

        let warning_btn = is_warning.then(Self::render_warning_button::<SERVER>);
        let old_ind = self.render_indicator(left.and_then(|(s, _)| s));
        let new_ind = self.render_indicator(right.and_then(|(s, _)| s));
        let old_comment = self.split_comment_button::<SERVER>(file_idx, Side::Old, old_num, false);
        let new_comment =
            self.split_comment_button::<SERVER>(file_idx, Side::New, new_num, is_warning);
        let row_id = format!("diff-split-{file_idx}-{hunk_idx}-{row_idx}");
        let mut row = foundation_ui_runtime::html! {
            <Stack id={row_id} axis="horizontal" width="100%" spacing="1">
                <Stack id={format!("diff-split-left-{file_idx}-{hunk_idx}-{row_idx}")} class={format!("example-notice-body {old_bg} {hover}")} axis="horizontal" align="center" spacing="4">
                    {old_gutter}
                    {old_ind}
                    {left_mark}
                    {left_node}
                    {old_comment}
                </Stack>
                <Stack id={format!("diff-split-right-{file_idx}-{hunk_idx}-{row_idx}")} class={format!("example-notice-body {new_bg} {hover}")} axis="horizontal" align="center" spacing="4">
                    {new_gutter}
                    {warning_btn}
                    {new_ind}
                    {right_mark}
                    {right_node}
                    {new_comment}
                </Stack>
            </Stack>
        };
        if !self.wrap_long_lines {
            row.attributes.push(("height".into(), "21".into()));
        }
        row
    }

    fn single_gutter<const SERVER: bool>(
        file_idx: usize,
        side: &str,
        num: Option<usize>,
        interactive: bool,
        label: &str,
    ) -> Html {
        if let Some(n) = num.filter(|_| interactive) {
            let cmd = format!("select-{file_idx}-{side}-{n}");
            sample_actions::button::<SERVER, Samples<SERVER>>("Diff", &cmd, label.to_owned())
                .with_utility_classes(format!(
                    "co-action button-inline-medium editor-diff-gutter shortcut-mod-c-{COPY_ID} shortcut-mod-a-diff-select-all"
                ))
                .render(true)
        } else {
            foundation_ui_runtime::html! { <Text class="editor-diff-gutter">{label.to_owned()}</Text> }
        }
    }

    fn split_gutter<const SERVER: bool>(file_idx: usize, side: &str, num: Option<usize>) -> Html {
        if let Some(n) = num {
            let cmd = format!("select-{file_idx}-{side}-{n}");
            sample_actions::button::<SERVER, Samples<SERVER>>("Diff", &cmd, n.to_string())
                .with_utility_classes(format!(
                    "co-action button-inline-medium editor-diff-gutter shortcut-mod-c-{COPY_ID} shortcut-mod-a-diff-select-all"
                ))
                .render(true)
        } else {
            foundation_ui_runtime::html! { <Text class="editor-diff-gutter">{""}</Text> }
        }
    }

    fn render_split_code(
        &self,
        file_idx: usize,
        num: Option<usize>,
        side: Option<Side>,
        text: &str,
        inline: Option<Range<usize>>,
        id: &str,
    ) -> (Option<Html>, Option<Html>) {
        let is_cur = self.current_change
            == Some(Position {
                file: file_idx,
                line: num.unwrap_or(0),
            })
            && side.is_some();
        let class = Self::row_code_class(side, is_cur);
        let mark = is_cur.then(|| {
            foundation_ui_runtime::html! {
                <Stack id={format!("{id}-current")} class="color-fill-3b82f6FF-60a5faFF" width="2" height="16"/>
            }
        });
        (
            mark,
            Some(self.render_source_text(id, &class, text, inline, side)),
        )
    }

    fn split_comment_button<const SERVER: bool>(
        &self,
        file_idx: usize,
        side: Side,
        num: Option<usize>,
        is_warning: bool,
    ) -> Option<Html> {
        let line = (self.example == Example::PullRequest)
            .then_some(num)
            .flatten()?;
        let side_name = if side == Side::Old { "old" } else { "new" };
        let placement = if is_warning {
            "kit-diff-add-split-warn"
        } else {
            "kit-diff-add-split"
        };
        let at_end = self.is_selection_end(file_idx, side, line);
        Some(Self::render_hover_comment_button::<SERVER>(
            file_idx, side_name, line, at_end, placement,
        ))
    }

    fn render_hover_comment_button<const SERVER: bool>(
        file_idx: usize,
        side: &str,
        line: usize,
        always_visible: bool,
        placement_class: &str,
    ) -> Html {
        let mut icon = Icon::new(
            format!("diff-add-comment-{file_idx}-{side}-{line}-icon"),
            "",
        )
        .with_utility_classes("icon-tint kit-diff-add-icon")
        .render("/explorer-media/plus.svg");
        icon.attributes.extend([
            ("width".into(), "12".into()),
            ("height".into(), "12".into()),
        ]);
        let button = sample_actions::button::<SERVER, Samples<SERVER>>(
            "Diff",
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
        foundation_ui_runtime::html! {
            <Stack class={wrapper_class}>{button}</Stack>
        }
    }

    fn render_warning_button<const SERVER: bool>() -> Html {
        let mut icon = Icon::new("diff-warning-line-21-icon", "Possible overflow")
            .with_utility_classes("icon-tint kit-menu-ink")
            .render("/explorer-media/triangle-alert.svg");
        icon.attributes.extend([
            ("width".into(), "14".into()),
            ("height".into(), "14".into()),
        ]);
        sample_actions::button::<SERVER, Samples<SERVER>>(
            "Diff",
            "warning-line-21",
            "Possible overflow",
        )
        .with_utility_classes("co-action co-square button-inline-medium kit-diff-warning-btn")
        .render_with_content(icon, true)
    }

    fn render_indicator(&self, side: Option<Side>) -> Html {
        match (self.indicator, side) {
            (ChangeIndicator::Signs, Some(Side::Old)) => foundation_ui_runtime::html! {
                <Text class="diff-sign kit-alert-error">{"−"}</Text>
            },
            (ChangeIndicator::Signs, Some(Side::New)) => foundation_ui_runtime::html! {
                <Text class="diff-sign kit-alert-success">{"+"}</Text>
            },
            (ChangeIndicator::Bars, Some(Side::Old)) => foundation_ui_runtime::html! {
                <Stack class="color-fill-ef4444FF-ef4444FF" width="3" height="20"/>
            },
            (ChangeIndicator::Bars, Some(Side::New)) => foundation_ui_runtime::html! {
                <Stack class="color-fill-22c55eFF-22c55eFF" width="3" height="20"/>
            },
            _ => foundation_ui_runtime::html! {
                <Stack width="14" height="20"/>
            },
        }
    }

    fn render_source_text(
        &self,
        id: &str,
        base_class: &str,
        text: &str,
        inline: Option<Range<usize>>,
        side: Option<Side>,
    ) -> Html {
        let matches = DiffDocument::matches(text, &self.query);
        let code_class = if self.wrap_long_lines {
            format!("{base_class} example-notice-body editor-font-menlo editor-font-13")
        } else {
            format!("{base_class} editor-diff-code")
        };
        if matches.is_empty() && inline.is_none() {
            return foundation_ui_runtime::html! {
                <Text id={id.to_owned()} class={code_class}>{text.to_owned()}</Text>
            };
        }
        let inline_bg = match side {
            Some(Side::Old) => "color-fill-f5aeafFF-632b30FF",
            _ => "color-fill-a2da97FF-295b3cFF",
        };
        let stack_class = code_class;
        let seg_class = if self.wrap_long_lines {
            "editor-font-menlo editor-font-13 example-notice-body"
        } else {
            "editor-font-menlo editor-font-13"
        };
        if !matches.is_empty() {
            let mut segments = Vec::new();
            let mut pos = 0usize;
            for (m_idx, range) in matches.into_iter().enumerate() {
                if range.start > pos {
                    segments.push(foundation_ui_runtime::html! {
                        <Text id={format!("{id}-seg-{m_idx}")} class={seg_class}>{text[pos..range.start].to_owned()}</Text>
                    });
                }
                segments.push(foundation_ui_runtime::html! {
                    <Text id={format!("{id}-match-{m_idx}")} class={format!("{seg_class} color-fill-eab30855-eab30855")}>{text[range.clone()].to_owned()}</Text>
                });
                pos = range.end;
            }
            if pos < text.len() {
                segments.push(foundation_ui_runtime::html! {
                    <Text id={format!("{id}-seg-end")} class={seg_class}>{text[pos..].to_owned()}</Text>
                });
            }
            return foundation_ui_runtime::html! {
                <Stack id={id.to_owned()} class={stack_class} axis="horizontal" align="center" spacing="0">
                    {segments}
                </Stack>
            };
        }
        let range = inline.expect("Checked inline range");
        let before = &text[..range.start];
        let mid = &text[range.clone()];
        let after = &text[range.end..];
        let mut children = Vec::new();
        if !before.is_empty() {
            children.push(foundation_ui_runtime::html! {
                <Text id={format!("{id}-seg-before")} class={seg_class}>{before.to_owned()}</Text>
            });
        }
        children.push(foundation_ui_runtime::html! {
            <Text id={format!("{id}-inline")} class={format!("{seg_class} {inline_bg}")}>{mid.to_owned()}</Text>
        });
        if !after.is_empty() {
            children.push(foundation_ui_runtime::html! {
                <Text id={format!("{id}-seg-after")} class={seg_class}>{after.to_owned()}</Text>
            });
        }
        foundation_ui_runtime::html! {
            <Stack id={id.to_owned()} class={stack_class} axis="horizontal" align="center" spacing="0">
                {children}
            </Stack>
        }
    }

    fn render_notes<const SERVER: bool>(
        &self,
        file_idx: usize,
        side: Side,
        line: usize,
    ) -> Vec<Html> {
        self.doc
            .notes
            .iter()
            .enumerate()
            .filter(|(_, note)| note.span.file == file_idx && note.span.side == side && note.span.end == line)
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
                let btn = sample_actions::button::<SERVER, Samples<SERVER>>(
                    "Diff",
                    &action_cmd,
                    action_label,
                )
                .with_utility_classes("co-action button-inline-medium")
                .render(true);
                let body_node = body.map(|text| {
                    foundation_ui_runtime::html! {
                        <Text id={format!("diff-review-{idx}-body")} class="kit-carousel-report">{text}</Text>
                    }
                });
                let mut card = foundation_ui_runtime::html! {
                    <Stack id={format!("diff-review-{idx}")} class="diff-review-card" padding="12" spacing="14" width="100%">
                        <Stack axis="horizontal" align="center" spacing="8" width="100%">
                            <Text id={format!("diff-review-{idx}-author")} class="co-heading">{ "Alex" }</Text>
                            <Text id={format!("diff-review-{idx}-status")} class="kit-menu-muted kit-menu-small">{status_label}</Text>
                            <Stack class="kit-combo-fill"/>
                            {btn}
                            <Stack width="12"/>
                        </Stack>
                        {body_node}
                    </Stack>
                };
                if !note.resolved {
                    card.attributes.push(("height".into(), "80".into()));
                }
                card
            })
            .collect()
    }

    fn render_actions_bar<const SERVER: bool>(&self) -> Html {
        let add_comment = sample_actions::button::<SERVER, Samples<SERVER>>(
            "Diff",
            "add-comment-21",
            "Add comment",
        )
        .with_utility_classes("kit-menu-button toolbar-item-xsmall")
        .render(true);
        let select_all =
            sample_actions::button::<SERVER, Samples<SERVER>>("Diff", "select-all", "Select all")
                .with_utility_classes("kit-menu-button toolbar-item-xsmall")
                .render(true);
        let selected = self.doc.selected_text().unwrap_or_default();
        let copy = Clipboard::new(COPY_ID, "Copy selected source", field_action::<SERVER>())
            .render(selected);
        foundation_ui_runtime::html! {
            <Stack id="diff-actions-bar" class="kit-combo-commands editor-gutter-actions" axis="horizontal" align="center" spacing="8" width="100%">
                {add_comment}{select_all}{copy}
            </Stack>
        }
    }

    fn render_hidden_controls<const SERVER: bool>(ctx: &Ctx) -> Html {
        let mut unchanged = control::<SERVER>(
            "Diff",
            "unchanged",
            foundation_i18n::text!(ctx, "Load an unchanged file"),
        );
        unchanged.attributes.push(("hidden".into(), "true".into()));
        let mut reset =
            control::<SERVER>("Diff", "reset", foundation_i18n::text!(ctx, "Reset sample"));
        reset.attributes.push(("hidden".into(), "true".into()));
        foundation_ui_runtime::html! {
            <Stack id="diff-workflow-controls" hidden="true">
                {unchanged}{reset}
            </Stack>
        }
    }

    fn inline_ranges(&self, old: &str, new: &str) -> (Option<Range<usize>>, Option<Range<usize>>) {
        match self.inline_mode {
            InlineMode::WholeLines => (None, None),
            InlineMode::Characters => char_diff(old, new),
            InlineMode::Words => word_diff(old, new),
        }
    }

    fn is_selected(&self, file: usize, side: Side, line: usize) -> bool {
        let Some(span) = self.doc.selection else {
            return false;
        };
        let (first, last) = (span.anchor.min(span.end), span.anchor.max(span.end));
        span.file == file && span.side == side && (first..=last).contains(&line)
    }

    fn is_selection_end(&self, file: usize, side: Side, line: usize) -> bool {
        let Some(span) = self.doc.selection else {
            return false;
        };
        let last = span.anchor.max(span.end);
        span.file == file && span.side == side && last == line
    }
}

pub(super) fn owns_field<T>(document: &Document, site: Site, event: &Interaction<T>) -> bool {
    [
        SEARCH_ID,
        COPY_ID,
        SWITCH_TINT_ID,
        SWITCH_HOVER_ID,
        SWITCH_WRAP_ID,
    ]
    .into_iter()
    .any(|name| site.owns(document, name, event))
}

pub(super) fn field<const SERVER: bool, T>(
    ctx: &ActionContext,
    document: &mut Document,
    event: &Interaction<T>,
) -> ActionResult {
    let site = Site::for_panel(document, "Diff")?;
    if matches!(event.event_name.as_str(), "change" | "submit")
        && site.owns(document, SEARCH_ID, event)
    {
        document
            .panel_state
            .messages
            .diff_gallery
            .query
            .clone_from(&event.input_value);
        return site.replace::<SERVER>(ctx, document, "Diff");
    }
    if event.event_name == "change" {
        if site.owns(document, SWITCH_TINT_ID, event) {
            let gallery = &mut document.panel_state.messages.diff_gallery;
            gallery.tint_changed_lines = !gallery.tint_changed_lines;
            return site.replace::<SERVER>(ctx, document, "Diff");
        }
        if site.owns(document, SWITCH_HOVER_ID, event) {
            let gallery = &mut document.panel_state.messages.diff_gallery;
            gallery.highlight_hovered_line = !gallery.highlight_hovered_line;
            return site.replace::<SERVER>(ctx, document, "Diff");
        }
        if site.owns(document, SWITCH_WRAP_ID, event) {
            let gallery = &mut document.panel_state.messages.diff_gallery;
            gallery.wrap_long_lines = !gallery.wrap_long_lines;
            return site.replace::<SERVER>(ctx, document, "Diff");
        }
    }
    if matches!(event.event_name.as_str(), "tap" | "click") && site.owns(document, COPY_ID, event) {
        return Ok(());
    }
    Err(input_error("Use a named diff control"))
}

fn option_cmd<const SERVER: bool>(command: &str, label: &str, checked: Option<bool>) -> MenuEntry {
    let mut cmd = MenuCommand::new(
        sample_actions::name("Diff", command),
        label.to_owned(),
        sample_actions::action::<SERVER, Samples<SERVER>>(),
        sample_actions::value("Diff", command),
    );
    if let Some(state) = checked {
        cmd = cmd.with_checked(state);
    }
    if SERVER {
        cmd = cmd.with_action_state();
    }
    MenuEntry::Command(cmd)
}

fn switch_row<const SERVER: bool>(id: &'static str, label: &'static str, checked: bool) -> Html {
    let mut toggle = Switch::new(id, label, field_action::<SERVER>()).without_label();
    if SERVER {
        toggle = toggle.with_action_state();
    }
    let switch_html = toggle.render(SwitchState {
        checked,
        enabled: true,
    });
    foundation_ui_runtime::html! {
        <Stack class="kit-menu-row" axis="horizontal" align="center" spacing="8" width="100%">
            <Text class="kit-menu-ink">{label}</Text>
            <Stack class="kit-combo-fill"/>
            {switch_html}
        </Stack>
    }
}

fn arrow_icon(id: &str, up: bool) -> Html {
    let commands = if up {
        vec![
            DrawingCommand::Move([0.5, 0.79]),
            DrawingCommand::Line([0.5, 0.21]),
            DrawingCommand::Move([0.21, 0.5]),
            DrawingCommand::Line([0.5, 0.21]),
            DrawingCommand::Line([0.79, 0.5]),
        ]
    } else {
        vec![
            DrawingCommand::Move([0.5, 0.21]),
            DrawingCommand::Line([0.5, 0.79]),
            DrawingCommand::Move([0.79, 0.5]),
            DrawingCommand::Line([0.5, 0.79]),
            DrawingCommand::Line([0.21, 0.5]),
        ]
    };
    let mut icon = Icon::new(id.to_owned(), "")
        .with_utility_classes("icon-tint kit-menu-ink")
        .render_inline(vec![DrawingMark {
            name: id.into(),
            color: 0x1717_17FF,
            stroke_width: 0.083,
            commands,
        }])
        .expect("Arrow drawing uses valid unit coordinates");
    icon.attributes.extend([
        ("width".into(), "14".into()),
        ("height".into(), "14".into()),
    ]);
    icon
}

fn char_diff(old: &str, new: &str) -> (Option<Range<usize>>, Option<Range<usize>>) {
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

fn word_diff(old: &str, new: &str) -> (Option<Range<usize>>, Option<Range<usize>>) {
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

fn build_document(example: Example) -> DiffDocument {
    match example {
        Example::PullRequest => pull_request_doc(),
        Example::AddedFile => DiffDocument::new(vec![added_retry_file()]),
        Example::DeletedFile => DiffDocument::new(vec![deleted_retry_file()]),
        Example::Unicode => DiffDocument::new(vec![unicode_file()]),
        Example::LongLines => DiffDocument::new(vec![long_lines_file()]),
        Example::LargeFile => DiffDocument::new(vec![large_file()]),
        Example::RenamedFile => DiffDocument::new(vec![renamed_file()]),
        Example::MissingFinalNewline => DiffDocument::new(vec![missing_newline_file()]),
        Example::FileMode => DiffDocument::new(vec![file_mode_file()]),
        Example::MergeConflict => DiffDocument::new(vec![merge_conflict_file()]),
        Example::SourceFile => DiffDocument::new(vec![source_file()]),
    }
}

fn pull_request_doc() -> DiffDocument {
    let mut modified = File::new(
        "src/retry.rs",
        vec![
            Hunk::new(
                9,
                9,
                "@@ -9,7 +9,7 @@ impl Default for RetryPolicy {",
                vec![
                    Pair::same("impl Default for RetryPolicy {"),
                    Pair::same("    fn default() -> Self {"),
                    Pair::same("        Self {"),
                    Pair::edit(
                        "            max_attempts: 3,",
                        "            max_attempts: 5,",
                    ),
                    Pair::same("            base_delay: Duration::from_millis(100),"),
                    Pair::same("        }"),
                    Pair::same("    }"),
                ],
            ),
            Hunk::new(
                18,
                18,
                "@@ -18,7 +18,7 @@ impl RetryPolicy {",
                vec![
                    Pair::same("impl RetryPolicy {"),
                    Pair::same("    /// Returns the delay before the next attempt."),
                    Pair::same("    pub fn delay(&self, attempt: u32) -> Duration {"),
                    Pair::edit(
                        "        self.base_delay * attempt",
                        "        self.base_delay * 2_u32.pow(attempt.min(6))",
                    ),
                    Pair::same("    }"),
                    Pair::same("}"),
                    Pair::same(""),
                ],
            ),
            Hunk::new(
                29,
                29,
                "@@ -29,4 +29,4 @@ impl RetryPolicy {",
                vec![
                    Pair::same("    /// Whether another request may be attempted."),
                    Pair::same("    pub fn can_retry(&self, attempt: u32) -> bool {"),
                    Pair::edit(
                        "        format!(\"{} attempts\", self.max_attempts)",
                        "        format!(\"Up to {} attempts\", self.max_attempts)",
                    ),
                    Pair::same("    }"),
                ],
            ),
        ],
    );
    "Modified".clone_into(&mut modified.status);

    let mut doc = DiffDocument::new(vec![
        modified,
        added_retry_file(),
        deleted_retry_file(),
        file_mode_file(),
    ]);
    doc.notes.push(Annotation {
        span: Span {
            file: 0,
            side: Side::New,
            anchor: 21,
            end: 21,
        },
        text: "Should callers be able to configure the 6.4-second delay cap?".to_owned(),
        resolved: false,
    });
    doc
}

fn added_retry_file() -> File {
    let mut file = File::new(
        "src/retry.rs",
        vec![Hunk::new(
            1,
            1,
            "@@ -0,0 +1,3 @@",
            vec![
                Pair::added("pub fn retry_delay(attempt: u32) -> u64 {"),
                Pair::added("    100 * 2_u64.pow(attempt.min(6))"),
                Pair::added("}"),
            ],
        )],
    );
    "Added".clone_into(&mut file.status);
    file
}

fn deleted_retry_file() -> File {
    let mut file = File::new(
        "src/legacy_retry.rs",
        vec![Hunk::new(
            1,
            1,
            "@@ -1,3 +0,0 @@",
            vec![
                Pair::Removed("pub fn retry_delay(_: u32) -> u64 {".to_owned()),
                Pair::Removed("    1000".to_owned()),
                Pair::Removed("}".to_owned()),
            ],
        )],
    );
    "Deleted".clone_into(&mut file.status);
    file
}

fn unicode_file() -> File {
    let mut file = File::new(
        "src/greeting.rs",
        vec![Hunk::new(
            1,
            1,
            "@@ -1,6 +1,6 @@",
            vec![
                Pair::edit("// Greeting for every visitor", "// 为每位访客生成问候"),
                Pair::same("pub fn greeting(name: &str) -> String {"),
                Pair::edit(
                    "\tformat!(\"Hello, {name} 👋\")",
                    "\tformat!(\"你好，{name} 🌏\")",
                ),
                Pair::same("}"),
                Pair::same(""),
                Pair::edit("// café: e\u{0301}, 中文，مرحبا", "// café: é, 中文，مرحبا"),
            ],
        )],
    );
    "Modified".clone_into(&mut file.status);
    file
}

fn long_lines_file() -> File {
    let prefix = "const ENDPOINT: &str = \"https://api.example.com/v1/changes?";
    let query = "scope=repository&".repeat(24);
    let mut file = File::new(
        "src/endpoint.rs",
        vec![Hunk::new(
            1,
            1,
            "@@ -1,1 +1,1 @@",
            vec![Pair::edit(
                format!("{prefix}{query}&limit=20\";"),
                format!("{prefix}{query}&limit=100\";"),
            )],
        )],
    );
    "Modified".clone_into(&mut file.status);
    file
}

fn large_file() -> File {
    let rows = (1..=5000)
        .map(|n| match n {
            2500 => Pair::edit(
                format!("entry_{n:04} = enabled"),
                format!("entry_{n:04} = pending"),
            ),
            40 | 4960 => Pair::edit(
                format!("entry_{n:04} = enabled"),
                format!("entry_{n:04} = disabled"),
            ),
            _ => Pair::same(format!("entry_{n:04} = enabled")),
        })
        .collect();
    let mut file = File::new(
        "config/features.conf",
        vec![Hunk::new(1, 1, "@@ -1,5000 +1,5000 @@", rows)],
    );
    "Modified".clone_into(&mut file.status);
    file
}

fn renamed_file() -> File {
    let mut file = File::new("src/retry.rs → src/retry_policy.rs", Vec::new());
    "Renamed".clone_into(&mut file.status);
    file.metadata = vec![
        "similarity index 100%".to_owned(),
        "rename from src/retry.rs".to_owned(),
        "rename to src/retry_policy.rs".to_owned(),
    ];
    file
}

fn missing_newline_file() -> File {
    let mut file = File::new(
        "config/review.conf",
        vec![Hunk::new(
            1,
            1,
            "@@ -0,0 +1,2 @@",
            vec![Pair::added("enabled=true"), Pair::added("limit=100")],
        )],
    );
    "Added".clone_into(&mut file.status);
    file.missing_newline = Some(Side::New);
    file
}

fn file_mode_file() -> File {
    let mut file = File::new("scripts/review.sh", Vec::new());
    "100644 to 100755".clone_into(&mut file.status);
    file.metadata = vec!["old mode 100644".to_owned(), "new mode 100755".to_owned()];
    file
}

fn merge_conflict_file() -> File {
    let mut file = File::new(
        "src/retry.rs",
        vec![Hunk::new(
            1,
            1,
            "@@ -1,2 +1,2 @@",
            vec![
                Pair::conflict("    max_attempts: 5,", "    max_attempts: 3,"),
                Pair::conflict(
                    "    base_delay: Duration::from_millis(100),",
                    "    base_delay: Duration::from_millis(250),",
                ),
            ],
        )],
    );
    "Conflicts".clone_into(&mut file.status);
    file
}

fn source_file() -> File {
    let lines = [
        "use std::time::Duration;",
        "",
        "/// How often a failed request is retried.",
        "pub struct RetryPolicy {",
        "    pub max_attempts: u32,",
        "    pub base_delay: Duration,",
        "}",
        "",
        "impl RetryPolicy {",
        "    /// Returns the delay before the next attempt.",
        "    pub fn delay(&self, attempt: u32) -> Duration {",
        "        self.base_delay * 2_u32.pow(attempt.min(6))",
        "    }",
        "}",
    ];
    let mut file = File::new(
        "src/retry.rs",
        vec![Hunk::new(
            1,
            1,
            "",
            lines.into_iter().map(Pair::same).collect(),
        )],
    );
    "Unchanged".clone_into(&mut file.status);
    file
}

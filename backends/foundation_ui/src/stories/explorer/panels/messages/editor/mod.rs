//! Explore Rust code, decorations, and completion matches in one editor.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use crate::components::{
    editor::{
        completion_binding_classes, completion_query, decoration_mark_class, folded_line_class,
        rust_folds, track_range, CompletionMatchMode, CompletionState, CompletionSuggestion,
        CODE_EDITOR_CLASS, DECORATED_EDITOR_CLASS,
    },
    menus::{Menu, MenuCommand, MenuEntry, MenuPopupPlacement},
    messages::Editor,
};
use foundation_ui_runtime::{
    action::{ActionError, ActionResult, Context, Interaction},
    view::template_types::{Html, HtmlText},
};

use crate::stories::explorer::document::{input_error, Document};

use super::{control, field_action, sample_actions, Samples, Site, Update};

pub(super) const SOURCE: &str = include_str!("editor_preview.rs");

const DECORATIONS: &str = "Decoration styles\nColor highlights important text.\nItalic adds emphasis.\nUnderline marks review text.\n\nFill: marks a tracked range.\n\nFrame: outlines a tracked range.\n\nAdded: a line background and a gutter icon.\nRemoved: asked again on every frame.\nBookmark: a gutter icon alone.";
const COMPLETIONS: [&str; 6] = [
    "flag",
    "profile",
    "file_loader",
    "fallback",
    "dialog_log",
    "catalog",
];
const FAMILIES: [(&str, &str, &str); 4] = [
    ("font-default", "Theme default", ""),
    ("font-menlo", "Menlo", "editor-font-menlo"),
    ("font-consolas", "Consolas", "editor-font-consolas"),
    ("font-monaco", "Monaco", "editor-font-monaco"),
];
const SIZES: [(&str, &str, &str); 4] = [
    ("font-size-11", "11", "editor-font-11"),
    ("font-size-13", "13", "editor-font-13"),
    ("font-size-16", "16", "editor-font-16"),
    ("font-size-20", "20", "editor-font-20"),
];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum Tab {
    #[default]
    Code,
    Decorations,
    Completions,
}

impl Tab {
    const ALL: [Self; 3] = [Self::Code, Self::Decorations, Self::Completions];

    const fn command(self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Decorations => "decorations",
            Self::Completions => "completions",
        }
    }

    const fn field(self) -> &'static str {
        match self {
            Self::Code => "editor-content",
            Self::Decorations => "editor-decoration-content",
            Self::Completions => "editor-completion-content",
        }
    }

    fn label(self, ctx: &Ctx) -> HtmlText {
        match self {
            Self::Code => foundation_i18n::text!(ctx, "Code").into(),
            Self::Decorations => foundation_i18n::text!(ctx, "Decorations").into(),
            Self::Completions => foundation_i18n::text!(ctx, "Completions").into(),
        }
    }
}

fn highlight_command(mode: CompletionMatchMode) -> &'static str {
    match mode {
        CompletionMatchMode::Prefix => "highlight-prefix",
        CompletionMatchMode::Contains => "highlight-contains",
        CompletionMatchMode::Characters => "highlight-characters",
    }
}

fn highlight_label(mode: CompletionMatchMode, ctx: &Ctx) -> HtmlText {
    match mode {
        CompletionMatchMode::Prefix => foundation_i18n::text!(ctx, "Prefix").into(),
        CompletionMatchMode::Contains => foundation_i18n::text!(ctx, "Contains").into(),
        CompletionMatchMode::Characters => foundation_i18n::text!(ctx, "Characters").into(),
    }
}

#[derive(Debug)]
pub(super) struct State {
    active: Tab,
    buffers: [String; 3],
    marks: Vec<(&'static str, &'static str, std::ops::Range<usize>)>,
    family: usize,
    size: usize,
    completion: CompletionState,
    options: bool,
    readonly: bool,
    folded: BTreeSet<usize>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            active: Tab::Code,
            marks: [
                ("notice", "Decoration styles"),
                ("color", "Color"),
                ("italic", "Italic"),
                ("underline", "Underline"),
                ("fill", "marks a tracked range."),
                ("frame", "outlines a tracked range."),
                ("plus", "Added:"),
                ("minus", "Removed:"),
                ("star", "Bookmark:"),
            ]
            .into_iter()
            .map(|(role, content)| {
                let start = DECORATIONS
                    .find(content)
                    .expect("The sample contains the marked text");
                (role, content, start..start + content.len())
            })
            .collect(),
            buffers: [SOURCE.into(), DECORATIONS.into(), String::new()],
            family: 0,
            size: 1,
            completion: CompletionState::new(),
            options: false,
            readonly: false,
            folded: BTreeSet::new(),
        }
    }
}

impl State {
    fn suggestions(&self) -> Vec<CompletionSuggestion<'static>> {
        self.completion.suggestions(
            self.buffer(),
            &COMPLETIONS,
            self.active == Tab::Completions && !self.readonly,
        )
    }

    fn buffer(&self) -> &str {
        &self.buffers[self.active as usize]
    }
}

pub(super) fn change(state: &mut State, command: &str) -> Result<Update, ErrorTrace<ActionError>> {
    if let Some(tab) = Tab::ALL.into_iter().find(|tab| tab.command() == command) {
        state.active = tab;
        state.options = false;
        return Ok(Update::Replace);
    }
    if let Some(index) = FAMILIES.iter().position(|(name, _, _)| *name == command) {
        state.family = index;
        state.options = false;
        return Ok(Update::Replace);
    }
    if let Some(index) = SIZES.iter().position(|(name, _, _)| *name == command) {
        state.size = index;
        state.options = false;
        return Ok(Update::Replace);
    }
    if let Some(mode) = CompletionMatchMode::ALL
        .into_iter()
        .find(|mode| highlight_command(*mode) == command)
    {
        state.completion.set_mode(mode);
        state.options = false;
        return Ok(Update::Replace);
    }

    match command {
        "options" => state.options = !state.options,
        "dismiss" | "up" | "down" => {
            let count = state.suggestions().len();
            if count == 0 {
                return Err(input_error("Open the completion list"));
            }
            match command {
                "up" => {
                    state.completion.move_up(count);
                }
                "down" => {
                    state.completion.move_down(count);
                }
                _ => state.completion.dismiss(),
            }
        }
        "readonly" => {
            state.readonly = !state.readonly;
            state.options = false;
        }
        "reset" => *state = State::default(),
        fold if fold.starts_with("fold-") => {
            let line = fold[5..]
                .parse::<usize>()
                .map_err(|_| input_error("Choose a foldable source line"))?;
            if state.active != Tab::Code
                || !rust_folds(state.buffer())
                    .iter()
                    .any(|fold| fold.first_line == line)
            {
                return Err(input_error("Choose a foldable source line"));
            }
            if !state.folded.remove(&line) {
                state.folded.insert(line);
            }
            state.options = false;
        }
        completion if completion.starts_with("complete-") => {
            let word = &completion[9..];
            let enabled = state.active == Tab::Completions && !state.readonly;
            let active = state.active as usize;
            if !state
                .completion
                .accept(&mut state.buffers[active], &COMPLETIONS, word, enabled)
            {
                return Err(input_error("Choose an available completion"));
            }
        }
        _ => return Err(input_error("Choose an Editor option")),
    }
    Ok(Update::Replace)
}

pub(super) fn field<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    let site = Site::for_panel(document, "Editor").ok()?;
    let active = document.panel_state.messages.editor.active;
    let name = active.field();
    if !matches!(event.event_name.as_str(), "change" | "submit")
        || !site.owns(document, name, event)
    {
        return None;
    }
    let state = &mut document.panel_state.messages.editor;
    if state.readonly {
        return Some(Err(input_error("Enable editing before changing the text")));
    }
    if active == Tab::Decorations {
        let before = &state.buffers[active as usize];
        for (_, original, range) in &mut state.marks {
            let removed = range.start == range.end;
            *range = track_range(before, &event.input_value, range.clone());
            if removed {
                // Undo can restore several deleted marks with one insertion.
                let start = DECORATIONS
                    .find(*original)
                    .expect("The sample contains the marked text");
                let restored = track_range(
                    DECORATIONS,
                    &event.input_value,
                    start..start + original.len(),
                );
                if event.input_value.get(restored.clone()) == Some(*original) {
                    *range = restored;
                }
            }
        }
    }
    state.buffers[active as usize].clone_from(&event.input_value);
    state.completion.reset_on_edit();
    if active == Tab::Code {
        let folds = rust_folds(state.buffer());
        state
            .folded
            .retain(|line| folds.iter().any(|fold| fold.first_line == *line));
    }
    Some(if active == Tab::Completions {
        site.replace::<SERVER>(ctx, document, "Editor")
    } else {
        site.refresh::<SERVER>(ctx, document, "Editor", &[name])
    })
}

pub(super) fn view<const SERVER: bool>(state: &State, ctx: &Ctx, site: Site) -> Html {
    let tabs: Vec<_> = Tab::ALL
        .into_iter()
        .map(|tab| {
            sample_actions::with_class(
                item::<SERVER>(tab.command(), tab.label(ctx), tab == state.active),
                "editor-tab",
            )
        })
        .collect();
    let options = sample_actions::with_class(
        control::<SERVER>("Editor", "options", foundation_i18n::text!(ctx, "Options")),
        "editor-options",
    );
    let menu = state.options.then(|| render_options::<SERVER>(state, ctx));
    let folds: Vec<_> = if state.active == Tab::Code {
        rust_folds(state.buffer())
            .into_iter()
            .map(|fold| {
                let folded = state.folded.contains(&fold.first_line);
                let line = fold.first_line + 1;
                let label = if folded {
                    foundation_i18n::text!(ctx, "Expand line {line}", line = line)
                } else {
                    foundation_i18n::text!(ctx, "Fold line {line}", line = line)
                };
                item::<SERVER>(&format!("fold-{}", fold.first_line), label.into(), folded)
            })
            .collect()
    } else {
        Vec::new()
    };
    let field = render_field::<SERVER>(state, ctx);
    let completion =
        (state.active == Tab::Completions).then(|| render_completions::<SERVER>(state, ctx));
    let field = if matches!(site, Site::Preview) {
        foundation_ui_runtime::html! { <Stack height="156" class="explorer-collection-rail">{field}</Stack> }
    } else {
        field
    };
    foundation_ui_runtime::html! {
        <Stack id="editor-sample" class="editor-diff-comparison editor-sample editor-retain-editor-content editor-retain-editor-decoration-content editor-retain-editor-completion-content">
            <Stack axis="horizontal" class="editor-toolbar">
                <Stack id="editor-tabs" axis="horizontal" class="editor-tabs">{tabs}</Stack>
                {options}
            </Stack>
            {menu}{completion}{field}
            <Stack class="editor-gutter-actions">{folds}</Stack>
        </Stack>
    }
}

fn render_field<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let mut classes = format!(
        "editor-code-surface {} {}",
        FAMILIES[state.family].2, SIZES[state.size].2
    );
    if state.active == Tab::Code {
        classes.push(' ');
        classes.push_str(CODE_EDITOR_CLASS);
        for line in &state.folded {
            write!(classes, " {}", folded_line_class(*line))
                .expect("Writing to a string succeeds");
        }
    }
    if state.active == Tab::Completions {
        classes.push_str(" editor-return-editor-completion-content");
    }
    if let Some(suggestion) = state.suggestions().get(state.completion.highlighted()) {
        write!(
            classes,
            " {}",
            completion_binding_classes(
                "editor-up",
                "editor-down",
                &format!("editor-complete-{}", suggestion.word),
                "editor-dismiss",
            )
        )
        .expect("Writing to a string succeeds");
    }
    if state.active == Tab::Decorations {
        classes.push(' ');
        classes.push_str(DECORATED_EDITOR_CLASS);
        for (name, _, range) in &state.marks {
            if let Some(mark_class) = decoration_mark_class(name, range) {
                write!(classes, " {mark_class}").expect("Writing to a string succeeds");
            }
        }
    }
    let mut editor = Editor::new(
        state.active.field(),
        state.active.label(ctx),
        state.buffer(),
        field_action::<SERVER>(),
    );
    editor.set_read_only(state.readonly);
    editor.render_live(field_action::<SERVER>(), &classes)
}

fn menu_entry<const SERVER: bool>(command: &str, label: HtmlText, selected: bool) -> MenuEntry {
    let mut cmd = MenuCommand::new(
        sample_actions::name("Editor", command),
        label,
        sample_actions::action::<SERVER, Samples<SERVER>>(),
        sample_actions::value("Editor", command),
    )
    .with_checked(selected)
    .with_utility_classes("kit-menu-row kit-menu-checkable");
    if SERVER {
        cmd = cmd.with_action_state();
    }
    MenuEntry::Command(cmd)
}

fn render_options<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let readonly_label = foundation_i18n::text!(ctx, "Readonly").into();
    let family_label = foundation_i18n::text!(ctx, "Font family").into();
    let mut entries = vec![
        menu_entry::<SERVER>("readonly", readonly_label, state.readonly),
        MenuEntry::Separator,
        MenuEntry::Label {
            id: "editor-menu-family-label".into(),
            text: family_label,
        },
    ];
    entries.extend(
        FAMILIES
            .iter()
            .enumerate()
            .map(|(index, (command, label, _))| {
                menu_entry::<SERVER>(command, (*label).into(), state.family == index)
            }),
    );
    entries.push(MenuEntry::Separator);
    entries.push(MenuEntry::Label {
        id: "editor-menu-size-label".into(),
        text: foundation_i18n::text!(ctx, "Font size").into(),
    });
    entries.extend(
        SIZES
            .iter()
            .enumerate()
            .map(|(index, (command, label, _))| {
                menu_entry::<SERVER>(command, (*label).into(), state.size == index)
            }),
    );
    entries.push(MenuEntry::Separator);
    entries.push(MenuEntry::Label {
        id: "editor-menu-highlight-label".into(),
        text: foundation_i18n::text!(ctx, "Completion highlight").into(),
    });
    entries.extend(CompletionMatchMode::ALL.into_iter().map(|mode| {
        menu_entry::<SERVER>(
            highlight_command(mode),
            highlight_label(mode, ctx),
            state.completion.mode() == mode,
        )
    }));
    Menu::popup("editor-menu", entries)
        .with_popup_anchor("editor-options")
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_popup_classes("kit-menu-popup kit-menu-short")
        .with_separator_prefix("editor-menu-sep")
        .render_popup()
}

fn render_completions<const SERVER: bool>(state: &State, _ctx: &Ctx) -> Html {
    let query = completion_query(state.buffer());
    let suggestions: Vec<_> = if query.is_empty() {
        Vec::new()
    } else {
        state
            .suggestions()
            .into_iter()
            .enumerate()
            .map(|(index, suggestion)| {
                let classes = suggestion.match_classes();
                sample_actions::with_class(
                    item::<SERVER>(
                        &format!("complete-{}", suggestion.word),
                        suggestion.word.into(),
                        state.completion.highlighted() == index,
                    ),
                    &format!(
                        "editor-completion-match editor-return-editor-completion-content {classes}"
                    ),
                )
            })
            .collect()
    };
    let commands: Vec<_> = ["up", "down", "dismiss"]
        .into_iter()
        .map(|command| {
            sample_actions::with_class(
                item::<SERVER>(command, command.into(), false),
                "editor-return-editor-completion-content",
            )
        })
        .collect();
    foundation_ui_runtime::html! {
        <Stack id="editor-completion-examples" spacing="4">
            <Stack class="editor-gutter-actions">{commands}</Stack>
            <Text class="kit-menu-muted">Type fl or log to compare highlights.</Text>
            {suggestions}
        </Stack>
    }
}

fn item<const SERVER: bool>(command: &str, label: HtmlText, selected: bool) -> Html {
    sample_actions::button::<SERVER, Samples<SERVER>>("Editor", command, label)
        .with_selected(selected)
        .render(true)
}

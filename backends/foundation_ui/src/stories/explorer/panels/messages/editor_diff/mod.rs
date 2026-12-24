//! Compare the two Kit source revisions in the Explorer.

use std::sync::LazyLock;

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use crate::components::editor_diff::{render_source_comparison, GutterLayout};
use foundation_ui_runtime::{action::ActionError, view::template_types::Html};

use crate::stories::explorer::document::input_error;

use super::{control, editor::SOURCE, sample_actions, Samples, Site, Update};

static MODIFIED: LazyLock<String> = LazyLock::new(|| {
    SOURCE
        .replace("progress: 72.", "progress: 84.")
        .replace(
            "Everything is moving on schedule.",
            "One milestone needs attention before the release can go ahead, and two reviews are still waiting on it.",
        )
        .replace(".gap_3()", ".gap_4()")
});

#[derive(Debug, Default)]
pub(super) struct State {
    gutters: GutterLayout,
    options_open: bool,
}

pub(super) fn change(state: &mut State, command: &str) -> Result<Update, ErrorTrace<ActionError>> {
    match command {
        "options" => state.options_open = !state.options_open,
        "gutters-left" | "gutters-center" => {
            state.gutters.mirrored = command == "gutters-center";
            state.options_open = false;
        }
        "icons-before" => {
            state.gutters.icons_before_numbers = !state.gutters.icons_before_numbers;
            state.options_open = false;
        }
        "reset" => *state = State::default(),
        _ => return Err(input_error("Choose an Editor Diff option")),
    }
    Ok(Update::Replace)
}

pub(super) fn view<const SERVER: bool>(state: &State, ctx: &Ctx, site: Site) -> Html {
    let options = control::<SERVER>(
        "EditorDiff",
        "options",
        foundation_i18n::text!(ctx, "Options"),
    );
    let options = sample_actions::with_class(options, "editor-diff-options");
    let menu = state.options_open.then(|| {
        let item = |command, label, selected| {
            sample_actions::button::<SERVER, Samples<SERVER>>("EditorDiff", command, label)
                .with_selected(selected)
                .render(true)
        };
        let left = item(
            "gutters-left",
            foundation_i18n::text!(ctx, "Both on left"),
            !state.gutters.mirrored,
        );
        let center = item(
            "gutters-center",
            foundation_i18n::text!(ctx, "Facing center"),
            state.gutters.mirrored,
        );
        let icons = item(
            "icons-before",
            foundation_i18n::text!(ctx, "Icons before line numbers"),
            state.gutters.icons_before_numbers,
        );
        let heading = foundation_i18n::text!(ctx, "Gutter layout");
        foundation_ui_runtime::html! {
            <Stack id="editor-diff-menu" class="editor-diff-menu">
                <Text>{heading}</Text>
                {left}{center}
                <Stack class="editor-diff-rule"></Stack>
                {icons}
            </Stack>
        }
    });
    let comparison = render_source_comparison(
        "editor-diff-revision",
        SOURCE,
        &MODIFIED,
        foundation_i18n::text!(ctx, "Original · editor_preview.rs"),
        foundation_i18n::text!(ctx, "Modified · editor_preview.rs"),
        state.gutters,
    );
    let comparison = if matches!(site, Site::Preview) {
        foundation_ui_runtime::html! { <Stack class="explorer-collection-rail" height="156">{comparison}</Stack> }
    } else {
        comparison
    };
    foundation_ui_runtime::html! {
        <Stack id="editor-diff-sample" class="editor-diff-comparison editor-diff-sample">
            <Stack class="editor-diff-toolbar" axis="horizontal">{options}</Stack>
            {menu}
            {comparison}
        </Stack>
    }
}

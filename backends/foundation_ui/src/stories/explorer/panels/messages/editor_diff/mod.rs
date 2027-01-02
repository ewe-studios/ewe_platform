//! Compare the two Kit source revisions in the Explorer.

use std::sync::LazyLock;

use crate::components::{
    editor_diff::{render_source_comparison_for_mobile, GutterLayout},
    menus::{Menu, MenuCommand, MenuEntry, MenuPopupPlacement},
};
use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::ActionError,
    view::template_types::{Html, HtmlText},
};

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
        let entry = |command: &str, label: HtmlText, selected: bool| {
            let mut cmd = MenuCommand::new(
                sample_actions::name("EditorDiff", command),
                label,
                sample_actions::action::<SERVER, Samples<SERVER>>(),
                sample_actions::value("EditorDiff", command),
            )
            .with_checked(selected)
            .with_utility_classes("kit-menu-row kit-menu-checkable");
            if SERVER {
                cmd = cmd.with_action_state();
            }
            MenuEntry::Command(cmd)
        };
        let gutter_heading = foundation_i18n::text!(ctx, "Gutter layout").into();
        let left_label = foundation_i18n::text!(ctx, "Both on left").into();
        let center_label = foundation_i18n::text!(ctx, "Facing center").into();
        let icons_label = foundation_i18n::text!(ctx, "Icons before line numbers").into();
        Menu::popup(
            "editor-diff-menu",
            vec![
                MenuEntry::Label {
                    id: "editor-diff-menu-heading".into(),
                    text: gutter_heading,
                },
                entry("gutters-left", left_label, !state.gutters.mirrored),
                entry("gutters-center", center_label, state.gutters.mirrored),
                MenuEntry::Separator,
                entry(
                    "icons-before",
                    icons_label,
                    state.gutters.icons_before_numbers,
                ),
            ],
        )
        .with_popup_anchor("editor-diff-options")
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_popup_classes("kit-menu-popup kit-menu-short")
        .with_separator_prefix("editor-diff-sep")
        .render_popup()
    });
    let comparison = render_source_comparison_for_mobile(
        "editor-diff-revision",
        SOURCE,
        &MODIFIED,
        foundation_i18n::text!(ctx, "Original · editor_preview.rs"),
        foundation_i18n::text!(ctx, "Modified · editor_preview.rs"),
        state.gutters,
        crate::stories::explorer::document::is_mobile_platform(ctx),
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

//! Keep stable reference identifiers when the user saves or restores the sample.
use super::{button, field, ActionResult, Context, Ctx, Html, Interaction, Site};
use crate::stories::explorer::{
    catalog::replace_sample_target,
    document::{input_error, Document},
};
use crate::components::TextInput;

const EDITOR: &str = "input-token-editor";
const REFS: &str = "input-token-references";
const SAVE: &str = "input-token-save";
const RESTORE: &str = "input-token-restore";
const LOCK: &str = "input-token-readonly";
const DISABLE: &str = "input-token-disabled";

#[derive(Clone, Debug)]
struct Draft {
    text: String,
    references: Vec<(&'static str, std::ops::Range<usize>)>,
}

impl Draft {
    const REGISTERED: [(&'static str, &'static str); 2] =
        [("@Alice", "person:alice"), ("[Image 1]", "image:1")];
}

impl Default for Draft {
    fn default() -> Self {
        let text = String::from("Ask @Alice to review [Image 1]");
        let references = TextInput::resolve_atomic_ranges(&text, &Self::REGISTERED);
        Self { text, references }
    }
}

#[derive(Debug, Default)]
pub(super) struct State {
    draft: Draft,
    saved: Option<Draft>,
    locked: bool,
    disabled: bool,
}

pub(super) fn render<const SERVER: bool>(
    state: &State,
    ctx: &Ctx,
    action: &str,
    size_class: &str,
) -> Html {
    let title = foundation_i18n::text!(ctx, "Inline references");
    let mut editor = field::<SERVER>(EDITOR, title.clone(), action, size_class)
        .with_atomic_ranges(state.draft.references.iter().map(|(_, range)| range.clone()));
    if state.locked {
        editor = editor.read_only();
    }
    let editor = editor.render_enabled(state.draft.text.clone(), !state.disabled);
    let save = button::<SERVER>(SAVE, foundation_i18n::text!(ctx, "Save draft"), action)
        .render(!state.disabled);
    let restore = button::<SERVER>(
        RESTORE,
        foundation_i18n::text!(ctx, "Restore draft"),
        action,
    )
    .render(state.saved.is_some() && !state.disabled && !state.locked);
    let lock = button::<SERVER>(LOCK, foundation_i18n::text!(ctx, "Read only"), action)
        .with_selected(state.locked)
        .render(!state.disabled);
    let disable = button::<SERVER>(DISABLE, foundation_i18n::text!(ctx, "Disabled"), action)
        .with_selected(state.disabled)
        .render(true);
    let references = state
        .draft
        .references
        .iter()
        .map(|(id, _)| *id)
        .collect::<Vec<_>>()
        .join(", ");
    let label = foundation_i18n::text!(ctx, "References");
    foundation_ui_runtime::html! {
        <Stack id="input-tokens" spacing="8">
            <Text class="explorer-detail-label">{title}</Text>{editor}
            <Stack axis="horizontal" spacing="8">{save}{restore}</Stack>
            <Stack axis="horizontal" spacing="8">{lock}{disable}</Stack>
            <Text>{label}</Text><Text id={REFS}>{references}</Text>
        </Stack>
    }
}

pub(super) fn apply<const SERVER: bool, T>(
    site: Site,
    ctx: &Context,
    doc: &mut Document,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    let id = [EDITOR, SAVE, RESTORE, LOCK, DISABLE]
        .into_iter()
        .find(|id| site.owns(doc, id, event))?;
    let state = &mut doc.panel_state.input.tokens;
    match (id, event.event_name.as_str()) {
        (EDITOR, "change") if !state.disabled && !state.locked => {
            state.draft.references =
                TextInput::resolve_atomic_ranges(&event.input_value, &Draft::REGISTERED);
            state.draft.text.clone_from(&event.input_value);
            return Some(site.refresh::<SERVER>(ctx, doc, "Input", &[EDITOR, REFS]));
        }
        (SAVE, "tap" | "click") if !state.disabled => state.saved = Some(state.draft.clone()),
        (RESTORE, "tap" | "click") if !state.locked && !state.disabled => {
            state.draft = state.saved.clone()?;
        }
        (LOCK, "tap" | "click") if !state.disabled => state.locked = !state.locked,
        (DISABLE, "tap" | "click") => state.disabled = !state.disabled,
        _ => return Some(Err(input_error("Use an available reference action"))),
    }
    Some(replace_sample_target::<SERVER>(
        ctx,
        doc,
        "Input",
        site,
        "input-tokens",
    ))
}

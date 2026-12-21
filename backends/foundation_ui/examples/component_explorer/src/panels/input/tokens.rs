//! Keep stable reference identifiers when the user saves or restores the sample.
use super::{button, field, ActionResult, Context, Ctx, Html, Interaction, Site};
use crate::{
    catalog::replace_sample_target,
    document::{input_error, Document},
};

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

impl Default for Draft {
    fn default() -> Self {
        let mut text = String::from("Ask ");
        let person = text.len();
        text.push_str("@Alice");
        let mut references = vec![("person:alice", person..text.len())];
        text.push_str(" to review ");
        let image = text.len();
        text.push_str("[Image 1]");
        references.push(("image:1", image..text.len()));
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

pub(super) fn render<const SERVER: bool>(state: &State, ctx: &Ctx, action: &str) -> Html {
    let title = foundation_i18n::text!(ctx, "Inline references");
    let mut editor = field::<SERVER>(EDITOR, title.clone(), action).with_local_selection();
    for (_, range) in &state.draft.references {
        editor = editor.with_atomic_range(range.clone());
    }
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
            // The sample resolves its two registered labels after each edit, including undo.
            let registered = Draft::default();
            state.draft.references = registered
                .references
                .iter()
                .filter_map(|(id, range)| {
                    let label = &registered.text[range.clone()];
                    let start = event.input_value.find(label)?;
                    Some((*id, start..start + label.len()))
                })
                .collect();
            state.draft.references.sort_by_key(|(_, range)| range.start);
            state.draft.text.clone_from(&event.input_value);
            return Some(site.refresh::<SERVER>(ctx, doc, "Input", &[EDITOR, REFS]));
        }
        (SAVE, "tap") if !state.disabled => state.saved = Some(state.draft.clone()),
        (RESTORE, "tap") if !state.locked && !state.disabled => {
            state.draft = state.saved.clone()?;
        }
        (LOCK, "tap") if !state.disabled => state.locked = !state.locked,
        (DISABLE, "tap") => state.disabled = !state.disabled,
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

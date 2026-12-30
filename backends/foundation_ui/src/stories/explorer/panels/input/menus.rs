//! Named editing commands and field-specific suggestions.
use super::{button, field, ActionResult, Context, Ctx, Html, Interaction, Site};
use crate::stories::explorer::{
    catalog::replace_sample_target,
    document::{input_error, Document},
};
use crate::components::{messages::CLIPBOARD_VALUE_CLASS, overlays::Popover, CancelButton};

const MENU: &str = "input-context";
const OPEN: &str = "input-context-open";
const CUSTOM: &str = "input-context-custom";
const COPY: &str = "input-context-copy";
const PASTE: &str = "input-context-paste";
const LIST: &str = "input-list";
const COMPLETE: &str = "input-completion";
const CLOSE: &str = "input-dismiss";

#[derive(Debug, Default)]
pub(super) struct State {
    editing: String,
    result: String,
    list: String,
    variable: String,
    submitted_list: String,
    submitted_variable: String,
    highlighted: Option<usize>,
    open: Option<&'static str>,
}

fn suggestions(name: &str, value: &str) -> Vec<&'static str> {
    match name {
        LIST => [
            "GPUI Kit",
            "GPUI components",
            "Calendar",
            "Button",
            "Input",
            "Gallery",
        ]
        .into_iter()
        .filter(|label| label.to_lowercase().contains(&value.to_lowercase()))
        .collect(),
        COMPLETE => value.rsplit_once('$').map_or_else(Vec::new, |(_, prefix)| {
            ["$name", "$date", "$email"]
                .into_iter()
                .filter(|label| label[1..].starts_with(prefix))
                .collect()
        }),
        _ => Vec::new(),
    }
}
fn choice(name: &str, i: usize) -> String {
    if name == LIST {
        format!("input-list-match-{i}")
    } else {
        format!("input-completion-choice-{i}")
    }
}
fn popup<const SERVER: bool>(
    anchor: &'static str,
    ctx: &Ctx,
    action: &str,
    items: Vec<Html>,
) -> Option<Html> {
    let close = CancelButton::new(CLOSE, foundation_i18n::text!(ctx, "Cancel"), action.to_owned());
    let close = if SERVER {
        close.with_action_state()
    } else {
        close
    };
    let close = close.render(true);
    let mut menu = Popover::new("input-popup", foundation_i18n::text!(ctx, "Field actions"))
        .with_anchor(anchor);
    menu.open();
    menu.render(
        foundation_ui_runtime::html! { <Stack width="188" spacing="6">{items}{close}</Stack> },
    )
}

fn search<const SERVER: bool>(
    name: &'static str,
    state: &State,
    ctx: &Ctx,
    action: &str,
    size_class: &str,
) -> Html {
    let (title, value) = if name == LIST {
        (
            foundation_i18n::text!(ctx, "Search suggestions"),
            &state.list,
        )
    } else {
        (
            foundation_i18n::text!(ctx, "Type $ to complete a variable"),
            &state.variable,
        )
    };
    let previous = format!("{name}-previous");
    let next = format!("{name}-next");
    let receipt = format!("{name}-submitted");
    let submitted = if name == LIST {
        state.submitted_list.clone()
    } else {
        state.submitted_variable.clone()
    };
    let input = field::<SERVER>(name, title.clone(), action, size_class)
        .with_suggestion_actions(&previous, &next)
        .with_submit(action.to_owned())
        .render(value.clone());
    let options = if state.open == Some(name) {
        let mut items: Vec<Html> = suggestions(name, value)
            .into_iter()
            .enumerate()
            .map(|(index, option)| {
                let button = crate::components::Button::new(
                    choice(name, index),
                    option,
                    action.to_owned(),
                )
                .with_selected(state.highlighted == Some(index))
                .with_utility_classes("menu-item");
                let button = if SERVER {
                    button.with_action_state()
                } else {
                    button
                };
                button.render(true)
            })
            .collect();
        let step = |id: String, label| {
            let button = crate::components::Button::new(id, label, action.to_owned());
            let button = if SERVER {
                button.with_action_state()
            } else {
                button
            };
            button.render(true)
        };
        let up = step(previous, foundation_i18n::text!(ctx, "Previous match"));
        let down = step(next, foundation_i18n::text!(ctx, "Next match"));
        items.extend([up, down]);
        popup::<SERVER>(name, ctx, action, items)
    } else {
        None
    };
    let id = format!("{name}-options");
    let group = format!("{name}-group");
    foundation_ui_runtime::html! {
        <Stack id={group} class="explorer-input-row">
            <Text>{title}</Text>{input}
            <Stack id={id}>{options}<Text id={receipt}>{submitted}</Text></Stack>
        </Stack>
    }
}

pub(super) fn render<const SERVER: bool>(
    state: &State,
    ctx: &Ctx,
    action: &str,
    size_class: &str,
) -> Html {
    let title = foundation_i18n::text!(ctx, "Field with context menu");
    let field = field::<SERVER>(MENU, title.clone(), action, size_class).with_context_menu(OPEN);
    let input = field.render(state.editing.clone());
    let trigger =
        button::<SERVER>(OPEN, foundation_i18n::text!(ctx, "Field actions"), action).render(true);
    let options = if state.open == Some(MENU) {
        let custom = button::<SERVER>(CUSTOM, foundation_i18n::text!(ctx, "Custom action"), action)
            .with_utility_classes("menu-item")
            .render(true);
        let copy = button::<SERVER>(COPY, foundation_i18n::text!(ctx, "Copy"), action)
            .with_utility_classes(format!("menu-item {CLIPBOARD_VALUE_CLASS}"))
            .with_value(state.editing.clone())
            .render(!state.editing.is_empty());
        let paste = field
            .paste_action(
                button::<SERVER>(PASTE, foundation_i18n::text!(ctx, "Paste"), action)
                    .with_utility_classes("menu-item"),
            )
            .render(true);
        popup::<SERVER>(MENU, ctx, action, vec![custom, copy, paste])
    } else {
        None
    };
    let result = state.result.clone();
    let list = search::<SERVER>(LIST, state, ctx, action, size_class);
    let completion = search::<SERVER>(COMPLETE, state, ctx, action, size_class);
    foundation_ui_runtime::html! {
        <Stack spacing="12">
            <Stack class="explorer-input-row">
                <Text>{title}</Text>{input}{trigger}
                <Stack id="input-context-options">{options}<Text id="input-context-status">{result}</Text></Stack>
            </Stack>
            {list}{completion}
        </Stack>
    }
}

pub(super) fn apply<const SERVER: bool, T>(
    site: Site,
    ctx: &Context,
    doc: &mut Document,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    let owns = |id: &str| site.owns(doc, id, event);
    let current = &doc.panel_state.input.menus;
    let tap = matches!(event.event_name.as_str(), "tap" | "click");
    let target = if owns(MENU) && event.event_name == "change" {
        let open = current.open == Some(MENU);
        doc.panel_state
            .input
            .menus
            .editing
            .clone_from(&event.input_value);
        if !open {
            return Some(Ok(()));
        }
        doc.panel_state.input.menus.open = None;
        "input-context-options".to_owned()
    } else if tap && owns(OPEN) {
        doc.panel_state.input.menus.open = Some(MENU);
        "input-context-options".to_owned()
    } else if tap && owns(CLOSE) {
        let anchor = current.open?;
        doc.panel_state.input.menus.open = None;
        format!("{anchor}-options")
    } else if tap && current.open == Some(MENU) && (owns(CUSTOM) || owns(COPY)) {
        let custom = owns(CUSTOM);
        let state = &mut doc.panel_state.input.menus;
        if custom {
            state.result = format!("✓ {}", state.editing);
        }
        state.open = None;
        "input-context-options".to_owned()
    } else if event.event_name == "change" && (owns(LIST) || owns(COMPLETE)) {
        let name = if owns(LIST) { LIST } else { COMPLETE };
        let state = &mut doc.panel_state.input.menus;
        if name == LIST {
            state.list.clone_from(&event.input_value);
        } else {
            state.variable.clone_from(&event.input_value);
        }
        state.highlighted = (name == COMPLETE).then_some(0);
        state.open = (!event.input_value.is_empty()
            && !suggestions(name, &event.input_value).is_empty())
        .then_some(name);
        format!("{name}-options")
    } else if event.event_name == "submit"
        && (owns(LIST) || owns(COMPLETE))
        && (current.highlighted.is_none() || !current.open.is_some_and(owns))
    {
        let name = if owns(LIST) { LIST } else { COMPLETE };
        let state = &mut doc.panel_state.input.menus;
        if name == LIST {
            state.submitted_list.clone_from(&event.input_value);
        } else {
            state.submitted_variable.clone_from(&event.input_value);
        }
        state.open = None;
        state.highlighted = None;
        format!("{name}-options")
    } else {
        return choose_option::<SERVER, _>(site, ctx, doc, event);
    };
    Some(replace_sample_target::<SERVER>(
        ctx, doc, "Input", site, &target,
    ))
}

fn choose_option<const SERVER: bool, T>(
    site: Site,
    ctx: &Context,
    doc: &mut Document,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    let owns = |id: &str| site.owns(doc, id, event);
    let tap = matches!(event.event_name.as_str(), "tap" | "click");
    let current = &doc.panel_state.input.menus;
    let name = current
        .open
        .filter(|name| matches!(*name, LIST | COMPLETE))?;
    let value = if name == LIST {
        &current.list
    } else {
        &current.variable
    };
    let options = suggestions(name, value);
    let previous = format!("{name}-previous");
    let next = format!("{name}-next");
    if tap && !options.is_empty() && (owns(&previous) || owns(&next)) {
        let count = options.len();
        let index = if owns(&previous) {
            current
                .highlighted
                .map_or(count - 1, |i| (i + count - 1) % count)
        } else {
            current.highlighted.map_or(0, |i| (i + 1) % count)
        };
        doc.panel_state.input.menus.highlighted = Some(index);
        return Some(replace_sample_target::<SERVER>(
            ctx,
            doc,
            "Input",
            site,
            &format!("{name}-options"),
        ));
    }
    let choice = if event.event_name == "submit" && owns(name) {
        options.get(current.highlighted?).copied()
    } else if tap {
        options
            .iter()
            .enumerate()
            .find(|(i, _)| owns(&choice(name, *i)))
            .map(|(_, label)| *label)
    } else {
        None
    };
    let choice = choice?;
    let state = &mut doc.panel_state.input.menus;
    if name == LIST {
        choice.clone_into(&mut state.list);
    } else if let Some((prefix, _)) = state.variable.rsplit_once('$') {
        state.variable = format!("{prefix}{choice}");
    } else {
        return Some(Err(input_error("Start a variable with a dollar sign")));
    }
    state.open = None;
    let target = format!("{name}-group");

    Some(replace_sample_target::<SERVER>(
        ctx, doc, "Input", site, &target,
    ))
}

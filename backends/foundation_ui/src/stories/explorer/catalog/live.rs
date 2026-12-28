//! Restore only public destinations. Each restart creates a separate document.

use super::{render_context, ActionResult, Catalog, Context, Document, Html, Section};
use crate::stories::explorer::document::Delivery;

fn control(route: String, class: &'static str) -> Html {
    foundation_ui_runtime::html! {
        <Stack id="live-route" axis="horizontal" class={class}>
            <Button id="reload-catalog" class="explorer-detail-back" value={route} on:tap={Catalog::<true>}>Reload catalog</Button>
        </Stack>
    }
}

pub(super) fn catalog_control(state: &Document) -> Option<Html> {
    (state.delivery == Delivery::LiveDesktop).then(|| {
        let route = match (state.section, state.panel_open, state.selected_panel) {
            (Section::Stories, _, _) => "stories".to_owned(),
            (Section::Components, true, Some(key)) => format!("component/{key}"),
            _ => "catalog".to_owned(),
        };
        control(route, "live-toolbar")
    })
}

pub(in crate::stories::explorer) fn story_control(state: &Document, key: &str) -> Option<Html> {
    (state.delivery == Delivery::LiveDesktop)
        .then(|| control(format!("story/{key}"), "live-story-toolbar"))
}

pub(super) fn refresh(ctx: &Context, state: &Document) -> ActionResult {
    if let Some(control) = catalog_control(state) {
        state.mounted_view()?.refresh(
            &render_context(ctx, state),
            ctx.receiver(),
            &control,
            &["reload-catalog"],
        )?;
    }
    Ok(())
}

#[cfg(not(target_family = "wasm"))]
pub(super) fn restore(ctx: &Context, route: &str) -> ActionResult {
    use super::{client_vocabulary, panel_supported, show_catalog, with_new_document};
    use crate::stories::explorer::{
        collection, interrupt, language, message, order, settings, visuals, workspace,
    };

    with_new_document(ctx, |state| {
        state.delivery = Delivery::LiveDesktop;
        if route == "stories" {
            state.section = Section::Stories;
        } else if let Some(key) = route.strip_prefix("component/") {
            if let Some(panel) = super::explorer_panel_by_key(key)
                .filter(|panel| panel_supported::<true>(panel, state, ctx, client_vocabulary(ctx)))
            {
                state.panel_state.prepare_calendar(panel.key, ctx.inner())?;
                state.selected_panel = Some(panel.key);
                state.panel_open = true;
            }
        } else if let Some(key) = route.strip_prefix("story/") {
            macro_rules! restore_case {
                ($group:ident) => {
                    if let Some(case) = $group::CASES.iter().find(|case| case.name == key) {
                        state.section = Section::Stories;
                        return $group::open::<true>(ctx, state, *case);
                    }
                };
            }
            restore_case!(language);
            restore_case!(settings);
            restore_case!(order);
            restore_case!(workspace);
            restore_case!(collection);
            restore_case!(visuals);
            restore_case!(interrupt);
            restore_case!(message);
        }
        show_catalog::<true>(ctx, state)
    })?
}

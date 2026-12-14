//! List and open the component cases in the current document.

use foundation_context::Ctx;
#[cfg(all(feature = "server", not(target_family = "wasm")))]
use foundation_errstacks::ErrorTrace;
#[cfg(all(feature = "server", not(target_family = "wasm")))]
use foundation_ui_runtime::action::ActionError;
use foundation_ui_runtime::{
    action::{ActionResult, Context, Interaction, Origin},
    view::{template_types::Html, RenderPlatform},
};

#[cfg(all(feature = "server", not(target_family = "wasm")))]
use crate::document::{initial_view, with_new_document};
use crate::{
    collection,
    document::{open_view, origin, render_context, uses_mounted_updates, with_state, Document},
    interrupt,
    language::{self, Group},
    message, order, settings, visuals, workspace,
};

fn catalog<const SERVER: bool>(state: &Document, render: &Ctx) -> Html {
    let locale = state.locale();
    let group = |group| {
        language::CASES.iter().filter(|case| case.group == group).map(|case| {
            foundation_ui_runtime::html! { <Button id={case.name} value={state.action_value(case.name)} on:tap={language::Open::<SERVER>}>{(case.title)(render)}</Button> }
        }).collect::<Vec<_>>()
    };
    let settings = settings::CASES.iter().map(|case| {
        foundation_ui_runtime::html! {
            <Button id={case.name} value={state.action_value(case.name)} on:tap={settings::Open::<SERVER>}>{case.title(render)}</Button>
        }
    }).collect::<Vec<_>>();
    let forms = order::CASES.iter().map(|case| {
        foundation_ui_runtime::html! {
            <Button id={case.name} value={state.action_value(case.name)} on:tap={order::Open::<SERVER>}>{case.title(render)}</Button>
        }
    }).collect::<Vec<_>>();
    let workspaces = workspace::CASES.iter().map(|case| {
        foundation_ui_runtime::html! {
            <Button id={case.name} value={state.action_value(case.name)} on:tap={workspace::Open::<SERVER>}>{case.title(render)}</Button>
        }
    }).collect::<Vec<_>>();
    let collections = collection::CASES.iter().map(|case| {
        foundation_ui_runtime::html! {
            <Button id={case.name} value={state.action_value(case.name)} on:tap={collection::Open::<SERVER>}>{case.title(render)}</Button>
        }
    }).collect::<Vec<_>>();
    let visuals = visuals::CASES.iter().map(|case| {
        foundation_ui_runtime::html! {
            <Button id={case.name} value={state.action_value(case.name)} on:tap={visuals::Open::<SERVER>}>{case.title(render)}</Button>
        }
    }).collect::<Vec<_>>();
    let dialogs = interrupt::CASES.iter().map(|case| {
        foundation_ui_runtime::html! {
            <Button id={case.name} value={state.action_value(case.name)} on:tap={interrupt::Open::<SERVER>}>{case.title(render)}</Button>
        }
    }).collect::<Vec<_>>();
    let messages = message::CASES.iter().map(|case| {
        foundation_ui_runtime::html! {
            <Button id={case.name} value={state.action_value(case.name)} on:tap={message::Open::<SERVER>}>{case.title(render)}</Button>
        }
    }).collect::<Vec<_>>();
    foundation_ui_runtime::html! {
        <Stack id="component-catalog" lang={locale.tag()} dir={locale.direction()}>
            <NavigationTitle id="catalog-title">Components</NavigationTitle>
            <Scroll id="catalog-scroll">
                <Stack id="catalog-content" class="explorer-catalog" align="start" padding="20" spacing="22">
                    <SheetTitle id="command-group">Language and commands</SheetTitle>
                    {group(Group::Command)}
                    <SheetTitle id="catalog-group">Message catalog</SheetTitle>
                    {group(Group::Catalog)}
                    <SheetTitle id="settings-group">Settings</SheetTitle>
                    {settings}
                    <SheetTitle id="form-group">Forms</SheetTitle>
                    {forms}
                    <SheetTitle id="workspace-group">Workspaces</SheetTitle>
                    {workspaces}
                    <SheetTitle id="collection-group">Collections</SheetTitle>
                    {collections}
                    <SheetTitle id="visual-group">Visual information</SheetTitle>
                    {visuals}
                    <SheetTitle id="dialog-group">Dialogs</SheetTitle>
                    {dialogs}
                    <SheetTitle id="message-group">Messages</SheetTitle>
                    {messages}
                </Stack>
            </Scroll>
        </Stack>
    }
}

fn show_catalog<const SERVER: bool>(ctx: &Context, state: &mut Document) -> ActionResult {
    let render = render_context(ctx, state);
    let view = catalog::<SERVER>(state, render.inner());
    open_view::<SERVER>(ctx, &render, state, &view)
}

pub(super) struct Catalog<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "component_catalog")]
impl<const SERVER: bool> RenderPlatform for Catalog<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The catalog queues its frame immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        #[cfg(all(feature = "server", not(target_family = "wasm")))]
        if SERVER && event.event_name.is_empty() && event.input_value.is_empty() {
            return with_new_document(ctx, |state| show_catalog::<SERVER>(ctx, state))?;
        }
        with_state::<SERVER, _>(ctx, &event.input_value, |state, _| {
            if uses_mounted_updates::<SERVER>(ctx) && !event.event_name.is_empty() {
                state.check_event("show-catalog", &event)?;
            }
            show_catalog::<SERVER>(ctx, state)
        })?
    }
}

#[cfg(all(feature = "server", not(target_family = "wasm")))]
pub(super) fn initial_catalog(ctx: &Context) -> Result<Html, ErrorTrace<ActionError>> {
    initial_view(ctx, language::CASES[0], |state| {
        Ok(catalog::<true>(state, ctx.inner()))
    })
}

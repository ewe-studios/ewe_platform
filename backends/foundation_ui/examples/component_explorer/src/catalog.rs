//! Browse component demonstrations and workflow cases in one document.

use foundation_context::Ctx;
#[cfg(all(feature = "server", not(target_family = "wasm")))]
use foundation_errstacks::ErrorTrace;
use foundation_ui::components::Tab;
#[cfg(all(feature = "server", not(target_family = "wasm")))]
use foundation_ui_runtime::action::ActionError;
use foundation_ui_runtime::{
    action::{ActionResult, Context, Interaction, Origin},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};
use foundation_ui_wire::{vocab::vocab_version, writer::ClientCaps, MountSurface, NodeKind};

#[cfg(all(feature = "server", not(target_family = "wasm")))]
use crate::document::{initial_view, with_new_document};

use crate::{
    collection,
    document::{
        input_error, open_view, origin, render_context, uses_mounted_updates, with_state, Document,
    },
    interrupt,
    language::{self, Group},
    message, order, panels, settings, visuals, workspace,
};

fn stories<const SERVER: bool>(state: &Document, render: &Ctx) -> Html {
    let query = state.story_search.trim().to_lowercase();
    let matches = |title: &str| title.to_lowercase().contains(&query);
    let group = |group| {
        language::CASES.iter().filter(|case| case.group == group && matches(&(case.title)(render))).map(|case| {
            foundation_ui_runtime::html! { <Button id={case.name} value={state.action_value(case.name)} on:tap={language::Open::<SERVER>}>{(case.title)(render)}</Button> }
        }).collect::<Vec<_>>()
    };
    let settings = settings::CASES.iter().filter(|case| matches(&case.title(render))).map(|case| {
        foundation_ui_runtime::html! {
            <Button id={case.name} value={state.action_value(case.name)} on:tap={settings::Open::<SERVER>}>{case.title(render)}</Button>
        }
    }).collect::<Vec<_>>();
    let forms = order::CASES.iter().filter(|case| matches(&case.title(render))).map(|case| {
        foundation_ui_runtime::html! {
            <Button id={case.name} value={state.action_value(case.name)} on:tap={order::Open::<SERVER>}>{case.title(render)}</Button>
        }
    }).collect::<Vec<_>>();
    let workspaces = workspace::CASES.iter().filter(|case| matches(&case.title(render))).map(|case| {
        foundation_ui_runtime::html! {
            <Button id={case.name} value={state.action_value(case.name)} on:tap={workspace::Open::<SERVER>}>{case.title(render)}</Button>
        }
    }).collect::<Vec<_>>();
    let collections = collection::CASES.iter().filter(|case| matches(&case.title(render))).map(|case| {
        foundation_ui_runtime::html! {
            <Button id={case.name} value={state.action_value(case.name)} on:tap={collection::Open::<SERVER>}>{case.title(render)}</Button>
        }
    }).collect::<Vec<_>>();
    let visuals = visuals::CASES.iter().filter(|case| matches(&case.title(render))).map(|case| {
        foundation_ui_runtime::html! {
            <Button id={case.name} value={state.action_value(case.name)} on:tap={visuals::Open::<SERVER>}>{case.title(render)}</Button>
        }
    }).collect::<Vec<_>>();
    let dialogs = interrupt::CASES.iter().filter(|case| matches(&case.title(render))).map(|case| {
        foundation_ui_runtime::html! {
            <Button id={case.name} value={state.action_value(case.name)} on:tap={interrupt::Open::<SERVER>}>{case.title(render)}</Button>
        }
    }).collect::<Vec<_>>();
    let messages = message::CASES.iter().filter(|case| matches(&case.title(render))).map(|case| {
        foundation_ui_runtime::html! {
            <Button id={case.name} value={state.action_value(case.name)} on:tap={message::Open::<SERVER>}>{case.title(render)}</Button>
        }
    }).collect::<Vec<_>>();
    foundation_ui_runtime::html! {
        <Stack id="story-catalog-content" class="explorer-catalog" align="start" padding="20" spacing="22">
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
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Section {
    #[default]
    Components,
    Stories,
}

fn catalog<const SERVER: bool>(state: &Document, ctx: &Context, show_search: bool) -> Html {
    let render = ctx.inner();
    let locale = state.locale();
    let components = state.section == Section::Components;
    let story_controls =
        show_search.then(|| search_field::<SERVER>(Section::Stories, state, render));
    let story_content = stories::<SERVER>(state, render);
    let component_content = components_view::<SERVER>(state, ctx, show_search);
    let title = section_title(state.section);
    let intro = foundation_i18n::text!(render, "Preview a control, then open its full example.");
    let choose = typed_action_reference::<SelectSection<SERVER>, String>();
    let components_label = foundation_i18n::text!(render, "Components");
    let stories_label = foundation_i18n::text!(render, "Stories");
    let components_tab = Tab::new("catalog-components", components_label, choose.clone())
        .render(state.action_value("catalog-components"), components);
    let stories_tab = Tab::new("catalog-stories", stories_label, choose)
        .render(state.action_value("catalog-stories"), !components);
    foundation_ui_runtime::html! {
        <Stack id="component-catalog" class="explorer-shell" lang={locale.tag()} dir={locale.direction()}>
            <NavigationTitle id="catalog-title">Component Explorer</NavigationTitle>
            <Text class="explorer-intro">{intro}</Text>
            <SegmentedControl id="catalog-sections" class="explorer-sections" a11y_label="Catalog sections" axis="horizontal">
                {components_tab}{stories_tab}
            </SegmentedControl>
            {title}
            <Stack id="component-section" hidden={!components}>{component_content}</Stack>
            <Stack id="story-section" hidden={components}>
                {story_controls}
                <Scroll id="story-results-scroll">{story_content}</Scroll>
            </Stack>
        </Stack>
    }
}

fn section_title(section: Section) -> Html {
    match section {
        Section::Components => {
            foundation_ui_runtime::html! { <Text id="catalog-section-title" class="explorer-section-title">Components</Text> }
        }
        Section::Stories => {
            foundation_ui_runtime::html! { <Text id="catalog-section-title" class="explorer-section-title">Stories</Text> }
        }
    }
}

pub(super) struct SelectSection<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "select_explorer_section")]
impl<const SERVER: bool> RenderPlatform for SelectSection<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The selected section queues its frame immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        with_state::<SERVER, _>(ctx, &event.input_value, |state, target| {
            let section = match target {
                "catalog-components" => Section::Components,
                "catalog-stories" => Section::Stories,
                _ => return Err(input_error("Choose a registered catalog section")),
            };
            if state.mount.is_some() {
                state.check_event(target, &event)?;
            }
            let mounted = state.mount.is_some();
            state.section = section;
            if !mounted {
                return show_catalog::<SERVER>(ctx, state);
            }
            let render = render_context(ctx, state);
            let view = catalog::<SERVER>(state, &render, true);
            state.mounted_view()?.refresh(
                &render,
                ctx.receiver(),
                &view,
                &[
                    "catalog-components",
                    "catalog-stories",
                    "catalog-section-title",
                    "component-section",
                    "story-section",
                ],
            )
        })?
    }
}

fn components_view<const SERVER: bool>(state: &Document, ctx: &Context, interactive: bool) -> Html {
    let render = ctx.inner();
    let search = interactive.then(|| search_field::<SERVER>(Section::Components, state, render));
    let category = category_control::<SERVER>(state, render);
    let results = component_results::<SERVER>(state, render, interactive, ctx.surface());
    let detail = panel_region::<SERVER>(state, ctx);
    foundation_ui_runtime::html! {
        <Stack id="component-layout" class="explorer-panels" align="start">
            <Stack id="component-sidebar" hidden={state.panel_open} align="start">
                <Stack id="catalog-controls" class="explorer-controls" axis="horizontal" spacing="16">
                    {search}{category}
                </Stack>
                <Scroll id="component-results-scroll">{results}</Scroll>
            </Stack>
            {detail}
        </Stack>
    }
}

fn category_control<const SERVER: bool>(state: &Document, render: &Ctx) -> Html {
    let summary = state.category.map_or_else(
        || foundation_i18n::text!(render, "All categories"),
        |category| category.label(render),
    );
    let choices = panels::Category::ALL.iter().map(|category| {
        let name = format!("category-{}", category.key());
        let label = category.label(render);
        foundation_ui_runtime::html! {
            <Button id={name.clone()} value={state.action_value(name)} on:tap={SelectCategory::<SERVER>}>{label}</Button>
        }
    }).collect::<Vec<_>>();
    foundation_ui_runtime::html! {
        <Stack id="gallery-category-control" class="explorer-category">
            <Button id="gallery-category" value={state.action_value("gallery-category")} on:tap={SelectCategory::<SERVER>}>{summary}</Button>
            <Stack id="gallery-category-options" class="explorer-category-options" hidden={!state.category_open}>
                <Button id="category-all" value={state.action_value("category-all")} on:tap={SelectCategory::<SERVER>}>All categories</Button>
                {choices}
            </Stack>
        </Stack>
    }
}

struct SelectCategory<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "select_explorer_category")]
impl<const SERVER: bool> RenderPlatform for SelectCategory<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The category queues named updates immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        with_state::<SERVER, _>(ctx, &event.input_value, |state, name| {
            if state.section != Section::Components || state.panel_open {
                return Err(input_error(
                    "Open the component gallery to choose a category",
                ));
            }
            state.check_event(name, &event)?;
            if name == "gallery-category" {
                state.category_open = !state.category_open;
            } else {
                state.category = if name == "category-all" {
                    None
                } else {
                    let key = name
                        .strip_prefix("category-")
                        .ok_or_else(|| input_error("Choose a gallery category"))?;
                    Some(
                        panels::Category::ALL
                            .into_iter()
                            .find(|category| category.key() == key)
                            .ok_or_else(|| input_error("Choose a gallery category"))?,
                    )
                };
                state.category_open = false;
                replace_results::<SERVER>(ctx, state)?;
            }
            let render = render_context(ctx, state);
            let controls = category_control::<SERVER>(state, render.inner());
            state.mounted_view()?.refresh(
                &render,
                ctx.receiver(),
                &controls,
                &["gallery-category", "gallery-category-options"],
            )
        })?
    }
}

fn component_results<const SERVER: bool>(
    state: &Document,
    render: &Ctx,
    interactive: bool,
    surface: MountSurface,
) -> Html {
    let query = state.component_search.trim().to_lowercase();
    let cards = panels::PANELS.iter().filter_map(|panel| {
        let title = (panel.title)(render);
        let description = panel.description(render);
        if state.category.is_some_and(|category| category != panel.category)
            || !(panel.key.to_lowercase().contains(&query) || title.to_lowercase().contains(&query)
                || description.to_lowercase().contains(&query)) {
            return None;
        }
        let id = format!("gallery-card-{}", panel.key);
        let preview_id = format!("gallery-preview-{}", panel.key);
        let title_id = format!("gallery-title-{}", panel.key);
        let supported = panel_supported(panel.key, render.get::<ClientCaps>().as_deref());
        let preview = if supported {
            interactive.then(|| panels::preview::<SERVER>(panel, state, render, surface))
        } else {
            let notice = foundation_i18n::text!(render, "Update this client to try Checkbox.");
            Some(foundation_ui_runtime::html! { <Text id="gallery-checkbox-client-notice">{notice}</Text> })
        };
        let web = surface == MountSurface::Web;
        let name = (!supported || web).then(|| foundation_ui_runtime::html! {
            <Text id={title_id} class="explorer-card-title">{title.clone()}</Text>
        });
        let arrow = (supported && web).then(|| foundation_ui_runtime::html! {
            <Stack class="explorer-card-arrow"/>
        });
        let control = supported.then(|| foundation_ui_runtime::html! {
            <Button id={panel.key} class="explorer-card-open" value={state.action_value(panel.key)} on:tap={SelectPanel::<SERVER>}>{title}</Button>
        });
        let details = foundation_ui_runtime::html! {
            <Stack class="explorer-card-details">
                <Stack class="explorer-card-copy">
                    {name}
                    <Text class="explorer-card-description">{description}</Text>
                </Stack>
                {arrow}{control}
            </Stack>
        };
        Some(foundation_ui_runtime::html! {
            <Stack id={id} class="explorer-card">
                <Stack id={preview_id} class="explorer-card-preview">{preview}</Stack>
                {details}
            </Stack>
        })
    }).collect::<Vec<_>>();
    let no_match = cards.is_empty().then(|| {
        foundation_ui_runtime::html! {
            <Text id="no-matching-components">No matching components</Text>
        }
    });
    foundation_ui_runtime::html! {
        <Stack id="catalog-content" class="explorer-gallery" align="start" spacing="22">
            {cards}{no_match}
        </Stack>
    }
}

fn panel_supported(key: &str, caps: Option<&ClientCaps>) -> bool {
    key != "Checkbox"
        || caps
            .and_then(|caps| vocab_version(caps.vocabulary_version))
            .is_none_or(|version| version.max_node_kind >= NodeKind::CHECKBOX.0)
}

fn replace_results<const SERVER: bool>(ctx: &Context, state: &mut Document) -> ActionResult {
    let render = render_context(ctx, state);
    let (id, content) = match state.section {
        Section::Components => (
            "catalog-content",
            component_results::<SERVER>(state, render.inner(), true, ctx.surface()),
        ),
        Section::Stories => (
            "story-catalog-content",
            stories::<SERVER>(state, render.inner()),
        ),
    };
    let token = SERVER.then(|| state.action_value(""));
    state
        .mount
        .as_mut()
        .ok_or_else(|| input_error("The catalog is no longer active"))?
        .replace_named(&render, ctx.receiver(), id, &content, token.as_ref())
}

pub(super) fn refresh_preview<const SERVER: bool>(
    ctx: &Context,
    state: &Document,
    key: &str,
    names: &[&str],
) -> ActionResult {
    let panel = panels::PANELS
        .iter()
        .find(|panel| panel.key == key)
        .ok_or_else(|| input_error("Open a registered demonstration"))?;
    let render = render_context(ctx, state);
    let view = panels::preview::<SERVER>(panel, state, render.inner(), render.surface());
    let mount = state.mounted_view()?;
    let named = names
        .iter()
        .map(|name| format!("gallery-{name}"))
        .filter(|name| mount.contains(name))
        .collect::<Vec<_>>();
    let names = named.iter().map(String::as_str).collect::<Vec<_>>();
    mount.refresh(&render, ctx.receiver(), &view, &names)
}

fn panel_region<const SERVER: bool>(state: &Document, render: &Context) -> Html {
    let detail = if state.panel_open {
        active_panel(state).map(|panel| panel_detail::<SERVER>(panel, state, render))
    } else {
        None
    };
    foundation_ui_runtime::html! { <Stack id="panel-region">{detail}</Stack> }
}

fn show_panel<const SERVER: bool>(ctx: &Context, state: &mut Document) -> ActionResult {
    let render = render_context(ctx, state);
    let shell = components_view::<SERVER>(state, &render, true);
    let panel = panel_region::<SERVER>(state, &render);
    let token = SERVER.then(|| state.action_value(""));
    let mount = state
        .mount
        .as_mut()
        .ok_or_else(|| input_error("The catalog is no longer active"))?;
    mount.refresh(&render, ctx.receiver(), &shell, &["component-sidebar"])?;
    mount.replace_named(
        &render,
        ctx.receiver(),
        "panel-region",
        &panel,
        token.as_ref(),
    )
}

fn active_panel(state: &Document) -> Option<&'static panels::Panel> {
    panels::PANELS
        .iter()
        .find(|panel| Some(panel.key) == state.selected_panel)
}

fn related_story<const SERVER: bool>(state: &Document, name: &str) -> Option<Html> {
    macro_rules! choice {
        ($group:ident) => {
            if let Some(case) = $group::CASES.iter().find(|case| case.name == name) {
                return Some(related_story_button::<$group::Open<SERVER>>(
                    state, case.name,
                ));
            }
        };
    }
    choice!(language);
    choice!(settings);
    choice!(order);
    choice!(workspace);
    choice!(collection);
    choice!(visuals);
    choice!(interrupt);
    choice!(message);
    None
}

fn related_story_button<V>(state: &Document, name: &'static str) -> Html
where
    V: RenderPlatform<State = (), Input = String>,
{
    let id = format!("related-{name}");
    foundation_ui_runtime::html! {
        <Stack id="related-story">
            <Button id={id} value={state.action_value(name)} on:tap={V}>Open related story</Button>
        </Stack>
    }
}

fn panel_detail<const SERVER: bool>(
    panel: &panels::Panel,
    state: &Document,
    render: &Context,
) -> Html {
    let title = (panel.title)(render.inner());
    let content = panel_content::<SERVER>(panel, state, render);
    let related = related_story::<SERVER>(state, panel.related_story);
    foundation_ui_runtime::html! {
        <Stack id="component-panel" align="start" spacing="12">
            <Button id="panel-back" value={state.action_value("panel-back")} on:tap={SelectPanel::<SERVER>}>Back to components</Button>
            <SheetTitle id="panel-title">{title}</SheetTitle>
            {content}
            {related}
        </Stack>
    }
}

fn panel_content<const SERVER: bool>(
    panel: &panels::Panel,
    state: &Document,
    render: &Context,
) -> Html {
    let content = panels::render::<SERVER>(panel, state, render.inner(), render.surface());
    foundation_ui_runtime::html! { <Stack id="panel-content">{content}</Stack> }
}

pub(super) fn refresh_panel<const SERVER: bool>(
    ctx: &Context,
    state: &Document,
    names: &[&str],
) -> ActionResult {
    let panel =
        active_panel(state).ok_or_else(|| input_error("Open a registered demonstration"))?;
    let render = render_context(ctx, state);
    let content = panel_content::<SERVER>(panel, state, &render);
    state
        .mounted_view()?
        .refresh(&render, ctx.receiver(), &content, names)
}

struct SelectPanel<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "select_explorer_panel")]
impl<const SERVER: bool> RenderPlatform for SelectPanel<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The panel queues its frame immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        with_state::<SERVER, _>(ctx, &event.input_value, |state, target| {
            if state.section != Section::Components {
                return Err(input_error("Open the Components section"));
            }
            if state.mount.is_some() {
                state.check_event(target, &event)?;
            }
            if target == "panel-back" {
                state.panel_open = false;
            } else {
                let panel = panels::PANELS
                    .iter()
                    .find(|panel| panel.key == target)
                    .ok_or_else(|| input_error("Choose a registered demonstration"))?;
                if !panel_supported(panel.key, ctx.client_caps()) {
                    return Err(input_error("Update this client to open the component"));
                }
                if !state.panel_open && ctx.surface() == MountSurface::Web {
                    state.mounted_view()?.save_web_scroll_named(
                        ctx,
                        ctx.receiver(),
                        "component-results-scroll",
                    )?;
                }
                state.selected_panel = Some(panel.key);
                state.panel_open = true;
            }
            show_panel::<SERVER>(ctx, state)?;
            if target == "panel-back" && ctx.surface() == MountSurface::Web {
                let mount = state.mounted_view()?;
                let focus = state
                    .selected_panel
                    .filter(|key| mount.contains(key))
                    .unwrap_or("component-search");
                mount.restore_web_scroll_named(ctx, ctx.receiver(), "component-results-scroll")?;
                mount.focus_web_named(ctx, ctx.receiver(), focus)?;
            }
            Ok(())
        })?
    }
}

fn search_field<const SERVER: bool>(section: Section, state: &Document, render: &Ctx) -> Html {
    let (id, query) = match section {
        Section::Components => ("component-search", &state.component_search),
        Section::Stories => ("story-search", &state.story_search),
    };
    let action = if SERVER {
        typed_action_reference::<ServerSearch, String>()
    } else {
        typed_action_reference::<LocalSearch, String>()
    };
    let name = foundation_i18n::text!(render, "Find in this section");
    Html::view_element(
        "SearchInput",
        vec![
            ("id".into(), id.into()),
            ("value".into(), query.clone().into()),
            ("a11y_label".into(), name.clone().into()),
            ("placeholder".into(), name.into()),
            ("ewe:on:change".into(), action.into()),
        ],
        SERVER,
    )
}

fn search<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    if !matches!(event.event_name.as_str(), "change" | "input") {
        return Err(input_error("Use a change event to search the catalog"));
    }
    with_state::<SERVER, _>(ctx, token, |state, _| {
        let id = match state.section {
            Section::Components => "component-search",
            Section::Stories => "story-search",
        };
        if state.mount.is_some() {
            state.check_event(id, event)?;
        }
        match state.section {
            Section::Components => state.component_search.clone_from(&event.input_value),
            Section::Stories => state.story_search.clone_from(&event.input_value),
        }
        replace_results::<SERVER>(ctx, state)
    })?
}

struct LocalSearch;
struct ServerSearch;

#[foundation_ui_runtime::view_defaults(name = "search_explorer_catalog")]
impl RenderPlatform for LocalSearch {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The catalog queues its filtered rows immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        search::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerSearch {
    type State = String;
    type Input = String;
    const NAME: &'static str = "search_explorer_catalog";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The catalog queues its filtered rows immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        search::<true, _>(ctx, &event.state, &event)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut foundation_ui_runtime::action::ActionRegistry,
) -> Result<(), foundation_ui_runtime::action::RegistrationError> {
    actions.register(Catalog::<SERVER>)?;
    actions.register(SelectSection::<SERVER>)?;
    actions.register(SelectCategory::<SERVER>)?;
    actions.register(SelectPanel::<SERVER>)?;
    if SERVER {
        actions.register(ServerSearch)
    } else {
        actions.register(LocalSearch)
    }
}

fn show_catalog<const SERVER: bool>(ctx: &Context, state: &mut Document) -> ActionResult {
    let render = render_context(ctx, state);
    let view = catalog::<SERVER>(state, &render, true);
    if SERVER {
        let token = state.action_value("");
        state.mount = foundation_ui_runtime::view::full_view_with_mount(
            &render,
            ctx.receiver(),
            &view,
            Some(&token),
        )?;
        Ok(())
    } else {
        open_view::<SERVER>(ctx, &render, state, &view)
    }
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
        Ok(catalog::<true>(state, ctx, false))
    })
}

#[cfg(all(feature = "server", not(target_family = "wasm")))]
pub(super) fn initial_catalog_frame(ctx: &Context) -> ActionResult {
    with_new_document(ctx, |state| show_catalog::<true>(ctx, state))?
}

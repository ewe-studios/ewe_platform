//! Browse component demonstrations and workflow cases in one document.

use crate::components::{
    fields::FOCUS_ON_UPDATE_CLASS, Button, CardListPresentation, MasterDetailShell, NativeCardList,
    NativeDetailStyle, ShellLayoutMode, SplitView, Tab, TextInput,
};
use foundation_context::Ctx;
#[cfg(not(target_family = "wasm"))]
use foundation_errstacks::ErrorTrace;
#[cfg(not(target_family = "wasm"))]
use foundation_ui_runtime::action::ActionError;
use foundation_ui_runtime::{
    action::{ActionResult, Context, Interaction, Origin},
    view::{core_kind, template_types::Html, typed_action_reference, RenderPlatform},
};
use foundation_ui_wire::{
    vocab::{
        vocab_version, VocabVersion, MOBILE_VOCABULARY_VERSION, VOCABULARY_VERSION, VOCAB_VERSIONS,
    },
    writer::ClientCaps,
    EventId, MountSurface, Platform, PropId,
};

#[cfg(not(target_family = "wasm"))]
use crate::stories::explorer::document::{initial_view, with_new_document};

use crate::stories::explorer::{
    collection,
    document::{
        input_error, open_view, origin, render_context, uses_mounted_updates, with_state, Document,
        NavRoute, StoryRoute,
    },
    interrupt, language, message, order, panels, settings, visuals, workspace,
};

mod app_menu_bar;
mod desktop;
pub(crate) mod live;
mod stories;

pub(super) use stories::Category as StoryCategory;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Section {
    #[default]
    Components,
    Stories,
}

pub(super) fn explorer_panels() -> impl Iterator<Item = &'static panels::Panel> {
    panels::active().filter(|panel| panel.key != "Welcome")
}

pub(super) fn explorer_panel_by_key(key: &str) -> Option<&'static panels::Panel> {
    (key != "Welcome").then(|| panels::by_key(key)).flatten()
}

pub(super) fn gallery_matches<const SERVER: bool>(
    state: &Document,
    ctx: &Context,
) -> Vec<(&'static panels::Panel, std::borrow::Cow<'static, str>)> {
    let render = ctx.inner();
    let vocabulary = client_vocabulary(ctx);
    let query = state.component_search.trim().to_lowercase();
    explorer_panels()
        .filter_map(|panel| {
            let title = (panel.title)(render);
            let description = panel.description(render);
            if state
                .category
                .is_some_and(|category| category != panel.category)
                || !(panel.key.to_lowercase().contains(&query)
                    || title.to_lowercase().contains(&query)
                    || description.to_lowercase().contains(&query))
            {
                return None;
            }
            let detail_supported = panel_supported::<SERVER>(panel, state, ctx, vocabulary);
            let preview = detail_supported
                .then(|| panels::preview::<SERVER>(panel, state, render, ctx.surface()));
            let supported = detail_supported
                && preview
                    .as_ref()
                    .is_none_or(|preview| compatible_tree(preview, vocabulary));
            supported.then_some((panel, title))
        })
        .collect()
}

fn catalog<const SERVER: bool>(state: &Document, ctx: &Context, show_search: bool) -> Html {
    let render = ctx.inner();
    let locale = state.locale();
    let components = state.section == Section::Components;
    let story_search = show_search.then(|| search_field::<SERVER>(Section::Stories, state, ctx));
    let story_category = category_control::<SERVER>(state, ctx, Section::Stories);
    let story_content = stories::render::<SERVER>(state, ctx);
    let component_content = components_view::<SERVER>(state, ctx, show_search);
    let title = section_title(state.section);
    let choose = typed_action_reference::<SelectSection<SERVER>, String>();
    let components_label = foundation_i18n::text!(render, "Components");
    let stories_label = foundation_i18n::text!(render, "Stories");
    let mut components_tab = Tab::new("catalog-components", components_label, choose.clone())
        .render(state.action_value("catalog-components"), components);
    let mut stories_tab = Tab::new("catalog-stories", stories_label, choose)
        .render(state.action_value("catalog-stories"), !components);
    for tab in [&mut components_tab, &mut stories_tab] {
        let class = if native_desktop(ctx) {
            "explorer-section-tab gallery-tab"
        } else {
            "explorer-section-tab"
        };
        tab.attributes.push(("class".into(), class.into()));
    }
    if native_desktop(ctx) {
        let reload = live::catalog_control(state);
        let hide_title = components && state.panel_open;
        let class = desktop::shell(state);
        let masthead = catalog_masthead(state, ctx);
        let category = category_control::<SERVER>(state, ctx, Section::Components);
        let menu_label = foundation_i18n::text!(render, "Open navigation");
        let theme_label = foundation_i18n::text!(render, "Toggle theme");
        let menu_bar = app_menu_bar::render::<SERVER>(state);
        return foundation_ui_runtime::html! {
            <Stack id="component-catalog" class={class} lang={locale.tag()} dir={locale.direction()}>
                {menu_bar}
                <Stack id="catalog-header" axis="horizontal" class="gallery-header">
                    <Button id="catalog-menu" class="gallery-menu-button gallery-menu" a11y_label={menu_label} value={state.action_value("catalog-menu")} on:tap={desktop::Navigation::<SERVER>}>{"☰"}</Button>
                    <Stack class="gallery-brand" axis="horizontal">
                        <Stack id="catalog-mark" class="gallery-mark">
                            <Stack axis="horizontal" class="gallery-mark">
                                <Stack class="gallery-tile"/>
                                <Stack class="gallery-tile gallery-muted-tile gallery-disc"/>
                            </Stack>
                            <Stack axis="horizontal" class="gallery-mark">
                                <Stack class="gallery-tile gallery-muted-tile"/>
                                <Stack class="gallery-tile"/>
                            </Stack>
                        </Stack>
                        <Text id="catalog-brand" class="gallery-brand-name">Foundation</Text>
                    </Stack>
                    <SegmentedControl id="catalog-sections" class="gallery-tabs tabs-strip" a11y_label="Catalog sections" axis="horizontal">
                        {components_tab}{stories_tab}
                    </SegmentedControl>
                    <Stack class="gallery-tools" axis="horizontal">
                        <NavigationTitle id="catalog-title" class="gallery-app-title" hidden={hide_title}>Component Explorer</NavigationTitle>
                        <Button id="catalog-theme" class="gallery-theme" a11y_label={theme_label} value={state.action_value("catalog-theme")} on:tap={desktop::ToggleTheme::<SERVER>}>{"☾"}</Button>
                    </Stack>
                    {reload}
                </Stack>
                {title}
                <Stack id="gallery-overview" class="gallery-overview" axis="horizontal" hidden={hide_title}>
                    <Stack id="catalog-controls" class="gallery-filter" hidden={!components}>
                        {category}
                    </Stack>
                    <Stack id="story-catalog-controls" class="gallery-filter" hidden={components}>
                        {story_search}{story_category}
                    </Stack>
                    {masthead}
                </Stack>
                <Stack id="component-section" class="explorer-component-section" hidden={!components}>{component_content}</Stack>
                <Stack id="story-section" class="explorer-story-section gallery-story-body remembered-view" hidden={components}>
                    <Scroll id="story-results-scroll" class="explorer-results preserve-viewport">{story_content}</Scroll>
                </Stack>
                <Stack id="catalog-drawer" hidden={true}/>
            </Stack>
        };
    }
    let masthead = catalog_masthead(state, ctx);
    let hide_mobile_chrome = native_mobile(ctx) && components && state.panel_open;
    foundation_ui_runtime::html! {
        <Stack id="component-catalog" class="explorer-shell" lang={locale.tag()} dir={locale.direction()}>
            {masthead.children}
            <SegmentedControl id="catalog-sections" class="explorer-sections tabs-strip" a11y_label="Catalog sections" axis="horizontal" hidden={hide_mobile_chrome}>
                {components_tab}{stories_tab}
            </SegmentedControl>
            {title}
            <Stack id="component-section" class="explorer-component-section" hidden={!components}>{component_content}</Stack>
            <Stack id="story-section" class="explorer-story-section remembered-view" hidden={components}>
                <Stack id="story-catalog-controls" class="explorer-controls" axis="horizontal" spacing="16">
                    {story_search}{story_category}
                </Stack>
                <Scroll id="story-results-scroll" class="explorer-results preserve-viewport">{story_content}</Scroll>
            </Stack>
        </Stack>
    }
}

fn catalog_masthead(state: &Document, ctx: &Context) -> Html {
    let components = state.section == Section::Components;
    let mobile_detail = components && state.panel_open && native_mobile(ctx);
    let hidden = components && state.panel_open && native_desktop(ctx);
    let intro = if components {
        foundation_i18n::text!(
            ctx.inner(),
            "Preview a control, then open its full example."
        )
    } else {
        foundation_i18n::text!(ctx.inner(), "Choose a workflow and try its controls.")
    };
    if native_desktop(ctx) {
        let heading = if components {
            foundation_i18n::text!(ctx.inner(), "Components")
        } else {
            foundation_i18n::text!(ctx.inner(), "Stories")
        };
        return foundation_ui_runtime::html! {
            <Stack class="gallery-summary">
                <Text id="gallery-heading" class="gallery-heading">{heading}</Text>
                <Text id="catalog-intro" class="gallery-intro">{intro}</Text>
            </Stack>
        };
    }
    let nav_title = if mobile_detail {
        active_panel(state).map_or_else(
            || foundation_i18n::text!(ctx.inner(), "Component Explorer"),
            |panel| (panel.title)(ctx.inner()),
        )
    } else {
        foundation_i18n::text!(ctx.inner(), "Component Explorer")
    };
    foundation_ui_runtime::html! {
        <Stack>
            <NavigationTitle id="catalog-title" class="explorer-heading" hidden={hidden}>{nav_title}</NavigationTitle>
            <Text id="catalog-intro" class="explorer-intro" hidden={hidden || mobile_detail}>{intro}</Text>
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
            desktop::close_drawer::<SERVER>(ctx, state)?;
            state.set_catalog_section(section);
            live::refresh(ctx, state)?;
            if !mounted {
                return show_catalog::<SERVER>(ctx, state);
            }
            let render = render_context(ctx, state);
            let view = catalog::<SERVER>(state, &render, true);
            if native_desktop(ctx) {
                state.mounted_view()?.refresh(
                    &render,
                    ctx.receiver(),
                    &view,
                    &[
                        "gallery-overview",
                        "catalog-controls",
                        "story-catalog-controls",
                        "gallery-heading",
                    ],
                )?;
            }
            state.mounted_view()?.refresh(
                &render,
                ctx.receiver(),
                &view,
                &[
                    "catalog-components",
                    "catalog-stories",
                    "catalog-section-title",
                    "catalog-title",
                    "catalog-intro",
                    "component-section",
                    "story-section",
                ],
            )
        })?
    }
}

fn explorer_shell(ctx: &Context) -> MasterDetailShell {
    MasterDetailShell::new(
        "component-layout",
        "component-sidebar",
        "panel-region",
        ShellLayoutMode::for_surface(native_desktop(ctx), native_ios(ctx)),
    )
    .with_layout_class("explorer-panels")
    .with_master_classes(
        "gallery-layout remembered-view",
        "explorer-sidebar remembered-view",
    )
    .with_rail_wrapper_class("gallery-controls")
    .with_main_wrapper_class("gallery-main")
    .with_results_scroll(
        "component-results-scroll",
        "explorer-results preserve-viewport",
    )
    .with_mobile_controls("catalog-controls", "explorer-controls", "16")
    .with_desktop_detail_region_class("explorer-panel-region")
}

fn components_view<const SERVER: bool>(state: &Document, ctx: &Context, interactive: bool) -> Html {
    let (results, rail, _) = component_results::<SERVER>(state, ctx, interactive);
    let detail_region = panel_region::<SERVER>(state, ctx);
    let shell = explorer_shell(ctx);
    let mobile_controls = if rail.is_some() {
        Vec::new()
    } else {
        let mut controls = Vec::new();
        if interactive {
            controls.push(search_field::<SERVER>(Section::Components, state, ctx));
        }
        controls.push(category_control::<SERVER>(state, ctx, Section::Components));
        controls
    };
    shell.render_with_detail_region(
        state.panel_open,
        rail,
        mobile_controls,
        results,
        detail_region,
    )
}

fn category_control<const SERVER: bool>(state: &Document, ctx: &Context, section: Section) -> Html {
    let render = ctx.inner();
    let class = if native_desktop(ctx) {
        "gallery-category"
    } else {
        "explorer-category"
    };
    let all = foundation_i18n::text!(render, "All categories");
    let (trigger, all_id, open, summary, options) = match section {
        Section::Components => (
            "gallery-category",
            "category-all",
            state.category_open,
            state
                .category
                .map_or_else(|| all.clone(), |category| category.label(render)),
            panels::Category::ALL
                .into_iter()
                .map(|category| {
                    (
                        format!("category-{}", category.key()),
                        category.label(render),
                    )
                })
                .collect::<Vec<_>>(),
        ),
        Section::Stories => (
            "story-category",
            "story-category-all",
            state.story_category_open,
            state
                .story_category
                .map_or_else(|| all.clone(), |category| category.label(render)),
            StoryCategory::ALL
                .into_iter()
                .map(|category| {
                    (
                        format!("story-category-{}", category.key()),
                        category.label(render),
                    )
                })
                .collect::<Vec<_>>(),
        ),
    };
    let choices = options.into_iter().map(|(name, label)| {
        foundation_ui_runtime::html! {
            <Button id={name.clone()} class="explorer-category-option" value={state.action_value(name)} on:tap={SelectCategory::<SERVER>}>{label}</Button>
        }
    }).collect::<Vec<_>>();
    let control = format!("{trigger}-control");
    let options = format!("{trigger}-options");
    foundation_ui_runtime::html! {
        <Stack id={control} class={class}>
            <Button id={trigger} class="explorer-category-trigger" value={state.action_value(trigger)} on:tap={SelectCategory::<SERVER>}>{summary}</Button>
            <Stack id={options} class="explorer-category-options" hidden={!open}>
                <Button id={all_id} class="explorer-category-option" value={state.action_value(all_id)} on:tap={SelectCategory::<SERVER>}>{all}</Button>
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
            if state.section == Section::Components && state.panel_open {
                return Err(input_error(
                    "Open the component gallery to choose a category",
                ));
            }
            state.check_event(name, &event)?;
            let drawer_target = name
                .strip_prefix("drawer-story-")
                .map(|key| format!("story-category-{key}"));
            desktop::close_drawer::<SERVER>(ctx, state)?;
            let name = drawer_target.as_deref().unwrap_or(name);
            let trigger = match state.section {
                Section::Components => {
                    if name == "gallery-category" {
                        state.category_open = !state.category_open;
                    } else {
                        state.category = if name == "category-all" {
                            None
                        } else {
                            let key = name
                                .strip_prefix("category-")
                                .ok_or_else(|| input_error("Choose a component category"))?;
                            Some(
                                panels::Category::ALL
                                    .into_iter()
                                    .find(|category| category.key() == key)
                                    .ok_or_else(|| input_error("Choose a component category"))?,
                            )
                        };
                        state.category_open = false;
                        replace_results::<SERVER>(ctx, state)?;
                    }
                    "gallery-category"
                }
                Section::Stories => {
                    if name == "story-category" {
                        state.story_category_open = !state.story_category_open;
                    } else {
                        state.story_category = if name == "story-category-all" {
                            None
                        } else {
                            let key = name
                                .strip_prefix("story-category-")
                                .ok_or_else(|| input_error("Choose a story category"))?;
                            Some(
                                StoryCategory::ALL
                                    .into_iter()
                                    .find(|category| category.key() == key)
                                    .ok_or_else(|| input_error("Choose a story category"))?,
                            )
                        };
                        state.story_category_open = false;
                        replace_results::<SERVER>(ctx, state)?;
                    }
                    "story-category"
                }
            };
            let render = render_context(ctx, state);
            let controls = category_control::<SERVER>(state, &render, state.section);
            let options = format!("{trigger}-options");
            state
                .mounted_view()?
                .refresh(&render, ctx.receiver(), &controls, &[trigger, &options])
        })?
    }
}

fn component_results<const SERVER: bool>(
    state: &Document,
    ctx: &Context,
    interactive: bool,
) -> (Html, Option<Html>, Option<Html>) {
    let mut matches = Vec::new();
    let vocabulary = client_vocabulary(ctx);
    let query = state.component_search.trim().to_lowercase();
    let mut ordered_panels: Vec<&'static panels::Panel> = explorer_panels().collect();
    if native_ios(ctx) {
        let render = ctx.inner();
        ordered_panels.sort_unstable_by(|left, right| {
            (left.title)(render)
                .to_lowercase()
                .cmp(&(right.title)(render).to_lowercase())
        });
    }
    let cards = ordered_panels
        .into_iter()
        .filter_map(|panel| {
            render_component_card::<SERVER>(
                state,
                ctx,
                interactive,
                vocabulary,
                panel,
                &query,
                &mut matches,
            )
        })
        .collect::<Vec<_>>();
    let no_match = cards.is_empty().then(|| {
        foundation_ui_runtime::html! {
            <Text id="no-matching-components">No matching components</Text>
        }
    });
    let (rail, side_list) = if native_desktop(ctx) {
        (
            Some(desktop::rail::<SERVER>(state, ctx, &matches, interactive)),
            Some(desktop::components_list::<SERVER>(state, ctx, &matches)),
        )
    } else {
        (None, None)
    };
    let content = NativeCardList::new(
        "catalog-content",
        CardListPresentation::for_native_list(native_ios(ctx)),
    )
    .with_list_class("explorer-gallery explorer-results preserve-viewport")
    .with_stack_class("explorer-gallery")
    .with_align("start")
    .with_list_spacing("12")
    .with_stack_spacing("22")
    .render(cards, no_match);
    (content, rail, side_list)
}

fn render_component_card<const SERVER: bool>(
    state: &Document,
    ctx: &Context,
    interactive: bool,
    vocabulary: &'static VocabVersion,
    panel: &'static panels::Panel,
    query: &str,
    matches: &mut Vec<(&'static panels::Panel, alloc::borrow::Cow<'static, str>)>,
) -> Option<Html> {
    let render = ctx.inner();
    let title = (panel.title)(render);
    let description = panel.description(render);
    if state
        .category
        .is_some_and(|category| category != panel.category)
        || !(panel.key.to_lowercase().contains(query)
            || title.to_lowercase().contains(query)
            || description.to_lowercase().contains(query))
    {
        return None;
    }
    let surface = ctx.surface();
    let id = format!("gallery-card-{}", panel.key);
    let preview_id = format!("gallery-preview-{}", panel.key);
    let title_id = format!("gallery-title-{}", panel.key);
    let detail_supported = panel_supported::<SERVER>(panel, state, ctx, vocabulary);
    let preview = (detail_supported && (interactive || vocabulary.version < VOCABULARY_VERSION))
        .then(|| panels::preview::<SERVER>(panel, state, render, surface));
    let supported = detail_supported
        && preview
            .as_ref()
            .is_none_or(|preview| compatible_tree(preview, vocabulary));
    let preview = if supported {
        preview.filter(|_| interactive)
    } else {
        let notice_id = if panel.key == "Checkbox" {
            "gallery-checkbox-client-notice".to_owned()
        } else {
            format!("gallery-client-notice-{}", panel.key)
        };
        let notice = if panel.key == "Checkbox" {
            foundation_i18n::text!(render, "Update this client to try Checkbox.")
        } else {
            foundation_i18n::text!(render, "Update this client to try this component.")
        };
        Some(foundation_ui_runtime::html! { <Text id={notice_id}>{notice}</Text> })
    };
    if supported && native_desktop(ctx) {
        matches.push((panel, title.clone()));
        let copy = foundation_ui_runtime::html! {
            <Stack class="explorer-card-copy">
                <Text id={title_id} class="gallery-card-title">{title.clone()}</Text>
                <Text class="gallery-card-description">{description}</Text>
            </Stack>
        };
        let link = desktop::link::<SelectPanel<SERVER>>(state, panel.key, title, copy);
        return Some(foundation_ui_runtime::html! {
            <Stack id={id} class="gallery-card">
                <Stack id={preview_id} class="gallery-preview">{preview}</Stack>
                {link}
            </Stack>
        });
    }
    let web = surface == MountSurface::Web;
    let name = foundation_ui_runtime::html! {
        <Text id={title_id} class="explorer-card-title">{title.clone()}</Text>
    };
    if native_ios(ctx) && supported {
        let row_copy = foundation_ui_runtime::html! {
            <Stack class="explorer-card-copy" align="start">
                {name}
                <Text class="explorer-card-description">{description}</Text>
            </Stack>
        };
        let chevron = foundation_ui_runtime::html! {
            <Stack class="explorer-card-open"/>
        };
        return Some(foundation_ui_runtime::html! {
            <Button id={panel.key} class="explorer-card-details explorer-card" a11y_label={title} value={state.action_value(panel.key)} on:tap={SelectPanel::<SERVER>}>
                {row_copy}
                {chevron}
            </Button>
        });
    }
    let arrow = (supported && web).then(|| {
        foundation_ui_runtime::html! {
            <Stack class="explorer-card-arrow"/>
        }
    });
    let control_text = if web { title.clone() } else { "→".into() };
    let control = supported.then(|| foundation_ui_runtime::html! {
        <Button id={panel.key} class="explorer-card-open" a11y_label={title} value={state.action_value(panel.key)} on:tap={SelectPanel::<SERVER>}>{control_text}</Button>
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
}

fn client_vocabulary(ctx: &Context) -> &'static VocabVersion {
    let caps = ctx.get::<ClientCaps>();
    let mut version = ctx.client_caps().or(caps.as_deref()).map_or_else(
        || ClientCaps::native_current(ctx.platform()).vocabulary_version,
        |caps| caps.vocabulary_version,
    );
    if native_ios(ctx) && version >= MOBILE_VOCABULARY_VERSION {
        version = VOCABULARY_VERSION;
    }
    vocab_version(version).unwrap_or(&VOCAB_VERSIONS[0])
}

fn compatible_tree(view: &Html, version: &VocabVersion) -> bool {
    if version.version >= VOCABULARY_VERSION {
        return true;
    }
    let supported_kind = view
        .tag
        .as_ref()
        .and_then(|tag| tag.name())
        .and_then(core_kind)
        .is_none_or(|kind| kind.0 <= version.max_node_kind);
    supported_kind
        && view.attributes.iter().all(|(name, _)| match name.name() {
            Some("drawing") => PropId::DRAWING.0 <= version.max_prop_id,
            Some("slider_scale") => PropId::SLIDER_SCALE.0 <= version.max_prop_id,
            Some("ewe:on:viewport") => EventId::SCROLL_VIEWPORT.0 <= version.max_event_id,
            _ => true,
        })
        && view
            .children
            .iter()
            .all(|child| compatible_tree(child, version))
}

fn panel_supported<const SERVER: bool>(
    panel: &panels::Panel,
    state: &Document,
    ctx: &Context,
    version: &VocabVersion,
) -> bool {
    version.version >= VOCABULARY_VERSION
        || (panel.minimum_node_kind.0 <= version.max_node_kind
            && compatible_tree(
                &panels::render::<SERVER>(panel, state, ctx.inner(), ctx.surface(), ctx.platform()),
                version,
            ))
}

pub(super) fn replace_results<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
) -> ActionResult {
    let render = render_context(ctx, state);
    let (id, (content, side_list)) = match state.section {
        Section::Components => {
            let (content, _, side_list) = component_results::<SERVER>(state, &render, true);
            ("catalog-content", (content, side_list))
        }
        Section::Stories => (
            "story-catalog-content",
            (stories::render::<SERVER>(state, &render), None),
        ),
    };
    let token = SERVER.then(|| state.action_value(""));
    let mount = state
        .mount
        .as_mut()
        .ok_or_else(|| input_error("The catalog is no longer active"))?;
    if let Some(side_list) = side_list {
        mount.replace_named(
            &render,
            ctx.receiver(),
            "gallery-side-scroll",
            &side_list,
            token.as_ref(),
        )?;
    }
    mount.replace_named(&render, ctx.receiver(), id, &content, token.as_ref())
}

pub(super) fn refresh_preview<const SERVER: bool>(
    ctx: &Context,
    state: &Document,
    key: &str,
    names: &[&str],
) -> ActionResult {
    let panel =
        panels::by_key(key).ok_or_else(|| input_error("Open a registered demonstration"))?;
    let render = render_context(ctx, state);
    let view = panels::preview::<SERVER>(panel, state, render.inner(), render.surface());
    let mount = state.mounted_view()?;
    let projected = names
        .iter()
        .map(|name| format!("gallery-{name}"))
        .filter(|name| mount.contains(name))
        .collect::<Vec<_>>();
    let names = projected.iter().map(String::as_str).collect::<Vec<_>>();
    mount.refresh(&render, ctx.receiver(), &view, &names)
}

pub(super) fn replace_sample<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
    key: &str,
    site: panels::Site,
) -> ActionResult {
    let panel =
        panels::by_key(key).ok_or_else(|| input_error("Open a registered demonstration"))?;
    let render = render_context(ctx, state);
    let (target, content) = match site {
        panels::Site::Preview => {
            let target = format!("gallery-preview-{key}");
            let preview = panels::preview::<SERVER>(panel, state, render.inner(), render.surface());
            let class = if native_desktop(ctx) {
                "gallery-preview"
            } else {
                "explorer-card-preview"
            };
            let content = foundation_ui_runtime::html! {
                <Stack id={target.clone()} class={class}>{preview}</Stack>
            };
            (target, content)
        }
        panels::Site::Detail => (
            "panel-content".into(),
            panel_content::<SERVER>(panel, state, &render),
        ),
    };
    let token = SERVER.then(|| state.action_value(""));
    state
        .mount
        .as_mut()
        .ok_or_else(|| input_error("The catalog is no longer active"))?
        .replace_named(&render, ctx.receiver(), &target, &content, token.as_ref())
}

pub(super) fn replace_sample_target<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
    key: &str,
    site: panels::Site,
    name: &str,
) -> ActionResult {
    fn find<'a>(view: &'a Html, name: &str) -> Option<&'a Html> {
        if view
            .attributes
            .iter()
            .any(|(key, value)| key.name() == Some("id") && value.as_ref() == name)
        {
            return Some(view);
        }
        view.children.iter().find_map(|child| find(child, name))
    }

    let panel =
        panels::by_key(key).ok_or_else(|| input_error("Open a registered demonstration"))?;
    let render = render_context(ctx, state);
    let view = match site {
        panels::Site::Preview => {
            panels::preview::<SERVER>(panel, state, render.inner(), render.surface())
        }
        panels::Site::Detail => detail_sample::<SERVER>(panel, state, &render),
    };
    let target = site.name(name);
    let content =
        find(&view, &target).ok_or_else(|| input_error("Find the named sample target"))?;
    let token = SERVER.then(|| state.action_value(""));
    state
        .mount
        .as_mut()
        .ok_or_else(|| input_error("The catalog is no longer active"))?
        .replace_named(&render, ctx.receiver(), &target, content, token.as_ref())
}

pub(super) fn replace_sample_target_and_focus<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
    key: &str,
    site: panels::Site,
    name: &str,
    focus_target: Option<&str>,
) -> ActionResult {
    replace_sample_target::<SERVER>(ctx, state, key, site, name)?;
    if ctx.surface() == MountSurface::Web {
        if let Some(focus) = focus_target {
            state
                .mounted_view()?
                .focus_web_named(ctx, ctx.receiver(), &site.name(focus))?;
        }
    }
    Ok(())
}

fn panel_region<const SERVER: bool>(state: &Document, render: &Context) -> Html {
    let panel = state.panel_open.then(|| active_panel(state)).flatten();
    let shell = explorer_shell(render);
    let detail = panel.map(|panel| {
        if shell.mode().is_split_pane() {
            let main = desktop_panel_detail::<SERVER>(panel, state, render, true);
            let sidebar = desktop::detail_sidebar::<SERVER>(state, render);
            let navigation = foundation_i18n::text!(render.inner(), "Components");
            SplitView::new("panel-detail-layout", "panel-side")
                .with_class("explorer-detail-layout")
                .with_side_class("explorer-detail-rail")
                .with_side_spacing("0")
                .with_side_a11y_label(navigation)
                .with_navigation_class("explorer-detail-navigation")
                .with_divider("panel-side-divider", "explorer-detail-divider")
                .render(sidebar, main)
        } else {
            panel_detail::<SERVER>(panel, state, render)
        }
    });
    shell.render_detail_region(detail)
}

fn native_desktop(render: &Context) -> bool {
    render.surface() == MountSurface::Web
        || (render.surface() == MountSurface::Native && render.platform() == Platform::Desktop)
}

fn native_ios(render: &Context) -> bool {
    render.surface() == MountSurface::Native && render.platform() == Platform::Ios
}

fn native_android(render: &Context) -> bool {
    render.surface() == MountSurface::Native && render.platform() == Platform::Android
}

fn native_mobile(render: &Context) -> bool {
    native_ios(render) || native_android(render)
}

pub(super) fn panel_list<const SERVER: bool>(state: &Document, render: &Context) -> Html {
    let query = state.panel_search.trim().to_lowercase();
    let version = client_vocabulary(render);
    let mut choices = explorer_panels()
        .filter_map(|panel| {
            let title = (panel.title)(render.inner());
            let name = title.to_lowercase();
            (name.contains(&query) || panel.key.to_lowercase().contains(&query))
                .then_some((name, title, panel))
        })
        .collect::<Vec<_>>();
    choices.sort_unstable_by(|left, right| left.0.cmp(&right.0));
    let action = typed_action_reference::<SelectPanel<SERVER>, String>();
    let rows = choices
        .into_iter()
        .filter(|(_, _, panel)| panel_supported::<SERVER>(panel, state, render, version))
        .map(|(_, title, panel)| {
            let name = format!("panel-side-{}", panel.key);
            Button::new(name.clone(), title, action.clone())
                .with_utility_classes("explorer-detail-rail-item")
                .with_selected(state.selected_panel == Some(panel.key))
                .with_value(state.action_value(name))
                .render(true)
        })
        .collect::<Vec<_>>();
    let empty = rows.is_empty().then(|| {
        let message = foundation_i18n::text!(render.inner(), "No matching components");
        foundation_ui_runtime::html! {
            <Text id="panel-side-empty" class="explorer-detail-description">{message}</Text>
        }
    });
    foundation_ui_runtime::html! {
        <Scroll id="panel-side-scroll" class="explorer-results explorer-detail-rail-scroll preserve-viewport reveal-tab-focus">{rows}{empty}</Scroll>
    }
}

fn desktop_description(panel: &panels::Panel, render: &Context) -> std::borrow::Cow<'static, str> {
    match panel.key {
        "Chart" => foundation_i18n::text!(render.inner(), "Beautiful Charts & Graphs."),
        "Checkbox" => {
            foundation_i18n::text!(render.inner(), "Select one or more independent options.")
        }
        _ => panel.description(render.inner()),
    }
}

fn desktop_header_classes(key: &str) -> (&'static str, &'static str) {
    if matches!(
        key,
        "Accordion"
            | "Alert"
            | "AlertDialog"
            | "Attachment"
            | "Avatar"
            | "Badge"
            | "Breadcrumb"
            | "Bubble"
            | "Button"
            | "Calendar"
            | "Carousel"
            | "Combobox"
            | "Command"
            | "Checkbox"
            | "Clipboard"
            | "Collapsible"
            | "ColorPicker"
            | "DataTable"
            | "DatePicker"
            | "DescriptionList"
            | "Dialog"
            | "Diff"
            | "Dock"
            | "DropdownButton"
            | "Empty"
            | "Form"
            | "GridLayout"
            | "GroupBox"
            | "HoverCard"
            | "Icon"
            | "Image"
            | "Input"
            | "InputGroup"
            | "Kbd"
            | "Label"
            | "LayoutDirection"
            | "List"
            | "LiveRegion"
            | "Marker"
            | "Menu"
            | "Message"
            | "MessageScroller"
            | "NativeMenu"
            | "Notification"
            | "NumberInput"
            | "OtpInput"
            | "Pagination"
            | "Popover"
            | "Progress"
            | "Questionnaire"
            | "Radio"
            | "Rating"
            | "Resizable"
            | "RevealTabFocus"
            | "Scrollbar"
            | "Select"
            | "Separator"
            | "Settings"
            | "Sheet"
            | "Shell"
            | "Shimmer"
            | "Sidebar"
            | "Skeleton"
            | "Slider"
            | "Speech"
            | "Spinner"
            | "StatusBar"
            | "Stepper"
            | "Switch"
            | "Table"
            | "Tabs"
            | "Tag"
            | "Textarea"
            | "ThemeColors"
            | "TimeField"
            | "Toggle"
            | "Toolbar"
            | "Tooltip"
            | "Tree"
            | "VirtualList"
    ) {
        (
            "explorer-detail-header kit-confirm-header",
            "explorer-desktop-detail-title kit-confirm-page-title",
        )
    } else {
        ("explorer-detail-header", "explorer-desktop-detail-title")
    }
}

fn chart_scroll(content: Html, mut related: Option<Html>) -> Html {
    if let Some(button) = related.as_mut().and_then(|row| row.children.first_mut()) {
        button
            .attributes
            .retain(|(key, _)| key.name() != Some("class"));
        sample_class(button, "chart-related");
    }
    foundation_ui_runtime::html! {
        <Scroll id="panel-detail-scroll" class="explorer-results explorer-detail-viewport preserve-viewport">
            <Stack id="chart-scroll-body" class="chart-families" spacing="16">
                {content}
                {related}
            </Stack>
        </Scroll>
    }
}

fn desktop_viewport_class(key: &str) -> &'static str {
    if matches!(
        key,
        "Accordion"
            | "Alert"
            | "AlertDialog"
            | "Attachment"
            | "Avatar"
            | "Badge"
            | "Breadcrumb"
            | "Bubble"
            | "Button"
            | "Calendar"
            | "Carousel"
            | "Combobox"
            | "Command"
            | "Checkbox"
            | "Clipboard"
            | "Collapsible"
            | "ColorPicker"
            | "DataTable"
            | "DatePicker"
            | "DescriptionList"
            | "Dialog"
            | "Diff"
            | "Dock"
            | "DropdownButton"
            | "Empty"
            | "Form"
            | "GridLayout"
            | "GroupBox"
            | "HoverCard"
            | "Icon"
            | "Image"
            | "Input"
            | "InputGroup"
            | "Kbd"
            | "Label"
            | "LayoutDirection"
            | "List"
            | "LiveRegion"
            | "Marker"
            | "Menu"
            | "Message"
            | "MessageScroller"
            | "NativeMenu"
            | "Notification"
            | "NumberInput"
            | "OtpInput"
            | "Pagination"
            | "Popover"
            | "Progress"
            | "Questionnaire"
            | "Radio"
            | "Rating"
            | "Resizable"
            | "RevealTabFocus"
            | "Scrollbar"
            | "Select"
            | "Separator"
            | "Settings"
            | "Sheet"
            | "Shell"
            | "Shimmer"
            | "Sidebar"
            | "Skeleton"
            | "Slider"
            | "Speech"
            | "Spinner"
            | "StatusBar"
            | "Stepper"
            | "Switch"
            | "Table"
            | "Tabs"
            | "Tag"
            | "Textarea"
            | "ThemeColors"
            | "TimeField"
            | "Toggle"
            | "Toolbar"
            | "Tooltip"
            | "Tree"
            | "VirtualList"
    ) {
        "explorer-results explorer-detail-viewport reveal-tab-focus"
    } else {
        "explorer-results explorer-detail-viewport"
    }
}

fn desktop_panel_heading<const SERVER: bool>(
    panel: &panels::Panel,
    state: &Document,
    render: &Context,
    focus_back: bool,
    title: std::borrow::Cow<'static, str>,
    description: std::borrow::Cow<'static, str>,
) -> Html {
    let back = foundation_i18n::text!(render.inner(), "Back to components");
    let back_class = if focus_back {
        format!("explorer-detail-back explorer-desktop-detail-back {FOCUS_ON_UPDATE_CLASS}")
    } else {
        "explorer-detail-back explorer-desktop-detail-back".to_owned()
    };
    let (header_class, title_class) = desktop_header_classes(panel.key);
    let wide_heading = if panel.key == "Chart" {
        "kit-confirm-header chart-heading"
    } else if panel.key == "DescriptionList" {
        "kit-confirm-header breadcrumb-heading description-heading"
    } else {
        "kit-confirm-header breadcrumb-heading"
    };
    let description_class = if panel.key == "Alert" {
        "explorer-detail-description kit-alert-intro"
    } else {
        "explorer-detail-description"
    };
    let full_width_description = matches!(
        panel.key,
        "Chart"
            | "Breadcrumb"
            | "Carousel"
            | "Combobox"
            | "Command"
            | "Checkbox"
            | "Clipboard"
            | "Collapsible"
            | "ColorPicker"
            | "DescriptionList"
            | "Diff"
            | "DropdownButton"
            | "Menu"
            | "NativeMenu"
            | "Settings"
            | "Table"
            | "Toolbar"
            | "Tree"
    );
    let back_class = if full_width_description {
        format!("{back_class} breadcrumb-back")
    } else {
        back_class
    };
    let back_button = foundation_ui_runtime::html! {
        <Button id="panel-back" class={back_class} value={state.action_value("panel-back")} on:tap={SelectPanel::<SERVER>}>{back}</Button>
    };
    if full_width_description {
        foundation_ui_runtime::html! {
            <Stack id="panel-detail-heading" class={wide_heading} spacing="3">
                <Stack class="breadcrumb-title-row">
                    <SheetTitle id="panel-title" class={title_class}>{title}</SheetTitle>
                    {back_button}
                </Stack>
                <Text id="panel-description" class="breadcrumb-intro">{description}</Text>
            </Stack>
        }
    } else {
        foundation_ui_runtime::html! {
            <Stack id="panel-detail-heading" class={header_class}>
                <Stack class="explorer-detail-header-copy">
                    <SheetTitle id="panel-title" class={title_class}>{title}</SheetTitle>
                    <Text id="panel-description" class={description_class}>{description}</Text>
                </Stack>
                {back_button}
            </Stack>
        }
    }
}

fn desktop_panel_detail<const SERVER: bool>(
    panel: &panels::Panel,
    state: &Document,
    render: &Context,
    focus_back: bool,
) -> Html {
    let title = (panel.title)(render.inner());
    let description = desktop_description(panel, render);
    let content = panel_content::<SERVER>(panel, state, render);
    let related = related_story::<SERVER>(
        state,
        panel.key,
        panel.related_story,
        gallery_controls(panel.key),
    );
    // The comparison owns its vertical scroll. Its headings and gutters need a finite viewport.
    let body = if matches!(panel.key, "Editor" | "EditorDiff") {
        foundation_ui_runtime::html! {
            <Stack id="panel-detail-scroll" class="editor-diff-fit editor-diff-body">
                {content}
                {related}
            </Stack>
        }
    } else if panel.key == "Chart" {
        chart_scroll(content, related)
    } else {
        let viewport = desktop_viewport_class(panel.key);
        foundation_ui_runtime::html! {
            <Scroll id="panel-detail-scroll" class={viewport}>
                <Stack class="explorer-detail-body">
                    {content}
                    {related}
                </Stack>
            </Scroll>
        }
    };
    let chart_toolbar =
        (panel.key == "Chart").then(|| panels::chart_toolbar::<SERVER>(render.inner()));
    let status_title = title.clone();
    let heading =
        desktop_panel_heading::<SERVER>(panel, state, render, focus_back, title, description);
    foundation_ui_runtime::html! {
        <Stack id="panel-detail-main" class="explorer-detail-main">
            {heading}
            {chart_toolbar}
            {body}
            <Text id="panel-status-name" class="explorer-detail-status">{status_title}</Text>
        </Stack>
    }
}

fn switch_desktop_detail<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
    previous: &'static str,
    panel: &'static panels::Panel,
) -> ActionResult {
    live::refresh(ctx, state)?;
    let render = render_context(ctx, state);
    let detail = desktop_panel_detail::<SERVER>(panel, state, &render, false);
    let sidebar = desktop::detail_sidebar::<SERVER>(state, &render);
    let token = SERVER.then(|| state.action_value(""));
    let rows = [
        format!("panel-side-{previous}"),
        format!("panel-side-{}", panel.key),
        format!("panel-cat-item-{previous}"),
        format!("panel-cat-item-{}", panel.key),
    ];
    let mount = state
        .mount
        .as_mut()
        .ok_or_else(|| input_error("The catalog is no longer active"))?;
    let rows = rows
        .iter()
        .filter(|name| mount.contains(name))
        .map(String::as_str)
        .collect::<Vec<_>>();
    mount.refresh(&render, ctx.receiver(), &sidebar, &rows)?;
    mount.replace_named(
        &render,
        ctx.receiver(),
        "panel-detail-main",
        &detail,
        token.as_ref(),
    )
}

fn show_panel<const SERVER: bool>(ctx: &Context, state: &mut Document) -> ActionResult {
    live::refresh(ctx, state)?;
    let render = render_context(ctx, state);
    let sidebar = explorer_shell(&render).render_master_visibility(state.panel_open);
    let panel = panel_region::<SERVER>(state, &render);
    let ios_view = native_ios(&render).then(|| catalog::<SERVER>(state, &render, true));
    let token = SERVER.then(|| state.action_value(""));
    let mount = state
        .mount
        .as_mut()
        .ok_or_else(|| input_error("The catalog is no longer active"))?;
    mount.refresh(&render, ctx.receiver(), &sidebar, &["component-sidebar"])?;
    if native_desktop(&render) {
        let title = foundation_ui_runtime::html! {
            <Stack>
                <NavigationTitle id="catalog-title" class="gallery-app-title" hidden={state.panel_open}>Component Explorer</NavigationTitle>
                <Stack id="gallery-overview" class="gallery-overview" axis="horizontal" hidden={state.panel_open}/>
            </Stack>
        };
        mount.refresh(
            &render,
            ctx.receiver(),
            &title,
            &["catalog-title", "gallery-overview"],
        )?;
    } else if let Some(view) = ios_view.as_ref() {
        mount.refresh(
            &render,
            ctx.receiver(),
            view,
            &["catalog-title", "catalog-intro", "catalog-sections"],
        )?;
    }
    mount.replace_named(
        &render,
        ctx.receiver(),
        "panel-region",
        &panel,
        token.as_ref(),
    )
}

fn active_panel(state: &Document) -> Option<&'static panels::Panel> {
    state.selected_panel.and_then(panels::by_key)
}

fn genuine_related_story(panel_key: &str, candidate: &str) -> Option<&'static str> {
    const GENUINE_LINKS: &[(&str, &str)] = &[
        ("Attachment", "message-held-retry"),
        ("Dialog", "interrupt-draft"),
        ("Empty", "collection-empty"),
        ("Form", "quantity-range"),
        ("Input", "quantity-range"),
        ("LayoutDirection", "focused-command"),
        ("List", "collection-long"),
        ("Message", "message-retry"),
        ("Settings", "product-updates"),
        ("Switch", "product-updates"),
        ("Tabs", "workspace-overflow"),
    ];
    GENUINE_LINKS
        .iter()
        .find_map(|&(key, story)| (key == panel_key && story == candidate).then_some(story))
}

fn related_story<const SERVER: bool>(
    state: &Document,
    panel_key: &str,
    name: &str,
    visually_hidden: bool,
) -> Option<Html> {
    let name = genuine_related_story(panel_key, name)?;
    macro_rules! choice {
        ($group:ident) => {
            if let Some(case) = $group::CASES.iter().find(|case| case.name == name) {
                return Some(related_story_button::<$group::Open<SERVER>>(
                    state,
                    case.name,
                    visually_hidden,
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

fn related_story_button<V>(state: &Document, name: &'static str, visually_hidden: bool) -> Html
where
    V: RenderPlatform<State = (), Input = String>,
{
    let id = format!("related-{name}");
    let container_class = if visually_hidden {
        "explorer-related-hidden"
    } else {
        ""
    };
    foundation_ui_runtime::html! {
        <Stack id="related-story" class={container_class}>
            <Button id={id} class="explorer-detail-link" value={state.action_value(name)} on:tap={V}>Open related story</Button>
        </Stack>
    }
}

fn panel_detail<const SERVER: bool>(
    panel: &panels::Panel,
    state: &Document,
    render: &Context,
) -> Html {
    let title = (panel.title)(render.inner());
    let description = desktop_description(panel, render);
    let content = panel_content::<SERVER>(panel, state, render);
    let related = related_story::<SERVER>(state, panel.key, panel.related_story, false);
    if native_ios(render) {
        let body = foundation_ui_runtime::html! {
            <Stack id="component-panel" class="explorer-detail" align="start">
                <ToolbarButton id="panel-back" a11y_label="Components" value={state.action_value("panel-back")} on:tap={SelectPanel::<SERVER>}>Components</ToolbarButton>
                <Stack class="explorer-detail-heading" align="start">
                    <Text id="panel-description" class="explorer-detail-description">{description}</Text>
                </Stack>
                {content}
                {related}
            </Stack>
        };
        return foundation_ui_runtime::html! {
            <Scroll id="panel-detail-scroll" class="explorer-results preserve-viewport">{body}</Scroll>
        };
    }
    foundation_ui_runtime::html! {
        <Stack id="component-panel" class="explorer-detail" align="start">
            <Button id="panel-back" class="explorer-detail-back" value={state.action_value("panel-back")} on:tap={SelectPanel::<SERVER>}>Back to components</Button>
            <Stack class="explorer-detail-heading" align="start">
                <SheetTitle id="panel-title" class="explorer-detail-title">{title}</SheetTitle>
                <Text id="panel-description" class="explorer-detail-description">{description}</Text>
            </Stack>
            {content}
            {related}
        </Stack>
    }
}

fn gallery_controls(key: &str) -> bool {
    matches!(
        key,
        "Accordion"
            | "Alert"
            | "AlertDialog"
            | "Attachment"
            | "Avatar"
            | "Badge"
            | "Breadcrumb"
            | "Bubble"
            | "Button"
            | "Calendar"
            | "Carousel"
            | "Combobox"
            | "Command"
            | "Checkbox"
            | "Clipboard"
            | "Collapsible"
            | "ColorPicker"
            | "DataTable"
            | "DatePicker"
            | "DescriptionList"
            | "Dialog"
            | "Diff"
            | "Dock"
            | "DropdownButton"
            | "Empty"
            | "Form"
            | "GridLayout"
            | "GroupBox"
            | "HoverCard"
            | "Icon"
            | "Image"
            | "Input"
            | "InputGroup"
            | "Kbd"
            | "Label"
            | "LayoutDirection"
            | "List"
            | "LiveRegion"
            | "Marker"
            | "Menu"
            | "Message"
            | "MessageScroller"
            | "NativeMenu"
            | "Notification"
            | "NumberInput"
            | "OtpInput"
            | "Pagination"
            | "Popover"
            | "Progress"
            | "Questionnaire"
            | "Radio"
            | "Rating"
            | "Resizable"
            | "RevealTabFocus"
            | "Scrollbar"
            | "Select"
            | "Separator"
            | "Settings"
            | "Sheet"
            | "Shell"
            | "Shimmer"
            | "Sidebar"
            | "Skeleton"
            | "Slider"
            | "Speech"
            | "Spinner"
            | "StatusBar"
            | "Stepper"
            | "Switch"
            | "Table"
            | "Tabs"
            | "Tag"
            | "Textarea"
            | "ThemeColors"
            | "TimeField"
            | "Toggle"
            | "Toolbar"
            | "Tooltip"
            | "Tree"
            | "VirtualList"
    )
}

fn panel_content<const SERVER: bool>(
    panel: &panels::Panel,
    state: &Document,
    render: &Context,
) -> Html {
    let mut content = detail_sample::<SERVER>(panel, state, render);
    let class = if native_desktop(render) && matches!(panel.key, "Editor" | "EditorDiff") {
        sample_class(&mut content, "editor-diff-fit");
        "editor-diff-fit"
    } else if native_desktop(render) && panel.key == "Chart" {
        "chart-content"
    } else if native_desktop(render) && gallery_controls(panel.key) {
        "gallery-control-sample"
    } else {
        "explorer-detail-sample"
    };
    foundation_ui_runtime::html! { <Stack id="panel-content" class={class}>{content}</Stack> }
}

fn detail_sample<const SERVER: bool>(
    panel: &panels::Panel,
    state: &Document,
    render: &Context,
) -> Html {
    let mut content = panels::render::<SERVER>(
        panel,
        state,
        render.inner(),
        render.surface(),
        render.platform(),
    );
    if render.surface() == MountSurface::Native
        && !(native_desktop(render)
            && (gallery_controls(panel.key) || matches!(panel.key, "Editor" | "EditorDiff")))
    {
        let form_flow = matches!(
            panel.category,
            panels::Category::Forms | panels::Category::Settings | panels::Category::Actions
        );
        NativeDetailStyle::new()
            .with_form_flow(form_flow)
            .with_compact_field_id("number-input-quantity")
            .apply(&mut content);
    }
    content
}

/// Prepend the neutral detail style so that a sample can override it.
pub(super) fn sample_class(view: &mut Html, class: &str) {
    NativeDetailStyle::prepend_class(view, class);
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

fn handle_panel_back<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
) -> Result<bool, ErrorTrace<ActionError>> {
    if state.selected_panel == Some("Tree") {
        state.panel_state.dismiss_tree_menu();
    }
    let prev_section = state.section;
    let prev_selected = state.selected_panel;
    let prev_open = state.panel_open;
    let prev_route = state.current_route;
    let target_route = state.peek_previous_route();
    match target_route {
        Some(NavRoute::Component(prev_key)) => {
            if let Some(key) = prev_selected {
                refresh_gallery_preview::<SERVER>(ctx, state, key)?;
            }
            state.section = Section::Components;
            state.selected_panel = Some(prev_key);
            state.panel_open = true;
            state.current_route = NavRoute::Component(prev_key);
            let result = (|| -> ActionResult {
                if let Some(panel) = explorer_panel_by_key(prev_key) {
                    state.panel_state.prepare_calendar(panel.key, ctx.inner())?;
                    if native_desktop(ctx) {
                        if let Some(prev) = prev_selected {
                            if prev != panel.key {
                                return switch_desktop_detail::<SERVER>(ctx, state, prev, panel);
                            }
                        }
                    }
                }
                show_panel::<SERVER>(ctx, state)
            })();
            match result {
                Ok(()) => {
                    state.commit_pop_route();
                    Ok(true)
                }
                Err(error) => {
                    state.section = prev_section;
                    state.selected_panel = prev_selected;
                    state.panel_open = prev_open;
                    state.current_route = prev_route;
                    Err(error)
                }
            }
        }
        Some(NavRoute::Story(story)) => {
            state.current_route = NavRoute::Story(story);
            match open_story_route::<SERVER>(ctx, state, story) {
                Ok(()) => {
                    state.commit_pop_route();
                    Ok(true)
                }
                Err(error) => {
                    state.current_route = prev_route;
                    Err(error)
                }
            }
        }
        Some(NavRoute::Catalog(section)) => {
            state.section = section;
            state.panel_open = false;
            state.current_route = NavRoute::Catalog(section);
            Ok(false)
        }
        None => {
            state.panel_open = false;
            state.current_route = NavRoute::Catalog(state.section);
            Ok(false)
        }
    }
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
            desktop::close_drawer::<SERVER>(ctx, state)?;
            if target == "panel-back" {
                let prev_section = state.section;
                let prev_open = state.panel_open;
                let prev_route = state.current_route;
                let had_history = state.peek_previous_route().is_some();
                if handle_panel_back::<SERVER>(ctx, state)? {
                    return Ok(());
                }
                let result = (|| -> ActionResult {
                    if let Some(key) = state.selected_panel {
                        refresh_gallery_preview::<SERVER>(ctx, state, key)?;
                    }
                    show_panel::<SERVER>(ctx, state)?;
                    if ctx.surface() == MountSurface::Web {
                        let mount = state.mounted_view()?;
                        let focus = state
                            .selected_panel
                            .filter(|key| mount.contains(key))
                            .unwrap_or("component-search");
                        mount.restore_web_scroll_named(
                            ctx,
                            ctx.receiver(),
                            "component-results-scroll",
                        )?;
                        mount.focus_web_named(ctx, ctx.receiver(), focus)?;
                    }
                    Ok(())
                })();
                return match result {
                    Ok(()) => {
                        if had_history {
                            state.commit_pop_route();
                        }
                        Ok(())
                    }
                    Err(error) => {
                        state.section = prev_section;
                        state.panel_open = prev_open;
                        state.current_route = prev_route;
                        Err(error)
                    }
                };
            }
            let drawer_key = target.strip_prefix("drawer-side-");
            let side_key = target
                .strip_prefix("panel-side-")
                .or_else(|| target.strip_prefix("panel-cat-item-"))
                .or(drawer_key.filter(|_| state.panel_open));
            if side_key.is_some() && !(state.panel_open && native_desktop(ctx)) {
                return Err(input_error("Open the desktop component list"));
            }
            let gallery_key = target
                .strip_prefix("gallery-side-")
                .or_else(|| target.strip_prefix("gallery-cat-item-"))
                .or(drawer_key.filter(|_| !state.panel_open));
            if gallery_key.is_some() && (state.panel_open || !native_desktop(ctx)) {
                return Err(input_error("Open the component gallery"));
            }
            let panel = explorer_panel_by_key(side_key.or(gallery_key).unwrap_or(target))
                .ok_or_else(|| input_error("Choose a registered demonstration"))?;
            if !panel_supported::<SERVER>(panel, state, ctx, client_vocabulary(ctx)) {
                return Err(input_error("Update this client to open the component"));
            }
            state.panel_state.prepare_calendar(panel.key, ctx.inner())?;
            if !state.panel_open && ctx.surface() == MountSurface::Web {
                state.mounted_view()?.save_web_scroll_named(
                    ctx,
                    ctx.receiver(),
                    "component-results-scroll",
                )?;
            }
            if let Some(previous) = state.selected_panel.filter(|_| side_key.is_some()) {
                if previous != panel.key {
                    refresh_gallery_preview::<SERVER>(ctx, state, previous)?;
                    let guard = state.enter_route(NavRoute::Component(panel.key));
                    state.selected_panel = Some(panel.key);
                    if let Err(error) = switch_desktop_detail::<SERVER>(ctx, state, previous, panel)
                    {
                        state.selected_panel = Some(previous);
                        state.rollback_route(guard);
                        return Err(error);
                    }
                }
                return Ok(());
            }
            let prev_selected = state.selected_panel;
            let prev_open = state.panel_open;
            let prev_search = state.panel_search.clone();
            let guard = state.enter_route(NavRoute::Component(panel.key));
            state.panel_search.clear();
            state.selected_panel = Some(panel.key);
            state.panel_open = true;
            if let Err(error) = show_panel::<SERVER>(ctx, state) {
                state.panel_search = prev_search;
                state.selected_panel = prev_selected;
                state.panel_open = prev_open;
                state.rollback_route(guard);
                return Err(error);
            }
            Ok(())
        })?
    }
}

fn refresh_gallery_preview<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
    key: &str,
) -> ActionResult {
    if state
        .mounted_view()?
        .contains(&format!("gallery-preview-{key}"))
    {
        replace_sample::<SERVER>(ctx, state, key, panels::Site::Preview)?;
    }
    Ok(())
}

pub(super) fn search_field<const SERVER: bool>(
    section: Section,
    state: &Document,
    ctx: &Context,
) -> Html {
    let render = ctx.inner();
    let (id, query, classes) = match section {
        Section::Components => (
            "component-search",
            &state.component_search,
            if native_desktop(ctx) {
                "explorer-search gallery-search"
            } else {
                "explorer-search explorer-controls-search"
            },
        ),
        Section::Stories => (
            "story-search",
            &state.story_search,
            if native_desktop(ctx) {
                "explorer-search gallery-search"
            } else {
                "explorer-search explorer-controls-search"
            },
        ),
    };
    let name = foundation_i18n::text!(render, "Find in this section");
    let placeholder = match section {
        Section::Components => foundation_i18n::text!(render, "Find a component"),
        Section::Stories => foundation_i18n::text!(render, "Find a story"),
    };
    search_input::<SERVER>(id, query, classes, name, placeholder)
}

pub(super) fn panel_search_field<const SERVER: bool>(state: &Document, render: &Ctx) -> Html {
    let label = foundation_i18n::text!(render, "Search components");
    search_input::<SERVER>(
        "panel-side-search",
        &state.panel_search,
        "explorer-search explorer-detail-search",
        label.clone(),
        label,
    )
}

fn search_input<const SERVER: bool>(
    id: &'static str,
    query: &str,
    classes: &'static str,
    name: std::borrow::Cow<'static, str>,
    placeholder: std::borrow::Cow<'static, str>,
) -> Html {
    let action = if SERVER {
        typed_action_reference::<ServerSearch, String>()
    } else {
        typed_action_reference::<LocalSearch, String>()
    };
    let mut input = TextInput::search(id, name)
        .with_change(action)
        .with_placeholder(placeholder)
        .with_search_icon()
        .with_utility_classes(classes);
    if SERVER {
        input = input.with_action_state();
    }
    input.render(query.to_owned())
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
        if state.section == Section::Components && state.panel_open && native_desktop(ctx) {
            state.check_event("panel-side-search", event)?;
            state.panel_search.clone_from(&event.input_value);
            let render = render_context(ctx, state);
            let content = panel_list::<SERVER>(state, &render);
            let field = panel_search_field::<SERVER>(state, render.inner());
            let token = SERVER.then(|| state.action_value(""));
            let mount = state
                .mount
                .as_mut()
                .ok_or_else(|| input_error("The catalog is no longer active"))?;
            mount.replace_named(
                &render,
                ctx.receiver(),
                "panel-side-scroll",
                &content,
                token.as_ref(),
            )?;
            return mount.refresh(&render, ctx.receiver(), &field, &["panel-side-search"]);
        }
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
        replace_results::<SERVER>(ctx, state)?;
        let render = render_context(ctx, state);
        let search = search_field::<SERVER>(state.section, state, &render);
        state
            .mounted_view()?
            .refresh(&render, ctx.receiver(), &search, &[id])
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
    actions.register(app_menu_bar::AppMenuOpen::<SERVER>)?;
    actions.register(app_menu_bar::AppMenuCommand::<SERVER>)?;
    actions.register(desktop::ToggleTheme::<SERVER>)?;
    actions.register(desktop::ToggleSidebarTab::<SERVER>)?;
    actions.register(desktop::Navigation::<SERVER>)?;
    actions.register(SelectCategory::<SERVER>)?;
    actions.register(SelectPanel::<SERVER>)?;
    if SERVER {
        actions.register(ServerSearch)
    } else {
        actions.register(LocalSearch)
    }
}

fn open_story_route<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
    route: StoryRoute,
) -> ActionResult {
    match route {
        StoryRoute::Language(name) => {
            let case = language::CASES
                .iter()
                .copied()
                .find(|case| case.name == name)
                .ok_or_else(|| input_error("Choose a registered story"))?;
            language::open::<SERVER>(ctx, state, case)
        }
        StoryRoute::Settings(name) => {
            let case = settings::CASES
                .iter()
                .copied()
                .find(|case| case.name == name)
                .ok_or_else(|| input_error("Choose a registered story"))?;
            settings::open::<SERVER>(ctx, state, case)
        }
        StoryRoute::Order(name) => {
            let case = order::CASES
                .iter()
                .copied()
                .find(|case| case.name == name)
                .ok_or_else(|| input_error("Choose a registered story"))?;
            order::open::<SERVER>(ctx, state, case)
        }
        StoryRoute::Workspace(name) => {
            let case = workspace::CASES
                .iter()
                .copied()
                .find(|case| case.name == name)
                .ok_or_else(|| input_error("Choose a registered story"))?;
            workspace::open::<SERVER>(ctx, state, case)
        }
        StoryRoute::Collection(name) => {
            let case = collection::CASES
                .iter()
                .copied()
                .find(|case| case.name == name)
                .ok_or_else(|| input_error("Choose a registered story"))?;
            collection::open::<SERVER>(ctx, state, case)
        }
        StoryRoute::Visuals(name) => {
            let case = visuals::CASES
                .iter()
                .copied()
                .find(|case| case.name == name)
                .ok_or_else(|| input_error("Choose a registered story"))?;
            visuals::open::<SERVER>(ctx, state, case)
        }
        StoryRoute::Interruption(name) => {
            let case = interrupt::CASES
                .iter()
                .copied()
                .find(|case| case.name == name)
                .ok_or_else(|| input_error("Choose a registered story"))?;
            interrupt::open::<SERVER>(ctx, state, case)
        }
        StoryRoute::Message(name) => {
            let case = message::CASES
                .iter()
                .copied()
                .find(|case| case.name == name)
                .ok_or_else(|| input_error("Choose a registered story"))?;
            message::open::<SERVER>(ctx, state, case)
        }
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
        #[cfg(not(target_family = "wasm"))]
        if SERVER && event.event_name.is_empty() {
            if event.input_value.is_empty() {
                return with_new_document(ctx, |state| show_catalog::<SERVER>(ctx, state))?;
            }
            if ctx.surface() == MountSurface::Native && ctx.platform() == Platform::Desktop {
                if let Some(route) = event.input_value.strip_prefix("live:") {
                    return live::restore(ctx, route);
                }
            }
        }
        with_state::<SERVER, _>(ctx, &event.input_value, |state, _| {
            if uses_mounted_updates::<SERVER>(ctx) && !event.event_name.is_empty() {
                state.check_event("show-catalog", &event)?;
            }
            if !event.event_name.is_empty() {
                let prev_section = state.section;
                let prev_selected = state.selected_panel;
                let prev_open = state.panel_open;
                let prev_route = state.current_route;
                let target_route = state.peek_previous_route();
                let result = match target_route {
                    Some(NavRoute::Component(key)) => {
                        state.section = Section::Components;
                        state.selected_panel = Some(key);
                        state.panel_open = true;
                        state.current_route = NavRoute::Component(key);
                        (|| -> ActionResult {
                            if let Some(panel) = explorer_panel_by_key(key) {
                                state.panel_state.prepare_calendar(panel.key, ctx.inner())?;
                            }
                            show_catalog::<SERVER>(ctx, state)
                        })()
                    }
                    Some(NavRoute::Story(story)) => {
                        state.current_route = NavRoute::Story(story);
                        open_story_route::<SERVER>(ctx, state, story)
                    }
                    Some(NavRoute::Catalog(section)) => {
                        state.section = section;
                        state.panel_open = false;
                        state.current_route = NavRoute::Catalog(section);
                        show_catalog::<SERVER>(ctx, state)
                    }
                    None => {
                        state.panel_open = false;
                        state.current_route = NavRoute::Catalog(state.section);
                        show_catalog::<SERVER>(ctx, state)
                    }
                };
                return match result {
                    Ok(()) => {
                        if target_route.is_some() {
                            state.commit_pop_route();
                        }
                        Ok(())
                    }
                    Err(error) => {
                        state.section = prev_section;
                        state.selected_panel = prev_selected;
                        state.panel_open = prev_open;
                        state.current_route = prev_route;
                        Err(error)
                    }
                };
            }
            show_catalog::<SERVER>(ctx, state)
        })?
    }
}

/// Convert a component panel key into a lowercase hyphenated URL slug.
#[must_use]
pub fn panel_slug(key: &str) -> String {
    let mut slug = String::with_capacity(key.len() + 4);
    for (index, ch) in key.chars().enumerate() {
        if ch.is_ascii_uppercase() {
            if index > 0 {
                slug.push('-');
            }
            slug.push(ch.to_ascii_lowercase());
        } else {
            slug.push(ch.to_ascii_lowercase());
        }
    }
    slug
}

/// Return `(key, slug)` pairs for every component panel in the explorer catalog.
#[must_use]
pub fn component_routes() -> Vec<(&'static str, String)> {
    explorer_panels()
        .map(|panel| (panel.key, panel_slug(panel.key)))
        .collect()
}

/// Render the initial server HTML view for the component catalog.
///
/// # Errors
/// Return an error when the server document cannot be created or rendered.
#[cfg(not(target_family = "wasm"))]
pub fn initial_catalog(ctx: &Context) -> Result<Html, ErrorTrace<ActionError>> {
    initial_view(ctx, language::CASES[0], Section::Components, |state| {
        Ok(catalog::<true>(state, ctx, false))
    })
}

/// Render the initial server frame for the component catalog.
///
/// # Errors
/// Return an error when the server document cannot be created or rendered.
#[cfg(not(target_family = "wasm"))]
pub fn initial_catalog_frame(ctx: &Context) -> ActionResult {
    with_new_document(ctx, |state| show_catalog::<true>(ctx, state))?
}

/// Render the initial server frame with a specific component panel open.
///
/// # Errors
/// Return an error when the component key is unknown, unsupported, or cannot render.
#[cfg(not(target_family = "wasm"))]
pub fn initial_panel_frame(ctx: &Context, key: &str) -> ActionResult {
    let panel = explorer_panel_by_key(key)
        .ok_or_else(|| input_error("Choose a registered demonstration"))?;
    with_new_document(ctx, |state| {
        if !panel_supported::<true>(panel, state, ctx, client_vocabulary(ctx)) {
            return Err(input_error("Update this client to open the component"));
        }
        state.panel_state.prepare_calendar(panel.key, ctx.inner())?;
        state.selected_panel = Some(panel.key);
        state.panel_open = true;
        state.current_route = NavRoute::Component(panel.key);
        show_catalog::<true>(ctx, state)
    })?
}

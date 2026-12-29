//! Desktop navigation and shared card actions.

use std::borrow::Cow;

use super::{
    client_vocabulary, explorer_panels, panel_list, panel_search_field, panel_supported, panels,
    replace_results, search_field, Button, Context, Document, Html, Section, SelectPanel,
};
use crate::{
    components::{
        navigation::{Separator, SeparatorAxis},
        visuals::Icon,
    },
    stories::explorer::document::Appearance,
};
use foundation_ui_runtime::view::{typed_action_reference, RenderPlatform};

fn sidebar_chevron(id: String, expanded: bool) -> Html {
    let asset = if expanded {
        "/explorer-media/chevron-down.svg"
    } else {
        "/explorer-media/chevron-right.svg"
    };
    Icon::new(id, "")
        .with_size(14)
        .with_utility_classes("icon-tint explorer-sidebar-chevron")
        .render(asset)
}

fn sidebar_tab_trigger<const SERVER: bool>(
    state: &Document,
    id: impl Into<Cow<'static, str>>,
    label: Cow<'static, str>,
    expanded: bool,
    button_classes: &'static str,
    label_class: &'static str,
) -> Html {
    let id = id.into();
    let chevron = sidebar_chevron(format!("{id}-chevron"), expanded);
    let face = foundation_ui_runtime::html! {
        <Stack class="explorer-sidebar-tab-face" axis="horizontal" align="center" spacing="6">
            {chevron}
            <Text class={label_class}>{label.clone()}</Text>
        </Stack>
    };
    Button::new(
        id.clone(),
        label,
        typed_action_reference::<ToggleSidebarTab<SERVER>, String>(),
    )
    .with_utility_classes(button_classes)
    .with_selected(expanded)
    .with_value(state.action_value(id))
    .render_with_content(face, true)
}

/// Build the scrollable alphabetical component list for the gallery `Components` tab.
pub(super) fn components_list<const SERVER: bool>(
    state: &Document,
    ctx: &Context,
    matches: &[(&panels::Panel, Cow<'static, str>)],
) -> Html {
    let mut sorted = matches
        .iter()
        .map(|(panel, title)| (title.to_lowercase(), *panel, title.clone()))
        .collect::<Vec<_>>();
    sorted.sort_unstable_by(|left, right| left.0.cmp(&right.0));
    let action = typed_action_reference::<SelectPanel<SERVER>, String>();
    let rows = sorted
        .into_iter()
        .map(|(_, panel, title)| {
            let name = format!("gallery-side-{}", panel.key);
            Button::new(name.clone(), title, action.clone())
                .with_utility_classes("gallery-category-row")
                .with_value(state.action_value(name))
                .render(true)
        })
        .collect::<Vec<_>>();
    let empty = rows.is_empty().then(|| {
        let message = foundation_i18n::text!(ctx.inner(), "No matching components");
        foundation_ui_runtime::html! {
            <Text id="gallery-side-empty" class="explorer-detail-description">{message}</Text>
        }
    });
    foundation_ui_runtime::html! {
        <Scroll id="gallery-side-scroll" class="gallery-navigation preserve-viewport reveal-tab-focus">{rows}{empty}</Scroll>
    }
}

fn categories_list<const SERVER: bool>(
    state: &Document,
    ctx: &Context,
    prefix: &'static str,
    item_classes: &'static str,
    scroll_classes: &'static str,
    mark_selected: bool,
) -> Html {
    let render = ctx.inner();
    let version = client_vocabulary(ctx);
    let action = typed_action_reference::<SelectPanel<SERVER>, String>();
    let mut groups = Vec::new();
    for category in panels::Category::ALL {
        let mut members = explorer_panels()
            .filter(|panel| {
                panel.category == category && panel_supported::<SERVER>(panel, state, ctx, version)
            })
            .map(|panel| {
                let title = (panel.title)(render);
                (title.to_lowercase(), panel, title)
            })
            .collect::<Vec<_>>();
        if members.is_empty() {
            continue;
        }
        members.sort_unstable_by(|left, right| left.0.cmp(&right.0));
        let expanded = state.category == Some(category);
        let tab_id = format!("{prefix}-cat-tab-{}", category.key());
        let panel_id = format!("{prefix}-cat-panel-{}", category.key());
        let trigger = sidebar_tab_trigger::<SERVER>(
            state,
            tab_id,
            category.label(render),
            expanded,
            "explorer-sidebar-category-trigger",
            "explorer-sidebar-tab-label",
        );
        let rows = members
            .into_iter()
            .map(|(_, panel, title)| {
                let name = format!("{prefix}-cat-item-{}", panel.key);
                let button = Button::new(name.clone(), title, action.clone())
                    .with_utility_classes(item_classes)
                    .with_value(state.action_value(name));
                if mark_selected {
                    button
                        .with_selected(state.selected_panel == Some(panel.key))
                        .render(true)
                } else {
                    button.render(true)
                }
            })
            .collect::<Vec<_>>();
        groups.push(foundation_ui_runtime::html! {
            <Stack class="explorer-sidebar-category-group">
                {trigger}
                <Stack id={panel_id} class="explorer-sidebar-category-panel" hidden={!expanded}>
                    {rows}
                </Stack>
            </Stack>
        });
    }
    let scroll_id = format!("{prefix}-categories-scroll");
    foundation_ui_runtime::html! {
        <Scroll id={scroll_id} class={scroll_classes}>{groups}</Scroll>
    }
}

#[allow(
    clippy::too_many_arguments,
    reason = "The shared sidebar tabs builder configures gallery and detail rails"
)]
fn sidebar_tabs<const SERVER: bool>(
    state: &Document,
    ctx: &Context,
    prefix: &'static str,
    search: Option<Html>,
    components_scroll: Html,
    item_classes: &'static str,
    categories_scroll_classes: &'static str,
    mark_selected: bool,
) -> Html {
    let render = ctx.inner();
    let components_open = !state.category_open;
    let categories_open = state.category_open;
    let components_trigger = sidebar_tab_trigger::<SERVER>(
        state,
        format!("{prefix}-tab-components"),
        foundation_i18n::text!(render, "Components"),
        components_open,
        "explorer-sidebar-tab-trigger",
        "explorer-sidebar-tab-label",
    );
    let categories_trigger = sidebar_tab_trigger::<SERVER>(
        state,
        format!("{prefix}-tab-categories"),
        foundation_i18n::text!(render, "Categories"),
        categories_open,
        "explorer-sidebar-tab-trigger",
        "explorer-sidebar-tab-label",
    );
    let separator = Separator::new(
        format!("{prefix}-sidebar-separator"),
        SeparatorAxis::Horizontal,
        false,
    )
    .with_utility_classes("explorer-sidebar-separator")
    .render(None);
    let categories = categories_list::<SERVER>(
        state,
        ctx,
        prefix,
        item_classes,
        categories_scroll_classes,
        mark_selected,
    );
    let root_id = format!("{prefix}-sidebar-tabs");
    let components_body_id = format!("{prefix}-tab-components-body");
    let categories_body_id = format!("{prefix}-tab-categories-body");
    foundation_ui_runtime::html! {
        <Stack id={root_id} class="explorer-sidebar-tabs">
            {components_trigger}
            <Stack id={components_body_id} class="explorer-sidebar-tab-body" hidden={!components_open}>
                {search}
                {components_scroll}
            </Stack>
            {separator}
            {categories_trigger}
            <Stack id={categories_body_id} class="explorer-sidebar-tab-body" hidden={!categories_open}>
                {categories}
            </Stack>
        </Stack>
    }
}

/// Render the gallery sidebar with mutually exclusive `Components` and `Categories` stacked tabs.
pub(super) fn rail<const SERVER: bool>(
    state: &Document,
    ctx: &Context,
    matches: &[(&panels::Panel, Cow<'static, str>)],
    interactive: bool,
) -> Html {
    let search = interactive.then(|| search_field::<SERVER>(Section::Components, state, ctx));
    let list = components_list::<SERVER>(state, ctx, matches);
    sidebar_tabs::<SERVER>(
        state,
        ctx,
        "gallery",
        search,
        list,
        "gallery-category-row explorer-sidebar-category-item",
        "gallery-navigation explorer-sidebar-categories-scroll preserve-viewport reveal-tab-focus",
        false,
    )
}

/// Render the detail sidebar with mutually exclusive `Components` and `Categories` stacked tabs.
pub(super) fn detail_sidebar<const SERVER: bool>(state: &Document, ctx: &Context) -> Html {
    let search = Some(panel_search_field::<SERVER>(state, ctx.inner()));
    let list = panel_list::<SERVER>(state, ctx);
    sidebar_tabs::<SERVER>(
        state,
        ctx,
        "panel",
        search,
        list,
        "explorer-detail-rail-item explorer-sidebar-category-item",
        "explorer-results explorer-detail-rail-scroll explorer-sidebar-categories-scroll preserve-viewport reveal-tab-focus",
        true,
    )
}

pub(super) struct ToggleSidebarTab<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "toggle_explorer_sidebar_tab")]
impl<const SERVER: bool> RenderPlatform for ToggleSidebarTab<SERVER> {
    fn origin() -> Option<super::Origin> {
        Some(super::origin::<SERVER>())
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The sidebar tab update queues named replacements immediately"
    )]
    async fn web(&self, ctx: &Context, event: super::Interaction<()>) -> super::ActionResult {
        super::with_state::<SERVER, _>(ctx, &event.input_value, |state, target| {
            if !super::native_desktop(ctx) || state.section != Section::Components {
                return Err(super::input_error("Open the desktop component sidebar"));
            }
            state.check_event(target, &event)?;
            close_drawer::<SERVER>(ctx, state)?;
            let mut refresh_gallery = false;
            if state.panel_open {
                match target {
                    "panel-tab-components" => state.category_open = false,
                    "panel-tab-categories" => state.category_open = true,
                    _ => {
                        let key = target
                            .strip_prefix("panel-cat-tab-")
                            .ok_or_else(|| super::input_error("Choose a sidebar tab"))?;
                        let category = panels::Category::ALL
                            .into_iter()
                            .find(|category| category.key() == key)
                            .ok_or_else(|| super::input_error("Choose a component category"))?;
                        state.category_open = true;
                        state.category = (state.category != Some(category)).then_some(category);
                    }
                }
                let render = super::render_context(ctx, state);
                let sidebar = detail_sidebar::<SERVER>(state, &render);
                let token = SERVER.then(|| state.action_value(""));
                return state
                    .mount
                    .as_mut()
                    .ok_or_else(|| super::input_error("The catalog is no longer active"))?
                    .replace_named(
                        &render,
                        ctx.receiver(),
                        "panel-sidebar-tabs",
                        &sidebar,
                        token.as_ref(),
                    );
            }
            match target {
                "gallery-tab-components" => {
                    state.category_open = false;
                    if state.category.take().is_some() {
                        refresh_gallery = true;
                    }
                }
                "gallery-tab-categories" => {
                    state.category_open = true;
                }
                _ => {
                    let key = target
                        .strip_prefix("gallery-cat-tab-")
                        .ok_or_else(|| super::input_error("Choose a sidebar tab"))?;
                    let category = panels::Category::ALL
                        .into_iter()
                        .find(|category| category.key() == key)
                        .ok_or_else(|| super::input_error("Choose a component category"))?;
                    state.category_open = true;
                    state.category = (state.category != Some(category)).then_some(category);
                }
            }
            if refresh_gallery {
                replace_results::<SERVER>(ctx, state)?;
            }
            let render = super::render_context(ctx, state);
            let matches = super::gallery_matches::<SERVER>(state, &render);
            let sidebar = rail::<SERVER>(state, &render, &matches, true);
            let token = SERVER.then(|| state.action_value(""));
            state
                .mount
                .as_mut()
                .ok_or_else(|| super::input_error("The catalog is no longer active"))?
                .replace_named(
                    &render,
                    ctx.receiver(),
                    "gallery-sidebar-tabs",
                    &sidebar,
                    token.as_ref(),
                )
        })?
    }
}

/// One keyboard stop opens a card. Its preview remains outside this button.
pub(super) fn link<V>(
    state: &Document,
    key: &'static str,
    title: Cow<'static, str>,
    copy: Html,
) -> Html
where
    V: RenderPlatform<State = (), Input = String>,
{
    let arrow = if state.locale().direction() == "rtl" {
        "←"
    } else {
        "→"
    };
    let face = foundation_ui_runtime::html! {
        <Stack class="gallery-link-face" axis="horizontal" align="start">
            {copy}
            <Text class="gallery-link-arrow">{arrow}</Text>
        </Stack>
    };
    Button::new(key, title, typed_action_reference::<V, String>())
        .with_utility_classes("gallery-link")
        .with_value(state.action_value(key))
        .render_with_content(face, true)
}

pub(super) fn shell(state: &Document) -> &'static str {
    if matches!(state.appearance, Appearance::Inverted) {
        "gallery-shell gallery-opposite"
    } else {
        "gallery-shell"
    }
}

pub(super) struct ToggleTheme<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "toggle_explorer_theme")]
impl<const SERVER: bool> RenderPlatform for ToggleTheme<SERVER> {
    fn origin() -> Option<super::Origin> {
        Some(super::origin::<SERVER>())
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "Only the window appearance changes"
    )]
    async fn web(&self, ctx: &Context, event: super::Interaction<()>) -> super::ActionResult {
        super::with_state::<SERVER, _>(ctx, &event.input_value, |state, target| {
            if target != "catalog-theme" || !super::native_desktop(ctx) {
                return Err(super::input_error("Choose the desktop theme control"));
            }
            state.check_event(target, &event)?;
            state.appearance = match state.appearance {
                Appearance::System => Appearance::Inverted,
                Appearance::Inverted => Appearance::System,
            };
            let class = shell(state);
            let view = foundation_ui_runtime::html! {
                <Stack id="component-catalog" class={class}/>
            };
            let render = super::render_context(ctx, state);
            state.mounted_view()?.refresh(
                &render,
                ctx.receiver(),
                &view,
                &["component-catalog"],
            )?;
            super::app_menu_bar::refresh::<SERVER>(ctx, state)
        })?
    }
}

/// Open only the links in the current search and category results.
fn drawer_rows<const SERVER: bool>(
    state: &Document,
    ctx: &Context,
) -> Result<Vec<Html>, foundation_errstacks::ErrorTrace<foundation_ui_runtime::action::ActionError>>
{
    let mut rows = Vec::new();
    let mount = state.mounted_view()?;
    if state.section == super::Section::Stories {
        let action = typed_action_reference::<super::SelectCategory<SERVER>, String>();
        let all = foundation_i18n::text!(ctx.inner(), "All categories");
        let groups = std::iter::once(("all", all)).chain(
            super::StoryCategory::ALL
                .into_iter()
                .map(|group| (group.key(), group.label(ctx.inner()))),
        );
        for (key, title) in groups {
            let name = format!("drawer-story-{key}");
            rows.push(
                Button::new(name.clone(), title, action.clone())
                    .with_utility_classes("gallery-category-row")
                    .with_value(state.action_value(name))
                    .render(true),
            );
        }
    } else {
        let action = typed_action_reference::<SelectPanel<SERVER>, String>();
        let prefix = if state.panel_open {
            "panel-side-"
        } else {
            "gallery-side-"
        };
        for group in panels::Category::ALL {
            let mut members = explorer_panels()
                .filter(|panel| {
                    panel.category == group && mount.contains(&format!("{prefix}{}", panel.key))
                })
                .peekable();
            if members.peek().is_none() {
                continue;
            }
            let title = group.label(ctx.inner());
            rows.push(foundation_ui_runtime::html! {<Text class="gallery-category-heading">{title}</Text>});
            for panel in members {
                let name = format!("drawer-side-{}", panel.key);
                rows.push(
                    Button::new(name.clone(), (panel.title)(ctx.inner()), action.clone())
                        .with_utility_classes("gallery-category-row")
                        .with_selected(state.panel_open && state.selected_panel == Some(panel.key))
                        .with_value(state.action_value(name))
                        .render(true),
                );
            }
        }
        if rows.is_empty() {
            let empty = foundation_i18n::text!(ctx.inner(), "No matching components");
            rows.push(foundation_ui_runtime::html! {<Text>{empty}</Text>});
        }
    }
    Ok(rows)
}

pub(super) fn close_drawer<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
) -> super::ActionResult {
    if super::native_desktop(ctx)
        && state
            .mount
            .as_ref()
            .is_some_and(|mount| mount.contains("catalog-close-rail"))
    {
        update_drawer::<SERVER>(ctx, state, false)?;
    }
    Ok(())
}

fn update_drawer<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
    open: bool,
) -> super::ActionResult {
    let render = super::render_context(ctx, state);
    let drawer = if open {
        let rows = drawer_rows::<SERVER>(state, &render)?;
        let close = foundation_i18n::text!(ctx.inner(), "Close navigation");
        foundation_ui_runtime::html! {
            <Stack id="catalog-drawer" class="gallery-overlay">
                <Button id="catalog-scrim" class="gallery-scrim gallery-close" a11y_label={close.clone()} value={state.action_value("catalog-scrim")} on:tap={Navigation::<SERVER>}/>
                <Stack id="catalog-drawer-panel" class="gallery-drawer">
                    <Button id="catalog-close-rail" class="gallery-menu-button gallery-close" a11y_label={close} value={state.action_value("catalog-close-rail")} on:tap={Navigation::<SERVER>}>{"×"}</Button>
                    <Scroll id="catalog-drawer-scroll" class="explorer-results reveal-tab-focus">{rows}</Scroll>
                </Stack>
            </Stack>
        }
    } else {
        foundation_ui_runtime::html! {<Stack id="catalog-drawer" hidden={true}/>}
    };
    let token = SERVER.then(|| state.action_value(""));
    state
        .mount
        .as_mut()
        .ok_or_else(|| super::input_error("Open the catalog"))?
        .replace_named(
            &render,
            ctx.receiver(),
            "catalog-drawer",
            &drawer,
            token.as_ref(),
        )
}

pub(super) struct Navigation<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "explorer_navigation")]
impl<const SERVER: bool> RenderPlatform for Navigation<SERVER> {
    fn origin() -> Option<super::Origin> {
        Some(super::origin::<SERVER>())
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The navigation action updates the mounted drawer immediately"
    )]
    async fn web(&self, ctx: &Context, event: super::Interaction<()>) -> super::ActionResult {
        super::with_state::<SERVER, _>(ctx, &event.input_value, |state, target| {
            if !super::native_desktop(ctx) {
                return Err(super::input_error("Open the desktop catalog"));
            }
            state.check_event(target, &event)?;
            match target {
                "catalog-menu" => update_drawer::<SERVER>(ctx, state, true),
                "catalog-scrim" | "catalog-close-rail" => close_drawer::<SERVER>(ctx, state),
                _ => Err(super::input_error("Choose a navigation control")),
            }
        })?
    }
}

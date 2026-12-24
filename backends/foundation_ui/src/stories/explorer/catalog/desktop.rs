//! Desktop navigation and shared card actions.

use std::borrow::Cow;

use super::{panels, Button, Context, Document, Html, SelectPanel};
use crate::stories::explorer::document::Appearance;
use foundation_ui_runtime::view::{typed_action_reference, RenderPlatform};

/// The visible rail and cards come from the same filtered panel list.
pub(super) fn rail<const SERVER: bool>(
    state: &Document,
    ctx: &Context,
    matches: &[(&panels::Panel, Cow<'static, str>)],
) -> Html {
    let mut rows = Vec::new();
    let action = typed_action_reference::<SelectPanel<SERVER>, String>();
    for category in panels::Category::ALL {
        let mut members = matches
            .iter()
            .filter(|(panel, _)| panel.category == category)
            .peekable();
        if members.peek().is_none() {
            continue;
        }
        let heading = format!("gallery-group-{}", category.key());
        let label = category.label(ctx.inner());
        rows.push(foundation_ui_runtime::html! {
            <Text id={heading} class="gallery-category-heading">{label}</Text>
        });
        for (panel, title) in members {
            let name = format!("gallery-side-{}", panel.key);
            rows.push(
                Button::new(name.clone(), title.clone(), action.clone())
                    .with_utility_classes("gallery-category-row")
                    .with_value(state.action_value(name))
                    .render(true),
            );
        }
    }
    foundation_ui_runtime::html! {
        <Scroll id="gallery-side-scroll" class="gallery-navigation preserve-viewport reveal-tab-focus">{rows}</Scroll>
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
            state
                .mounted_view()?
                .refresh(&render, ctx.receiver(), &view, &["component-catalog"])?;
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
            let mut members = panels::active()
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

//! Render the eight groups of named workflow cards.

use foundation_context::Ctx;
use foundation_ui_runtime::view::{template_types::Html, RenderPlatform};
use foundation_ui_wire::MountSurface;

use crate::{
    collection, document::Document, interrupt, language, message, order, settings, visuals,
    workspace,
};

pub(super) fn render<const SERVER: bool>(
    state: &Document,
    render: &Ctx,
    surface: MountSurface,
) -> Html {
    let query = state.story_search.trim().to_lowercase();
    macro_rules! items {
        ($module:ident $(, $class:expr)?) => {
            $module::CASES.iter().copied().filter_map(|case| {
                $(
                    if case.group != $class {
                        return None;
                    }
                )?
                let title = case.title(render);
                title.to_lowercase().contains(&query).then(||
                    card::<$module::Open<SERVER>>(state, surface, case.name,
                        title, $module::preview(case, render)))
            }).collect::<Vec<_>>()
        };
    }
    let commands = items!(language, language::Group::Command);
    let messages = items!(language, language::Group::Catalog);
    let has_commands = !commands.is_empty();
    let has_messages = !messages.is_empty();
    let language = (has_commands || has_messages).then(|| {
        foundation_ui_runtime::html! {
            <Stack id="story-group-language" class="explorer-story-group">
                {has_commands.then(|| foundation_ui_runtime::html! {
                    <SheetTitle id="command-group">Language and commands</SheetTitle>
                })}
                <Stack class="explorer-gallery" spacing="22">{commands}</Stack>
                {has_messages.then(|| foundation_ui_runtime::html! {
                    <SheetTitle id="catalog-group">Message catalog</SheetTitle>
                })}
                <Stack class="explorer-gallery" spacing="22">{messages}</Stack>
            </Stack>
        }
    });
    let groups = [
        language,
        group(
            "settings",
            "settings-group",
            foundation_i18n::text!(render, "Settings"),
            items!(settings),
        ),
        group(
            "forms",
            "form-group",
            foundation_i18n::text!(render, "Forms"),
            items!(order),
        ),
        group(
            "workspaces",
            "workspace-group",
            foundation_i18n::text!(render, "Workspaces"),
            items!(workspace),
        ),
        group(
            "collections",
            "collection-group",
            foundation_i18n::text!(render, "Collections"),
            items!(collection),
        ),
        group(
            "visuals",
            "visual-group",
            foundation_i18n::text!(render, "Visual information"),
            items!(visuals),
        ),
        group(
            "dialogs",
            "dialog-group",
            foundation_i18n::text!(render, "Dialogs"),
            items!(interrupt),
        ),
        group(
            "messages",
            "message-group",
            foundation_i18n::text!(render, "Messages"),
            items!(message),
        ),
    ];
    let groups = groups.into_iter().flatten().collect::<Vec<_>>();
    let empty = groups.is_empty().then(|| {
        foundation_ui_runtime::html! {
            <Text id="no-matching-stories">No matching stories</Text>
        }
    });
    foundation_ui_runtime::html! {
        <Stack id="story-catalog-content" class="explorer-catalog" align="start" padding="20" spacing="22">
            {groups}{empty}
        </Stack>
    }
}

fn group(
    key: &'static str,
    heading: &'static str,
    title: std::borrow::Cow<'static, str>,
    cards: Vec<Html>,
) -> Option<Html> {
    (!cards.is_empty()).then(|| {
        foundation_ui_runtime::html! {
            <Stack id={format!("story-group-{key}")} class="explorer-story-group">
                <SheetTitle id={heading}>{title}</SheetTitle>
                <Stack class="explorer-gallery" spacing="22">{cards}</Stack>
            </Stack>
        }
    })
}

fn card<V>(
    state: &Document,
    surface: MountSurface,
    key: &'static str,
    title: std::borrow::Cow<'static, str>,
    preview: Html,
) -> Html
where
    V: RenderPlatform<State = (), Input = String>,
{
    let web = surface == MountSurface::Web;
    let action_label = if web { title.clone() } else { "→".into() };
    let arrow = web.then(|| foundation_ui_runtime::html! { <Stack class="explorer-card-arrow"/> });
    foundation_ui_runtime::html! {
        <Stack id={format!("story-card-{key}")} class="explorer-card">
            <Stack id={format!("story-preview-{key}")} class="explorer-card-preview">{preview}</Stack>
            <Stack class="explorer-card-details">
                <Stack class="explorer-card-copy">
                    <Text class="explorer-card-title">{title.clone()}</Text>
                </Stack>
                {arrow}
                <Button id={key} class="explorer-card-open" a11y_label={title} value={state.action_value(key)} on:tap={V}>{action_label}</Button>
            </Stack>
        </Stack>
    }
}

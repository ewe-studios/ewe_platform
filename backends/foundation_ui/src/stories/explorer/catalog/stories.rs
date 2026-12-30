//! Render the eight groups of named workflow cards.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui_runtime::action::Context;
use foundation_ui_runtime::view::{template_types::Html, RenderPlatform};
use foundation_ui_wire::MountSurface;

use crate::stories::explorer::{
    collection, document::Document, interrupt, language, message, order, settings, visuals,
    workspace,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Category {
    Language,
    Settings,
    Forms,
    Workspaces,
    Collections,
    Visuals,
    Dialogs,
    Messages,
}

impl Category {
    pub(crate) const ALL: [Self; 8] = [
        Self::Language,
        Self::Settings,
        Self::Forms,
        Self::Workspaces,
        Self::Collections,
        Self::Visuals,
        Self::Dialogs,
        Self::Messages,
    ];

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Language => "language",
            Self::Settings => "settings",
            Self::Forms => "forms",
            Self::Workspaces => "workspaces",
            Self::Collections => "collections",
            Self::Visuals => "visuals",
            Self::Dialogs => "dialogs",
            Self::Messages => "messages",
        }
    }

    pub(crate) fn label(self, ctx: &Ctx) -> Cow<'static, str> {
        match self {
            Self::Language => foundation_i18n::text!(ctx, "Language and commands"),
            Self::Settings => foundation_i18n::text!(ctx, "Settings"),
            Self::Forms => foundation_i18n::text!(ctx, "Forms"),
            Self::Workspaces => foundation_i18n::text!(ctx, "Workspaces"),
            Self::Collections => foundation_i18n::text!(ctx, "Collections"),
            Self::Visuals => foundation_i18n::text!(ctx, "Visual information"),
            Self::Dialogs => foundation_i18n::text!(ctx, "Dialogs"),
            Self::Messages => foundation_i18n::text!(ctx, "Messages"),
        }
    }
}

fn copy(key: &str, ctx: &Ctx) -> Option<(Cow<'static, str>, Cow<'static, str>)> {
    let copy = match key {
        "product-updates" => (
            foundation_i18n::text!(ctx, "Product updates"),
            foundation_i18n::text!(ctx, "Choose whether to receive product updates."),
        ),
        "locked-updates-off" => (
            foundation_i18n::text!(ctx, "Locked off"),
            foundation_i18n::text!(ctx, "See why a policy blocks changes to updates."),
        ),
        "locked-updates-on" => (
            foundation_i18n::text!(ctx, "Locked on"),
            foundation_i18n::text!(ctx, "See which policy keeps updates enabled."),
        ),
        "quantity-range" => (
            foundation_i18n::text!(ctx, "Quantity range"),
            foundation_i18n::text!(ctx, "Choose an order quantity within its allowed range."),
        ),
        "quantity-correction" => (
            foundation_i18n::text!(ctx, "Correct a quantity"),
            foundation_i18n::text!(ctx, "Fix an order quantity and submit the form again."),
        ),
        "quantity-trailing-text" => (
            foundation_i18n::text!(ctx, "Trailing text"),
            foundation_i18n::text!(ctx, "Remove unexpected text from an order quantity."),
        ),
        "collection-long" => (
            foundation_i18n::text!(ctx, "Find Item 50"),
            foundation_i18n::text!(ctx, "Reach an item in a long list and return to it."),
        ),
        "collection-empty" => (
            foundation_i18n::text!(ctx, "Recover an empty list"),
            foundation_i18n::text!(ctx, "Clear the search to show the saved items again."),
        ),
        "collection-insert" => (
            foundation_i18n::text!(ctx, "Keep your place"),
            foundation_i18n::text!(
                ctx,
                "Insert an item while keeping the visible row in place."
            ),
        ),
        "interrupt-draft" => (
            foundation_i18n::text!(ctx, "Keep a draft"),
            foundation_i18n::text!(ctx, "Dismiss a dialog and continue editing the draft."),
        ),
        "interrupt-cancel-task" => (
            foundation_i18n::text!(ctx, "Cancel a task"),
            foundation_i18n::text!(ctx, "Stop a task while preserving the active work."),
        ),
        "interrupt-announcement" => (
            foundation_i18n::text!(ctx, "Read an update"),
            foundation_i18n::text!(ctx, "Receive a status announcement without losing focus."),
        ),
        "message-retry" => (
            foundation_i18n::text!(ctx, "Retry an attachment"),
            foundation_i18n::text!(ctx, "Retry an upload while keeping the draft."),
        ),
        "message-remove" => (
            foundation_i18n::text!(ctx, "Remove an attachment"),
            foundation_i18n::text!(ctx, "Remove a failed attachment and continue editing."),
        ),
        "message-held-retry" => (
            foundation_i18n::text!(ctx, "Remove during retry"),
            foundation_i18n::text!(
                ctx,
                "Remove a pending attachment before its retry completes."
            ),
        ),
        _ => return copy_navigation(key, ctx),
    };
    Some(copy)
}

fn copy_navigation(key: &str, ctx: &Ctx) -> Option<(Cow<'static, str>, Cow<'static, str>)> {
    let copy = match key {
        "focused-command" => (
            foundation_i18n::text!(ctx, "Use a focused command"),
            foundation_i18n::text!(ctx, "Send a command to the focused control."),
        ),
        "missing-command" => (
            foundation_i18n::text!(ctx, "Use a fallback command"),
            foundation_i18n::text!(
                ctx,
                "Use the English command when its translation is unavailable."
            ),
        ),
        "updated-list" => (
            foundation_i18n::text!(ctx, "Updated list"),
            foundation_i18n::text!(ctx, "Read the localized message after a list changes."),
        ),
        "concurrent-list" => (
            foundation_i18n::text!(ctx, "Concurrent edits"),
            foundation_i18n::text!(ctx, "Read the message for simultaneous list changes."),
        ),
        "photo-order" => (
            foundation_i18n::text!(ctx, "Photo order"),
            foundation_i18n::text!(
                ctx,
                "Inspect how a translated message reorders its arguments."
            ),
        ),
        "private-name" => (
            foundation_i18n::text!(ctx, "Private name"),
            foundation_i18n::text!(
                ctx,
                "Read the localized result without exposing private text."
            ),
        ),
        "missing-counter" => (
            foundation_i18n::text!(ctx, "Missing counter"),
            foundation_i18n::text!(ctx, "Read the result when a count is unavailable."),
        ),
        "workspace-return" => (
            foundation_i18n::text!(ctx, "Return to work"),
            foundation_i18n::text!(
                ctx,
                "Restore the route, scroll position, and focused control."
            ),
        ),
        "workspace-overflow" => (
            foundation_i18n::text!(ctx, "Open an overflow tab"),
            foundation_i18n::text!(ctx, "Choose a workspace tab from the overflow menu."),
        ),
        "workspace-narrow" => (
            foundation_i18n::text!(ctx, "Resize a workspace"),
            foundation_i18n::text!(ctx, "Keep the active tab available at a narrow width."),
        ),
        "visual-next-image" => (
            foundation_i18n::text!(ctx, "Next image"),
            foundation_i18n::text!(ctx, "Advance through the named image examples."),
        ),
        "visual-description" => (
            foundation_i18n::text!(ctx, "Image description"),
            foundation_i18n::text!(ctx, "Read the description for the selected image."),
        ),
        "visual-recovery" => (
            foundation_i18n::text!(ctx, "Recover an image"),
            foundation_i18n::text!(ctx, "Continue to the next image after a failed load."),
        ),
        _ => return None,
    };
    Some(copy)
}

pub(super) fn render<const SERVER: bool>(state: &Document, ctx: &Context) -> Html {
    let render = ctx.inner();
    let surface = ctx.surface();
    let query = state.story_search.trim().to_lowercase();
    macro_rules! items {
        ($category:ident, $module:ident $(, $class:expr)? $(; $surface:expr)?) => {{
            if state.story_category.is_some_and(|selected| selected != Category::$category) {
                Vec::new()
            } else {
            $module::CASES.iter().copied().filter_map(|case| {
                $(
                    if case.group != $class {
                        return None;
                    }
                )?
                let original_title = case.title(render);
                let (title, description) = copy(case.name, render)
                    .unwrap_or_else(|| (original_title.clone(), Cow::Borrowed("")));
                [title.as_ref(), description.as_ref(), original_title.as_ref()]
                    .iter()
                    .any(|copy| copy.to_lowercase().contains(&query))
                    .then(|| card::<$module::Open<SERVER>>(state, ctx, case.name,
                        title, description, $module::preview(case, render $(, $surface)?)))
            }).collect::<Vec<_>>()
            }
        }};
    }
    let commands = items!(Language, language, language::Group::Command);
    let messages = items!(Language, language, language::Group::Catalog);
    let has_commands = !commands.is_empty();
    let has_messages = !messages.is_empty();
    let language = (has_commands || has_messages).then(|| {
        foundation_ui_runtime::html! {
            <Stack id="story-group-language" class="explorer-story-group">
                {has_commands.then(|| foundation_ui_runtime::html! {
                    <SheetTitle id="command-group" class="explorer-story-group-title">Language and commands</SheetTitle>
                })}
                <Stack class="explorer-gallery" spacing="22">{commands}</Stack>
                {has_messages.then(|| foundation_ui_runtime::html! {
                    <SheetTitle id="catalog-group" class="explorer-story-group-title">Message catalog</SheetTitle>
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
            items!(Settings, settings; surface),
        ),
        group(
            "forms",
            "form-group",
            foundation_i18n::text!(render, "Forms"),
            items!(Forms, order),
        ),
        group(
            "workspaces",
            "workspace-group",
            foundation_i18n::text!(render, "Workspaces"),
            items!(Workspaces, workspace),
        ),
        group(
            "collections",
            "collection-group",
            foundation_i18n::text!(render, "Collections"),
            items!(Collections, collection),
        ),
        group(
            "visuals",
            "visual-group",
            foundation_i18n::text!(render, "Visual information"),
            items!(Visuals, visuals),
        ),
        group(
            "dialogs",
            "dialog-group",
            foundation_i18n::text!(render, "Dialogs"),
            items!(Dialogs, interrupt),
        ),
        group(
            "messages",
            "message-group",
            foundation_i18n::text!(render, "Messages"),
            items!(Messages, message),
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
                <SheetTitle id={heading} class="explorer-story-group-title">{title}</SheetTitle>
                <Stack class="explorer-gallery" spacing="22">{cards}</Stack>
            </Stack>
        }
    })
}

fn card<V>(
    state: &Document,
    ctx: &Context,
    key: &'static str,
    title: std::borrow::Cow<'static, str>,
    description: Cow<'static, str>,
    preview: Html,
) -> Html
where
    V: RenderPlatform<State = (), Input = String>,
{
    if super::native_desktop(ctx) {
        let copy = foundation_ui_runtime::html! {
            <Stack class="explorer-card-copy">
                <Text id={format!("story-title-{key}")} class="gallery-card-title">{title.clone()}</Text>
                <Text id={format!("story-description-{key}")} class="gallery-card-description">{description}</Text>
            </Stack>
        };
        let link = super::desktop::link::<V>(state, key, title, copy);
        return foundation_ui_runtime::html! {
            <Stack id={format!("story-card-{key}")} class="gallery-card">
                <Stack id={format!("story-preview-{key}")} class="gallery-preview">{preview}</Stack>
                {link}
            </Stack>
        };
    }
    let web = ctx.surface() == MountSurface::Web;
    let action_label = if web { title.clone() } else { "→".into() };
    let arrow = web.then(|| foundation_ui_runtime::html! { <Stack class="explorer-card-arrow"/> });
    foundation_ui_runtime::html! {
        <Stack id={format!("story-card-{key}")} class="explorer-card">
            <Stack id={format!("story-preview-{key}")} class="explorer-card-preview">{preview}</Stack>
            <Stack class="explorer-card-details">
                <Stack class="explorer-card-copy">
                    <Text id={format!("story-title-{key}")} class="explorer-card-title">{title.clone()}</Text>
                    <Text id={format!("story-description-{key}")} class="explorer-card-description">{description}</Text>
                </Stack>
                {arrow}
                <Button id={key} class="explorer-card-open" a11y_label={title} value={state.action_value(key)} on:tap={V}>{action_label}</Button>
            </Stack>
        </Stack>
    }
}

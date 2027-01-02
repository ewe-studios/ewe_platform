//! Present the seven language cases through one named view.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "The actions queue their frames immediately through the asynchronous host contract."
)]

use std::borrow::Cow;

use crate::components::{
    language::{Label, LayoutDirection},
    Button, NavigationTitle, SheetTitle,
};
use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{place, template_types::Html, typed_action_reference, RenderPlatform, Target},
};
use foundation_ui_wire::{MountSurface, PlacementKind};

use crate::stories::explorer::{
    catalog::Catalog,
    document::{
        input_error, open_view, origin, render_context, uses_mounted_updates, with_state,
        CaseState, Document, Locale,
    },
};
#[cfg(not(target_family = "wasm"))]
use crate::stories::explorer::{catalog::Section, document::initial_view};

/// An independently launchable language example.
#[derive(Clone, Copy, Debug)]
pub struct LanguageCase {
    /// The stable name used in the catalog and the launch path.
    pub name: &'static str,
    pub(super) title: fn(&Ctx) -> Cow<'static, str>,
    pub(super) group: Group,
}

impl LanguageCase {
    pub(super) fn title(self, ctx: &Ctx) -> Cow<'static, str> {
        (self.title)(ctx)
    }
}

pub(super) fn preview(case: LanguageCase, ctx: &Ctx) -> Html {
    let label = |part, text: Cow<'static, str>, class: &'static str| {
        let id = format!("story-preview-{}-{part}", case.name);
        let mut label = Label::new(id, text).render();
        label.attributes.push(("class".into(), class.into()));
        label
    };
    let command = "explorer-story-sample-command";
    let focused = "explorer-story-sample-focus";
    let note = "explorer-story-sample-note";
    let data = "explorer-story-sample-data";
    let example = match case.name {
        "focused-command" => {
            let before = label("primary", "File".into(), command);
            let after = label("secondary", "Fichier".into(), focused);
            let language = label("language", "English → Français".into(), note);
            foundation_ui_runtime::html! {
                <Stack spacing="8">{language}
                    <Stack axis="horizontal" spacing="8">{before}<Text>{"→"}</Text>{after}</Stack>
                </Stack>
            }
        }
        "missing-command" => {
            let french = label("language", "Français".into(), note);
            let file = label("fallback", "File".into(), command);
            let fallback = label(
                "status",
                foundation_i18n::text!(ctx, "English fallback"),
                note,
            );
            foundation_ui_runtime::html! { <Stack spacing="8">{french}{file}{fallback}</Stack> }
        }
        "updated-list" => {
            let file = label("command", "Fichier".into(), focused);
            let original = label("first", "File".into(), data);
            let archive = label("update", "Archive".into(), data);
            foundation_ui_runtime::html! {
                <Stack spacing="8">{file}<Stack spacing="4">{original}{archive}</Stack></Stack>
            }
        }
        "concurrent-list" => {
            let file = label("command", "Fichier".into(), focused);
            let archive = label("update", "Archive".into(), data);
            let status = label(
                "status",
                foundation_i18n::text!(ctx, "Focus stays on the command"),
                note,
            );
            foundation_ui_runtime::html! {
                <Stack spacing="8"><Stack axis="horizontal" spacing="8">{file}{archive}</Stack>{status}</Stack>
            }
        }
        "private-name" => {
            let file = label("command", "Fichier".into(), command);
            let name = label("value", "File {draft}".into(), data);
            foundation_ui_runtime::html! { <Stack spacing="8">{file}{name}</Stack> }
        }
        "missing-counter" => {
            let file = label("command", "Fichier".into(), command);
            let count = label("fallback", "Photo 2 of 5".into(), data);
            foundation_ui_runtime::html! { <Stack spacing="8">{file}{count}</Stack> }
        }
        _ => {
            let english = label("primary", "Photo 2 of 5".into(), data);
            let japanese = label("secondary", "5枚中2枚目".into(), data);
            foundation_ui_runtime::html! { <Stack spacing="8">{english}{japanese}</Stack> }
        }
    };
    foundation_ui_runtime::html! {
        <Stack class="explorer-story-language-preview" align="start">{example}</Stack>
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Group {
    Command,
    Catalog,
}

/// The cases from the command and catalog features.
pub const CASES: &[LanguageCase] = &[
    LanguageCase {
        name: "focused-command",
        title: |render| foundation_i18n::text!(render, "Change language while working"),
        group: Group::Command,
    },
    LanguageCase {
        name: "missing-command",
        title: |render| foundation_i18n::text!(render, "Read a command without a translation"),
        group: Group::Command,
    },
    LanguageCase {
        name: "updated-list",
        title: |render| foundation_i18n::text!(render, "Continue after an update"),
        group: Group::Command,
    },
    LanguageCase {
        name: "concurrent-list",
        title: |render| foundation_i18n::text!(render, "Keep my place when the language changes"),
        group: Group::Command,
    },
    LanguageCase {
        name: "photo-order",
        title: |render| foundation_i18n::text!(render, "Read a count in its natural order"),
        group: Group::Catalog,
    },
    LanguageCase {
        name: "private-name",
        title: |render| foundation_i18n::text!(render, "Keep a personal name intact"),
        group: Group::Catalog,
    },
    LanguageCase {
        name: "missing-counter",
        title: |render| {
            foundation_i18n::text!(render, "Continue when a translation is unavailable")
        },
        group: Group::Catalog,
    },
];

pub(super) struct LanguageState {
    pub(super) case: LanguageCase,
    file_name: &'static str,
    show_archive: bool,
    menu_open: bool,
    menu_opens: usize,
}

impl LanguageState {
    pub(super) fn new(case: LanguageCase) -> Self {
        Self {
            case,
            file_name: if case.name == "private-name" {
                "File {draft}"
            } else {
                "File"
            },
            show_archive: false,
            menu_open: false,
            menu_opens: 0,
        }
    }
}

fn language(state: &Document) -> Result<&LanguageState, ErrorTrace<ActionError>> {
    let CaseState::Language(case) = &state.case else {
        return Err(input_error(
            "Open a language case before using its controls",
        ));
    };
    Ok(case)
}

fn language_mut(state: &mut Document) -> Result<&mut LanguageState, ErrorTrace<ActionError>> {
    let CaseState::Language(case) = &mut state.case else {
        return Err(input_error(
            "Open a language case before using its controls",
        ));
    };
    Ok(case)
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    actions.register(Open::<SERVER>::new(CASES[0]))?;
    actions.register(ChangeLocale::<SERVER>)?;
    actions.register(RefreshList::<SERVER>)?;
    actions.register(OpenFile::<SERVER>)?;
    Ok(())
}

fn file_command<const SERVER: bool>(state: &Document, render: &Ctx) -> Html {
    Button::new(
        "file-command",
        foundation_i18n::text!(render, "File"),
        typed_action_reference::<OpenFile<SERVER>, String>(),
    )
    .with_value(state.action_value(""))
    .render(true)
}

fn file_list(state: &LanguageState) -> Html {
    let next_file = if state.show_archive {
        "Archive"
    } else {
        "Notes"
    };
    foundation_ui_runtime::html! {
        <Stack id="language-files" align="start" spacing="6">
            <Text id="private-file-name">{state.file_name}</Text>
            <Text id="next-file">{next_file}</Text>
        </Stack>
    }
}

fn counter(render: &Ctx) -> Html {
    let message = foundation_i18n::text!(
        render,
        key = "photo-counter",
        "Photo {current} of {total}",
        current = 2,
        total = 5
    );
    foundation_ui_runtime::html! { <Text id="photo-counter">{message}</Text> }
}

fn file_menu(state: &LanguageState, render: &Ctx) -> Html {
    let count =
        foundation_i18n::text!(render, "File menu opens: {count}", count = state.menu_opens);
    foundation_ui_runtime::html! {
        <Stack id="file-menu" hidden={!state.menu_open}>
            <Text id="file-menu-count">{count}</Text>
        </Stack>
    }
}

fn screen<const SERVER: bool>(
    state: &Document,
    render: &Context,
) -> Result<Html, ErrorTrace<ActionError>> {
    let browser_server = SERVER && render.surface() == MountSurface::Web;
    let view = screen_content::<SERVER>(state, language(state)?, render.inner(), browser_server);
    if browser_server {
        Ok(foundation_ui_runtime::html! { <div id="language-browser-view">{view}</div> })
    } else {
        Ok(view)
    }
}

fn screen_content<const SERVER: bool>(
    state: &Document,
    language: &LanguageState,
    render: &Ctx,
    retain_files: bool,
) -> Html {
    let title = (language.case.title)(render);
    let selected = foundation_i18n::text!(render, "Selected photo: {photo}", photo = 2);
    let locale = state.locale();
    let files = file_list(language);
    let files = if retain_files {
        foundation_ui_runtime::html! { <div id="file-list-region" data-ignore-morph="">{files}</div> }
    } else {
        files
    };
    let navigation_title = NavigationTitle::new(
        "language-navigation",
        foundation_i18n::text!(render, "Language"),
    )
    .with_utility_classes("explorer-story-screen-title")
    .render();
    let show_catalog = Button::new(
        "show-catalog",
        foundation_i18n::text!(render, "Back to stories"),
        typed_action_reference::<Catalog<SERVER>, String>(),
    )
    .with_value(state.action_value(""))
    .render(true);
    let language_heading = SheetTitle::new("language-heading", title).render();
    let files_heading =
        SheetTitle::new("files-heading", foundation_i18n::text!(render, "Files")).render();
    let file_btn = file_command::<SERVER>(state, render);
    let refresh_files = Button::new(
        "refresh-file-list",
        foundation_i18n::text!(render, "Refresh file list"),
        typed_action_reference::<RefreshList<SERVER>, String>(),
    )
    .with_value(state.action_value(""))
    .render(true);
    let options_heading = SheetTitle::new(
        "language-options",
        foundation_i18n::text!(render, "Language options"),
    )
    .render();
    let change_locale = typed_action_reference::<ChangeLocale<SERVER>, String>();
    let locale_button =
        |id: &'static str, tag: &'static str, direction: LayoutDirection, label: &'static str| {
            direction.apply(
                Button::new(id, label, change_locale.clone())
                    .with_value(state.action_value(tag))
                    .render(true),
                tag,
            )
        };
    let en_btn = locale_button("language-en", "en", LayoutDirection::LeftToRight, "English");
    let fr_btn = locale_button(
        "language-fr",
        "fr",
        LayoutDirection::LeftToRight,
        "Français",
    );
    let ja_btn = locale_button("language-ja", "ja", LayoutDirection::LeftToRight, "日本語");
    let ar_btn = locale_button("language-ar", "ar", LayoutDirection::RightToLeft, "العربية");
    foundation_ui_runtime::html! {
        <Stack id="language-case" class="explorer-story-screen" lang={locale.tag()} dir={locale.direction()}>
            {navigation_title}
            {crate::stories::explorer::catalog::live::story_control(state, language.case.name)}
            <Scroll id="language-scroll">
                <Stack id="language-content" class="explorer-language" align="start" padding="20" spacing="24">
                    <Stack id="language-header" align="start" spacing="12">
                        {show_catalog}
                        {language_heading}
                    </Stack>
                    <Stack id="language-file-details" align="start" spacing="12">
                        {files_heading}
                        {file_btn}{file_menu(language, render)}{files}
                        {counter(render)}
                        <Text id="selected-photo">{selected}</Text>
                        {refresh_files}
                    </Stack>
                    <Stack id="language-controls" align="start" spacing="22">
                        {options_heading}
                        {en_btn}
                        {fr_btn}
                        {ja_btn}
                        {ar_btn}
                    </Stack>
                </Stack>
            </Scroll>
        </Stack>
    }
}

/// Render the initial server view for a language story case.
///
/// # Errors
/// Return an error when the server document cannot be created or rendered.
#[cfg(not(target_family = "wasm"))]
pub fn initial_case(ctx: &Context, case: LanguageCase) -> Result<Html, ErrorTrace<ActionError>> {
    initial_view(ctx, case, Section::Stories, |state| {
        screen::<true>(state, ctx)
    })
}

fn update(ctx: &Context, render: &Context, name: &str, view: Html) -> ActionResult {
    place(
        render,
        ctx.receiver(),
        PlacementKind::Swap,
        Target::Named(format!("#{name}")),
        None,
        Some(view),
        None::<&()>,
    )
}

/// Open an individually named case or the case selected from the catalog.
#[derive(Debug)]
pub struct Open<const SERVER: bool>(LanguageCase);

impl<const SERVER: bool> Open<SERVER> {
    /// Use the route's case when the view is opened without an input event.
    #[must_use]
    pub const fn new(case: LanguageCase) -> Self {
        Self(case)
    }
}

#[foundation_ui_runtime::view_defaults(name = "open_language")]
impl<const SERVER: bool> RenderPlatform for Open<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        with_state::<SERVER, _>(ctx, &event.input_value, |state, argument| {
            let case = if event.event_name.is_empty() {
                self.0
            } else {
                CASES
                    .iter()
                    .copied()
                    .find(|case| case.name == argument)
                    .ok_or_else(|| input_error("Choose a registered language case"))?
            };
            if uses_mounted_updates::<SERVER>(ctx) && !event.event_name.is_empty() {
                state.check_event(case.name, &event)?;
            }
            open::<SERVER>(ctx, state, case)
        })?
    }
}

pub(super) fn open<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
    case: LanguageCase,
) -> ActionResult {
    let guard = state.enter_route(crate::stories::explorer::document::NavRoute::Story(
        crate::stories::explorer::document::StoryRoute::Language(case.name),
    ));
    let previous = state.enter_language(case);
    let render = render_context(ctx, state);
    let view = match screen::<SERVER>(state, &render) {
        Ok(view) => view,
        Err(error) => {
            if let Some(previous) = previous {
                state.case = previous;
            }
            state.rollback_route(guard);
            return Err(error);
        }
    };
    if let Err(error) = open_view::<SERVER>(ctx, &render, state, &view) {
        if let Some(previous) = previous {
            state.case = previous;
        }
        state.rollback_route(guard);
        return Err(error);
    }
    Ok(())
}

struct ChangeLocale<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "change_language")]
impl<const SERVER: bool> RenderPlatform for ChangeLocale<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        with_state::<SERVER, _>(ctx, &event.input_value, |state, argument| {
            let locale = Locale::from_tag(argument)
                .ok_or_else(|| input_error("Choose a supported language"))?;
            let mounted = uses_mounted_updates::<SERVER>(ctx);
            if mounted {
                state.check_event(&format!("language-{}", locale.tag()), &event)?;
            }
            state.selected_locale = Some(locale);
            let render = render_context(ctx, state);
            let language = language(state)?;
            if mounted {
                let view = screen_content::<SERVER>(state, language, render.inner(), false);
                let mut regions = vec![
                    "language-case",
                    "language-navigation",
                    "show-catalog",
                    "language-heading",
                    "files-heading",
                    "file-command",
                    "photo-counter",
                    "selected-photo",
                    "refresh-file-list",
                    "language-options",
                ];
                if language.menu_open {
                    regions.push("file-menu-count");
                }
                return state
                    .mounted_view()?
                    .refresh(&render, ctx.receiver(), &view, &regions);
            }
            #[cfg(not(target_family = "wasm"))]
            if SERVER && ctx.surface() == MountSurface::Web {
                if let Some(replace) =
                    ctx.inner()
                        .get::<crate::stories::explorer::document::WebReplaceChildren>()
                {
                    let view = screen_content::<SERVER>(state, language, render.inner(), true);
                    let operation = (replace.0)(render.inner(), "language-browser-view", &view)?;
                    ctx.receiver().render_op(operation);
                    return Ok(());
                }
            }
            update(
                ctx,
                &render,
                "language-case",
                screen_content::<SERVER>(state, language, render.inner(), false),
            )
        })?
    }
}

struct RefreshList<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "refresh_language_files")]
impl<const SERVER: bool> RenderPlatform for RefreshList<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        with_state::<SERVER, _>(ctx, &event.input_value, |state, _| {
            let mounted = uses_mounted_updates::<SERVER>(ctx);
            if mounted {
                state.check_event("refresh-file-list", &event)?;
            }
            let files = language_mut(state)?;
            files.show_archive = !files.show_archive;
            let render = render_context(ctx, state);
            let files = file_list(language(state)?);
            if mounted {
                state
                    .mounted_view()?
                    .refresh(&render, ctx.receiver(), &files, &["next-file"])
            } else {
                update(ctx, &render, "language-files", files)
            }
        })?
    }
}

struct OpenFile<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "open_language_file")]
impl<const SERVER: bool> RenderPlatform for OpenFile<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        with_state::<SERVER, _>(ctx, &event.input_value, |state, _| {
            let mounted = uses_mounted_updates::<SERVER>(ctx);
            if mounted {
                state.check_event("file-command", &event)?;
            }
            let menu = language_mut(state)?;
            if !menu.menu_open {
                menu.menu_open = true;
                menu.menu_opens += 1;
            }
            let render = render_context(ctx, state);
            let menu = file_menu(language(state)?, render.inner());
            if mounted {
                state.mounted_view()?.refresh(
                    &render,
                    ctx.receiver(),
                    &menu,
                    &["file-menu", "file-menu-count"],
                )
            } else {
                update(ctx, &render, "file-menu", menu)
            }
        })?
    }
}

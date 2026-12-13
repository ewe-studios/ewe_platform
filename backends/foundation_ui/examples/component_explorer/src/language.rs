//! Present the seven language cases through one named view.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "The actions queue their frames immediately through the asynchronous host contract."
)]

use std::{
    borrow::Cow,
    sync::{Arc, Mutex},
};

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_i18n::{MessageKey, RenderLanguage, Resolver};
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{RenderPlatform, Target, full_view, place, template_types::Html},
};
use foundation_ui_wire::{ErrorCode, PlacementKind};

mod generated {
    include!(concat!(env!("OUT_DIR"), "/i18n.catalog.rs"));
}

/// An independently launchable language example.
#[derive(Clone, Copy, Debug)]
pub struct LanguageCase {
    /// The stable name used in the catalog and the launch path.
    pub name: &'static str,
    title: fn(&Ctx) -> Cow<'static, str>,
    group: Group,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Group {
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

#[derive(Clone, Copy, Debug)]
enum Locale {
    English,
    French,
    Japanese,
    Arabic,
}

impl Locale {
    const fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::French => "fr",
            Self::Japanese => "ja",
            Self::Arabic => "ar",
        }
    }

    fn from_tag(tag: &str) -> Option<Self> {
        [Self::English, Self::French, Self::Japanese, Self::Arabic]
            .into_iter()
            .find(|locale| locale.tag() == tag)
    }
}

struct State {
    case: LanguageCase,
    selected_locale: Option<Locale>,
    file_name: &'static str,
    show_archive: bool,
    menu_open: bool,
    menu_opens: usize,
}

impl State {
    fn new(case: LanguageCase) -> Self {
        Self {
            case,
            selected_locale: None,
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

    fn locale(&self) -> Locale {
        self.selected_locale.unwrap_or_else(|| {
            if self.case.name == "updated-list" {
                Locale::French
            } else {
                Locale::English
            }
        })
    }

    fn render_language(&self) -> RenderLanguage {
        let omitted_key = match self.case.name {
            "missing-command" => Some("File"),
            "missing-counter" => Some("photo-counter"),
            _ => None,
        };
        RenderLanguage::new(
            self.locale().tag(),
            1,
            Arc::new(CaseCatalog { omitted_key }),
        )
    }
}

struct CaseCatalog {
    omitted_key: Option<&'static str>,
}

impl Resolver for CaseCatalog {
    fn pattern(&self, language: &str, key: MessageKey) -> Option<Cow<'_, str>> {
        if language == "fr" && self.omitted_key == Some(key.id()) {
            None
        } else {
            generated::Catalog
                .pattern(language, key)
                .map(|pattern| Cow::Owned(pattern.into_owned()))
        }
    }
}

struct Session(Mutex<State>);

pub(super) fn install(ctx: &Ctx) {
    ctx.store(Session(Mutex::new(State::new(CASES[0]))));
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    actions.register(Catalog::<SERVER>)?;
    actions.register(Open::<SERVER>::new(CASES[0]))?;
    actions.register(ChangeLocale::<SERVER>)?;
    actions.register(RefreshList::<SERVER>)?;
    actions.register(OpenFile::<SERVER>)?;
    Ok(())
}

fn input_error(message: &'static str) -> ErrorTrace<ActionError> {
    ErrorTrace::new(ActionError::new(ErrorCode::InvalidInput, message))
}

fn with_state<T>(
    ctx: &Context,
    f: impl FnOnce(&mut State) -> T,
) -> Result<T, ErrorTrace<ActionError>> {
    let session = ctx
        .get::<Session>()
        .ok_or_else(|| input_error("The language session is unavailable"))?;
    let mut state = session
        .0
        .lock()
        .map_err(|_| input_error("Cannot read the language session"))?;
    Ok(f(&mut state))
}

const fn origin<const SERVER: bool>() -> Origin {
    if SERVER { Origin::Server } else { Origin::Host }
}

pub(super) fn catalog<const SERVER: bool>(render: &Ctx) -> Html {
    let group = |group| {
        CASES.iter().filter(|case| case.group == group).map(|case| {
            foundation_ui_runtime::html! { <Button id={case.name} value={case.name} on:tap={Open::<SERVER>}>{(case.title)(render)}</Button> }
        }).collect::<Vec<_>>()
    };
    foundation_ui_runtime::html! {
        <Stack id="component-catalog">
            <NavigationTitle id="catalog-title">Components</NavigationTitle>
            <Scroll>
                <Stack class="explorer-catalog" align="start" padding="20" spacing="22">
                    <SheetTitle id="command-group">Language and commands</SheetTitle>
                    {group(Group::Command)}
                    <SheetTitle id="catalog-group">Message catalog</SheetTitle>
                    {group(Group::Catalog)}
                </Stack>
            </Scroll>
        </Stack>
    }
}

fn file_command<const SERVER: bool>() -> Html {
    foundation_ui_runtime::html! {
        <Button id="file-command" a11y_label="File" on:tap={OpenFile::<SERVER>}>File</Button>
    }
}

fn file_list(state: &State) -> Html {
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

fn file_menu(state: &State, render: &Ctx) -> Html {
    let count =
        foundation_i18n::text!(render, "File menu opens: {count}", count = state.menu_opens);
    foundation_ui_runtime::html! {
        <Stack id="file-menu" hidden={!state.menu_open}>
            <Text id="file-menu-count">{count}</Text>
        </Stack>
    }
}

struct ScreenCopy {
    navigation: Html,
    catalog: Html,
    heading: Html,
    files: Html,
    command: Html,
    menu: Html,
    counter: Html,
    selected: Html,
    refresh: Html,
    options: Html,
}

impl ScreenCopy {
    fn new<const SERVER: bool>(state: &State, render: &Ctx) -> Self {
        let title = (state.case.title)(render);
        let selected = foundation_i18n::text!(render, "Selected photo: {photo}", photo = 2);
        Self {
            navigation: foundation_ui_runtime::html! { <NavigationTitle id="language-navigation">Language</NavigationTitle> },
            catalog: foundation_ui_runtime::html! { <Button id="show-catalog" on:tap={Catalog::<SERVER>}>Components</Button> },
            heading: foundation_ui_runtime::html! { <SheetTitle id="language-heading">{title}</SheetTitle> },
            files: foundation_ui_runtime::html! { <SheetTitle id="files-heading">Files</SheetTitle> },
            command: file_command::<SERVER>(),
            menu: file_menu(state, render),
            counter: counter(render),
            selected: foundation_ui_runtime::html! { <Text id="selected-photo">{selected}</Text> },
            refresh: foundation_ui_runtime::html! { <Button id="refresh-file-list" on:tap={RefreshList::<SERVER>}>Refresh file list</Button> },
            options: foundation_ui_runtime::html! { <SheetTitle id="language-options">Language options</SheetTitle> },
        }
    }
}

fn screen<const SERVER: bool>(state: &State, render: &Ctx) -> Html {
    let copy = ScreenCopy::new::<SERVER>(state, render);
    foundation_ui_runtime::html! {
        <Stack id="language-case">
            {copy.navigation}
            <Scroll>
                <Stack class="explorer-language" align="start" padding="20" spacing="24">
                    <Stack align="start" spacing="12">{copy.catalog}{copy.heading}</Stack>
                    <Stack align="start" spacing="12">
                        {copy.files}{copy.command}{copy.menu}{file_list(state)}
                        {copy.counter}{copy.selected}{copy.refresh}
                    </Stack>
                    <Stack align="start" spacing="22">
                        {copy.options}
                        <Button id="language-en" value="en" on:tap={ChangeLocale::<SERVER>}>{"English"}</Button>
                        <Button id="language-fr" value="fr" on:tap={ChangeLocale::<SERVER>}>{"Français"}</Button>
                        <Button id="language-ja" value="ja" on:tap={ChangeLocale::<SERVER>}>{"日本語"}</Button>
                        <Button id="language-ar" value="ar" on:tap={ChangeLocale::<SERVER>}>{"العربية"}</Button>
                    </Stack>
                </Stack>
            </Scroll>
        </Stack>
    }
}

fn render_context(ctx: &Context, state: &State) -> Context {
    let snapshot = ctx.inner().fork();
    snapshot.store(state.render_language());
    Context::for_render_on_platform(snapshot, ctx.surface(), ctx.platform())
}

fn show_catalog<const SERVER: bool>(ctx: &Context) -> ActionResult {
    let render = with_state(ctx, |state| render_context(ctx, state))?;
    full_view(
        &render,
        ctx.receiver(),
        &catalog::<SERVER>(render.inner()),
        None::<&()>,
    )
}

struct Catalog<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "component_catalog")]
impl<const SERVER: bool> RenderPlatform for Catalog<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        show_catalog::<SERVER>(ctx)
    }
}

#[cfg(all(feature = "server", not(target_family = "wasm")))]
pub(super) fn initial_catalog(ctx: &Context) -> Result<Html, ErrorTrace<ActionError>> {
    with_state(ctx, |state| {
        ctx.inner().store(state.render_language());
        catalog::<true>(ctx.inner())
    })
}

#[cfg(all(feature = "server", not(target_family = "wasm")))]
pub(super) fn initial_case(
    ctx: &Context,
    case: LanguageCase,
) -> Result<Html, ErrorTrace<ActionError>> {
    with_state(ctx, |state| {
        *state = State::new(case);
        ctx.inner().store(state.render_language());
        screen::<true>(state, ctx.inner())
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
        let case = if event.event_name.is_empty() {
            self.0
        } else {
            CASES
                .iter()
                .copied()
                .find(|case| case.name == event.input_value)
                .ok_or_else(|| input_error("Choose a registered language case"))?
        };
        with_state(ctx, |state| {
            if state.case.name != case.name {
                let selected_locale = state.selected_locale;
                *state = State::new(case);
                state.selected_locale = selected_locale;
            }
            let render = render_context(ctx, state);
            full_view(
                &render,
                ctx.receiver(),
                &screen::<SERVER>(state, render.inner()),
                None::<&()>,
            )
        })?
    }
}

struct ChangeLocale<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "change_language")]
impl<const SERVER: bool> RenderPlatform for ChangeLocale<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let locale = Locale::from_tag(&event.input_value)
            .ok_or_else(|| input_error("Choose a supported language"))?;
        with_state(ctx, |state| {
            state.selected_locale = Some(locale);
            let render = render_context(ctx, state);
            let copy = ScreenCopy::new::<SERVER>(state, render.inner());
            for (name, view) in [
                ("language-navigation", copy.navigation),
                ("show-catalog", copy.catalog),
                ("language-heading", copy.heading),
                ("files-heading", copy.files),
                ("file-command", copy.command),
                ("file-menu", copy.menu),
                ("photo-counter", copy.counter),
                ("selected-photo", copy.selected),
                ("refresh-file-list", copy.refresh),
                ("language-options", copy.options),
            ] {
                update(ctx, &render, name, view)?;
            }
            Ok(())
        })?
    }
}

struct RefreshList<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "refresh_language_files")]
impl<const SERVER: bool> RenderPlatform for RefreshList<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        with_state(ctx, |state| {
            state.show_archive = !state.show_archive;
            update(
                ctx,
                &render_context(ctx, state),
                "language-files",
                file_list(state),
            )
        })?
    }
}

struct OpenFile<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "open_language_file")]
impl<const SERVER: bool> RenderPlatform for OpenFile<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        with_state(ctx, |state| {
            if !state.menu_open {
                state.menu_open = true;
                state.menu_opens += 1;
            }
            let render = render_context(ctx, state);
            update(ctx, &render, "file-menu", file_menu(state, render.inner()))
        })?
    }
}

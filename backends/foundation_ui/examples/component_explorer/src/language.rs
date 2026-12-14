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
    view::{
        full_view, full_view_with_mount, place, template_types::Html, MountedView, RenderPlatform,
        Target,
    },
};
use foundation_ui_wire::{ErrorCode, MountSurface, PlacementKind};

#[cfg(all(feature = "server", not(target_family = "wasm")))]
pub(super) mod sessions;
#[cfg(all(feature = "server", not(target_family = "wasm")))]
use foundation_ui_runtime::view::ViewIds;
#[cfg(all(feature = "server", not(target_family = "wasm")))]
use sessions::{SessionToken, Sessions};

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

    const fn direction(self) -> &'static str {
        match self {
            Self::Arabic => "rtl",
            Self::English | Self::French | Self::Japanese => "ltr",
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
    mount: Option<MountedView>,
    #[cfg(all(feature = "server", not(target_family = "wasm")))]
    session_token: Option<SessionToken>,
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
            mount: None,
            #[cfg(all(feature = "server", not(target_family = "wasm")))]
            session_token: None,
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

    fn change_case(&mut self, case: LanguageCase) {
        if self.case.name != case.name {
            *self = Self {
                selected_locale: self.selected_locale,
                #[cfg(all(feature = "server", not(target_family = "wasm")))]
                session_token: self.session_token,
                ..Self::new(case)
            };
        }
    }

    #[cfg_attr(
        not(all(feature = "server", not(target_family = "wasm"))),
        expect(clippy::unused_self, reason = "The Local view has no server token")
    )]
    fn action_value(&self, argument: &'static str) -> Cow<'static, str> {
        #[cfg(all(feature = "server", not(target_family = "wasm")))]
        if let Some(token) = self.session_token {
            return Cow::Owned(token.value(argument));
        }
        Cow::Borrowed(argument)
    }

    fn mounted_view(&self) -> Result<&MountedView, ErrorTrace<ActionError>> {
        self.mount
            .as_ref()
            .ok_or_else(|| input_error("The language view is no longer active"))
    }

    fn check_event(&self, name: &str, event: &Interaction<()>) -> ActionResult {
        let mount = self.mounted_view()?;
        if mount.owns_event(name, event) || (event.event_name.is_empty() && mount.contains(name)) {
            Ok(())
        } else {
            Err(input_error("The language control is no longer active"))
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

#[cfg(all(feature = "server", not(target_family = "wasm")))]
struct InitialDocument(Arc<Session>);

impl Session {
    fn with<T>(&self, f: impl FnOnce(&mut State) -> T) -> Result<T, ErrorTrace<ActionError>> {
        let mut state = self
            .0
            .lock()
            .map_err(|_| input_error("Cannot read the language session"))?;
        Ok(f(&mut state))
    }
}

pub(super) fn install(ctx: &Ctx) {
    ctx.store(Session(Mutex::new(State::new(CASES[0]))));
}

#[cfg(all(feature = "server", not(target_family = "wasm")))]
pub(super) fn install_server(ctx: &Ctx) {
    drop(ctx.get_or_insert(ViewIds::for_origin(Origin::Server)));
    ctx.store(Sessions::new(
        ctx.get_cloned::<sessions::SessionConfig>()
            .unwrap_or_default(),
    ));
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

#[cfg(all(feature = "server", not(target_family = "wasm")))]
fn server_sessions(ctx: &Context) -> Result<Arc<Sessions>, ErrorTrace<ActionError>> {
    ctx.get::<Sessions>()
        .ok_or_else(|| input_error("The explorer view service is unavailable"))
}

#[cfg(all(feature = "server", not(target_family = "wasm")))]
fn new_document(
    ctx: &Context,
    case: LanguageCase,
) -> Result<Arc<Session>, ErrorTrace<ActionError>> {
    server_sessions(ctx)?.create(ctx.inner(), State::new(case))
}

fn with_state<const SERVER: bool, T>(
    ctx: &Context,
    value: &str,
    f: impl FnOnce(&mut State, &str) -> T,
) -> Result<T, ErrorTrace<ActionError>> {
    if SERVER {
        #[cfg(all(feature = "server", not(target_family = "wasm")))]
        {
            let (token, argument) = SessionToken::split(value)?;
            return server_sessions(ctx)?
                .get(ctx.inner(), token)?
                .with(|state| f(state, argument));
        }
        #[cfg(not(all(feature = "server", not(target_family = "wasm"))))]
        return Err(input_error("The explorer server is unavailable"));
    }
    let session = ctx
        .get::<Session>()
        .ok_or_else(|| input_error("The language session is unavailable"))?;
    session.with(|state| f(state, value))
}

const fn origin<const SERVER: bool>() -> Origin {
    if SERVER {
        Origin::Server
    } else {
        Origin::Host
    }
}

fn catalog<const SERVER: bool>(state: &State, render: &Ctx) -> Html {
    let locale = state.locale();
    let group = |group| {
        CASES.iter().filter(|case| case.group == group).map(|case| {
            foundation_ui_runtime::html! { <Button id={case.name} value={state.action_value(case.name)} on:tap={Open::<SERVER>}>{(case.title)(render)}</Button> }
        }).collect::<Vec<_>>()
    };
    foundation_ui_runtime::html! {
        <Stack id="component-catalog" lang={locale.tag()} dir={locale.direction()}>
            <NavigationTitle id="catalog-title">Components</NavigationTitle>
            <Scroll id="catalog-scroll">
                <Stack id="catalog-content" class="explorer-catalog" align="start" padding="20" spacing="22">
                    <SheetTitle id="command-group">Language and commands</SheetTitle>
                    {group(Group::Command)}
                    <SheetTitle id="catalog-group">Message catalog</SheetTitle>
                    {group(Group::Catalog)}
                </Stack>
            </Scroll>
        </Stack>
    }
}

fn file_command<const SERVER: bool>(state: &State) -> Html {
    foundation_ui_runtime::html! {
        <Button id="file-command" a11y_label="File" value={state.action_value("")} on:tap={OpenFile::<SERVER>}>File</Button>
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

fn screen<const SERVER: bool>(state: &State, render: &Context) -> Html {
    let browser_server = SERVER && render.surface() == MountSurface::Web;
    let view = screen_content::<SERVER>(state, render.inner(), browser_server);
    if browser_server {
        foundation_ui_runtime::html! { <div id="language-browser-view">{view}</div> }
    } else {
        view
    }
}

fn screen_content<const SERVER: bool>(state: &State, render: &Ctx, retain_files: bool) -> Html {
    let title = (state.case.title)(render);
    let selected = foundation_i18n::text!(render, "Selected photo: {photo}", photo = 2);
    let locale = state.locale();
    let files = file_list(state);
    let files = if retain_files {
        foundation_ui_runtime::html! { <div id="file-list-region" data-ignore-morph="">{files}</div> }
    } else {
        files
    };
    foundation_ui_runtime::html! {
        <Stack id="language-case" lang={locale.tag()} dir={locale.direction()}>
            <NavigationTitle id="language-navigation">Language</NavigationTitle>
            <Scroll id="language-scroll">
                <Stack id="language-content" class="explorer-language" align="start" padding="20" spacing="24">
                    <Stack id="language-header" align="start" spacing="12">
                        <Button id="show-catalog" value={state.action_value("")} on:tap={Catalog::<SERVER>}>Components</Button>
                        <SheetTitle id="language-heading">{title}</SheetTitle>
                    </Stack>
                    <Stack id="language-file-details" align="start" spacing="12">
                        <SheetTitle id="files-heading">Files</SheetTitle>
                        {file_command::<SERVER>(state)}{file_menu(state, render)}{files}
                        {counter(render)}
                        <Text id="selected-photo">{selected}</Text>
                        <Button id="refresh-file-list" value={state.action_value("")} on:tap={RefreshList::<SERVER>}>Refresh file list</Button>
                    </Stack>
                    <Stack id="language-controls" align="start" spacing="22">
                        <SheetTitle id="language-options">Language options</SheetTitle>
                        <Button id="language-en" lang="en" dir="ltr" value={state.action_value("en")} on:tap={ChangeLocale::<SERVER>}>{"English"}</Button>
                        <Button id="language-fr" lang="fr" dir="ltr" value={state.action_value("fr")} on:tap={ChangeLocale::<SERVER>}>{"Français"}</Button>
                        <Button id="language-ja" lang="ja" dir="ltr" value={state.action_value("ja")} on:tap={ChangeLocale::<SERVER>}>{"日本語"}</Button>
                        <Button id="language-ar" lang="ar" dir="rtl" value={state.action_value("ar")} on:tap={ChangeLocale::<SERVER>}>{"العربية"}</Button>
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

fn uses_mounted_updates<const SERVER: bool>(ctx: &Context) -> bool {
    !SERVER || ctx.surface() == MountSurface::Native
}

fn open_view<const SERVER: bool>(
    ctx: &Context,
    render: &Context,
    state: &mut State,
    view: &Html,
) -> ActionResult {
    if uses_mounted_updates::<SERVER>(ctx) {
        state.mount = full_view_with_mount(render, ctx.receiver(), view, None::<&()>)?;
        Ok(())
    } else {
        full_view(render, ctx.receiver(), view, None::<&()>)
    }
}

fn show_catalog<const SERVER: bool>(ctx: &Context, state: &mut State) -> ActionResult {
    let render = render_context(ctx, state);
    let view = catalog::<SERVER>(state, render.inner());
    open_view::<SERVER>(ctx, &render, state, &view)
}

struct Catalog<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "component_catalog")]
impl<const SERVER: bool> RenderPlatform for Catalog<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        #[cfg(all(feature = "server", not(target_family = "wasm")))]
        if SERVER && event.event_name.is_empty() && event.input_value.is_empty() {
            return new_document(ctx, CASES[0])?
                .with(|state| show_catalog::<SERVER>(ctx, state))?;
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
    initial_view(ctx, CASES[0], |state| catalog::<true>(state, ctx.inner()))
}

#[cfg(all(feature = "server", not(target_family = "wasm")))]
pub(super) fn initial_case(
    ctx: &Context,
    case: LanguageCase,
) -> Result<Html, ErrorTrace<ActionError>> {
    initial_view(ctx, case, |state| screen::<true>(state, ctx))
}

#[cfg(all(feature = "server", not(target_family = "wasm")))]
fn initial_view(
    ctx: &Context,
    case: LanguageCase,
    render: impl FnOnce(&State) -> Html,
) -> Result<Html, ErrorTrace<ActionError>> {
    let document = new_document(ctx, case)?;
    let view = document.with(|state| {
        ctx.inner().store(state.render_language());
        render(state)
    })?;
    if ctx.surface() == MountSurface::Native {
        ctx.inner().store(InitialDocument(document));
    }
    Ok(view)
}

#[cfg(all(feature = "server", not(target_family = "wasm")))]
pub(super) fn capture_mount(ctx: &Ctx, mount: MountedView) -> ActionResult {
    let document = ctx
        .remove::<InitialDocument>()
        .ok_or_else(|| input_error("The initial language document is unavailable"))?;
    document.0.with(|state| state.mount = Some(mount))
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
            state.change_case(case);
            let render = render_context(ctx, state);
            let view = screen::<SERVER>(state, &render);
            open_view::<SERVER>(ctx, &render, state, &view)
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
        with_state::<SERVER, _>(ctx, &event.input_value, |state, argument| {
            let locale = Locale::from_tag(argument)
                .ok_or_else(|| input_error("Choose a supported language"))?;
            let mounted = uses_mounted_updates::<SERVER>(ctx);
            if mounted {
                state.check_event(&format!("language-{}", locale.tag()), &event)?;
            }
            state.selected_locale = Some(locale);
            let render = render_context(ctx, state);
            if mounted {
                let view = screen_content::<SERVER>(state, render.inner(), false);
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
                if state.menu_open {
                    regions.push("file-menu-count");
                }
                return state
                    .mounted_view()?
                    .refresh(&render, ctx.receiver(), &view, &regions);
            }
            #[cfg(all(feature = "server", not(target_family = "wasm")))]
            if SERVER && ctx.surface() == MountSurface::Web {
                let view = screen_content::<SERVER>(state, render.inner(), true);
                let operation = foundation_ui_http::replace_named_children(
                    render.inner(),
                    "language-browser-view",
                    &view,
                )
                .map_err(|error| {
                    ErrorTrace::new(ActionError::new(ErrorCode::ActionFailed, error.to_string()))
                })?;
                ctx.receiver().render_op(operation);
                return Ok(());
            }
            update(
                ctx,
                &render,
                "language-case",
                screen_content::<SERVER>(state, render.inner(), false),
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
            state.show_archive = !state.show_archive;
            let render = render_context(ctx, state);
            let files = file_list(state);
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
            if !state.menu_open {
                state.menu_open = true;
                state.menu_opens += 1;
            }
            let render = render_context(ctx, state);
            let menu = file_menu(state, render.inner());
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

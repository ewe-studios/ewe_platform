//! Keep Explorer navigation and separate demonstration and workflow state.

use std::{
    borrow::Cow,
    collections::VecDeque,
    sync::{Arc, Mutex},
};

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_i18n::{MessageKey, RenderLanguage, Resolver};
use foundation_ui_runtime::{
    action::{ActionError, ActionResult, Context, Interaction, Origin},
    view::{full_view, full_view_with_mount, template_types::Html, MountedView},
};
use foundation_ui_wire::{ErrorCode, MountSurface};

use crate::stories::explorer::{
    catalog::{Section, StoryCategory},
    collection::Collection,
    interrupt::Interruption,
    language::{self, LanguageCase, LanguageState},
    message::Message,
    order::Order,
    panels,
    settings::Settings,
    visuals::Visuals,
    workspace::Workspace,
};

#[cfg(not(target_family = "wasm"))]
pub mod sessions;
#[cfg(not(target_family = "wasm"))]
use foundation_ui_runtime::view::ViewIds;
#[cfg(not(target_family = "wasm"))]
use sessions::{SessionToken, Sessions};

mod generated {
    include!(concat!(env!("OUT_DIR"), "/i18n.catalog.rs"));
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Locale {
    English,
    Chinese,
    French,
    Japanese,
    Arabic,
}

impl Locale {
    pub(super) const fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Chinese => "zh",
            Self::French => "fr",
            Self::Japanese => "ja",
            Self::Arabic => "ar",
        }
    }

    pub(super) const fn direction(self) -> &'static str {
        match self {
            Self::Arabic => "rtl",
            Self::English | Self::Chinese | Self::French | Self::Japanese => "ltr",
        }
    }

    pub(super) fn from_tag(tag: &str) -> Option<Self> {
        [
            Self::English,
            Self::Chinese,
            Self::French,
            Self::Japanese,
            Self::Arabic,
        ]
        .into_iter()
        .find(|locale| locale.tag() == tag)
    }
}

pub(super) enum CaseState {
    Language(LanguageState),
    Settings(Settings),
    Order(Order),
    Workspace(Workspace),
    Collection(Collection),
    Visuals(Visuals),
    Interruption(Interruption),
    Message(Message),
}

pub(super) enum Appearance {
    System,
    Inverted,
}
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Delivery {
    Standard,
    LiveDesktop,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum StoryRoute {
    Language(&'static str),
    Settings(&'static str),
    Order(&'static str),
    Workspace(&'static str),
    Collection(&'static str),
    Visuals(&'static str),
    Interruption(&'static str),
    Message(&'static str),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum NavRoute {
    Catalog(Section),
    Component(&'static str),
    Story(StoryRoute),
}

/// Navigation history limits for an Explorer document.
///
/// The default depth of 64 matches browser-style session history caps while
/// bounding memory per server session.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NavigationConfig {
    pub max_history_depth: usize,
}

impl Default for NavigationConfig {
    fn default() -> Self {
        Self {
            max_history_depth: 64,
        }
    }
}

impl NavigationConfig {
    /// Override the maximum number of navigation history entries kept per session.
    #[must_use]
    pub const fn with_max_history_depth(mut self, max_history_depth: usize) -> Self {
        self.max_history_depth = max_history_depth;
        self
    }
}

#[derive(Clone, Copy)]
pub(super) struct RouteGuard {
    previous_route: NavRoute,
    pushed: bool,
    evicted: Option<NavRoute>,
}

pub(super) struct Document {
    pub(super) delivery: Delivery,
    pub(super) section: Section,
    pub(super) component_search: String,
    pub(super) panel_search: String,
    pub(super) category: Option<panels::Category>,
    pub(super) category_open: bool,
    pub(super) story_search: String,
    pub(super) story_category: Option<StoryCategory>,
    pub(super) story_category_open: bool,
    pub(super) selected_panel: Option<&'static str>,
    pub(super) panel_state: Box<panels::State>,
    pub(super) panel_open: bool,
    pub(super) current_route: NavRoute,
    pub(super) history: VecDeque<NavRoute>,
    pub(super) navigation: NavigationConfig,
    pub(super) appearance: Appearance,
    pub(super) case: CaseState,
    pub(super) selected_locale: Option<Locale>,
    pub(super) mount: Option<MountedView>,
    #[cfg(not(target_family = "wasm"))]
    session_token: Option<SessionToken>,
}

impl Document {
    fn new(case: LanguageCase, navigation: NavigationConfig) -> Self {
        let section = Section::default();
        Self {
            delivery: Delivery::Standard,
            section,
            component_search: String::new(),
            panel_search: String::new(),
            category: None,
            category_open: false,
            story_search: String::new(),
            story_category: None,
            story_category_open: false,
            selected_panel: None,
            panel_state: Box::default(),
            panel_open: false,
            current_route: NavRoute::Catalog(section),
            history: VecDeque::new(),
            navigation,
            appearance: Appearance::System,
            case: CaseState::Language(LanguageState::new(case)),
            selected_locale: None,
            mount: None,
            #[cfg(not(target_family = "wasm"))]
            session_token: None,
        }
    }

    pub(super) fn enter_route(&mut self, next: NavRoute) -> RouteGuard {
        let previous_route = self.current_route;
        if self.current_route == next {
            return RouteGuard {
                previous_route,
                pushed: false,
                evicted: None,
            };
        }
        let max_depth = self.navigation.max_history_depth;
        let mut evicted = None;
        let pushed = if max_depth == 0 {
            false
        } else {
            if self.history.len() >= max_depth {
                evicted = self.history.pop_front();
            }
            self.history.push_back(self.current_route);
            true
        };
        self.current_route = next;
        RouteGuard {
            previous_route,
            pushed,
            evicted,
        }
    }

    pub(super) fn rollback_route(&mut self, guard: RouteGuard) {
        if guard.pushed {
            self.history.pop_back();
            if let Some(oldest) = guard.evicted {
                self.history.push_front(oldest);
            }
        }
        self.current_route = guard.previous_route;
    }

    pub(super) fn peek_previous_route(&self) -> Option<NavRoute> {
        self.history.back().copied()
    }

    pub(super) fn commit_pop_route(&mut self) {
        let _ = self.history.pop_back();
    }

    pub(super) fn set_catalog_section(&mut self, section: Section) {
        self.section = section;
        if !self.panel_open && matches!(self.current_route, NavRoute::Catalog(_)) {
            self.current_route = NavRoute::Catalog(section);
        }
    }

    #[cfg_attr(
        target_family = "wasm",
        expect(clippy::unused_self, reason = "The Local view has no server token")
    )]
    pub(super) fn action_value(&self, argument: impl Into<Cow<'static, str>>) -> Cow<'static, str> {
        let argument = argument.into();
        #[cfg(not(target_family = "wasm"))]
        if let Some(token) = self.session_token {
            return Cow::Owned(token.value(&argument));
        }
        argument
    }

    pub(super) fn mounted_view(&self) -> Result<&MountedView, ErrorTrace<ActionError>> {
        self.mount
            .as_ref()
            .ok_or_else(|| input_error("The explorer view is no longer active"))
    }

    pub(super) fn check_event<T>(&self, name: &str, event: &Interaction<T>) -> ActionResult {
        let mount = self.mounted_view()?;
        let from_related_story =
            self.panel_open && mount.owns_event(&format!("related-{name}"), event);
        if mount.owns_event(name, event)
            || from_related_story
            || (event.event_name.is_empty() && mount.contains(name))
        {
            Ok(())
        } else {
            Err(input_error("The explorer control is no longer active"))
        }
    }

    pub(super) fn enter_language(&mut self, case: LanguageCase) -> Option<CaseState> {
        if matches!(&self.case, CaseState::Language(current) if current.case.name == case.name) {
            None
        } else {
            Some(std::mem::replace(
                &mut self.case,
                CaseState::Language(LanguageState::new(case)),
            ))
        }
    }

    pub(super) fn locale(&self) -> Locale {
        self.selected_locale.unwrap_or_else(|| match &self.case {
            CaseState::Language(state) if state.case.name == "updated-list" => Locale::French,
            _ => Locale::English,
        })
    }

    fn render_language(&self) -> RenderLanguage {
        let omitted_key = match &self.case {
            CaseState::Language(state) if state.case.name == "missing-command" => Some("File"),
            CaseState::Language(state) if state.case.name == "missing-counter" => {
                Some("photo-counter")
            }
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
    fn pattern(&self, language: &str, key: MessageKey) -> Option<Cow<'static, str>> {
        if language == "fr" && self.omitted_key == Some(key.id()) {
            None
        } else {
            generated::Catalog
                .pattern(language, key)
                .map(|pattern| Cow::Owned(pattern.into_owned()))
        }
    }
}

struct Session(Mutex<Document>);

impl Session {
    fn with<T>(
        &self,
        apply: impl FnOnce(&mut Document) -> T,
    ) -> Result<T, ErrorTrace<ActionError>> {
        let mut state = self
            .0
            .lock()
            .map_err(|_| input_error("Cannot read the explorer document"))?;
        Ok(apply(&mut state))
    }
}

pub fn install(ctx: &Ctx) {
    let navigation = ctx.get_cloned::<NavigationConfig>().unwrap_or_default();
    ctx.store(Session(Mutex::new(Document::new(
        language::CASES[0],
        navigation,
    ))));
}

pub(super) fn input_error(message: &'static str) -> ErrorTrace<ActionError> {
    ErrorTrace::new(ActionError::new(ErrorCode::InvalidInput, message))
}

pub(super) const fn origin<const SERVER: bool>() -> Origin {
    if SERVER {
        Origin::Server
    } else {
        Origin::Host
    }
}

pub(super) fn render_context(ctx: &Context, state: &Document) -> Context {
    let snapshot = ctx.inner().fork();
    snapshot.store(state.render_language());
    snapshot.store(ctx.platform());
    if let Some(caps) = ctx.client_caps() {
        snapshot.store(caps.clone());
    }
    Context::for_render_on_platform(snapshot, ctx.surface(), ctx.platform())
}

/// Return true when the render context targets iOS or Android.
pub(super) fn is_mobile_platform(ctx: &Ctx) -> bool {
    matches!(
        ctx.get::<foundation_ui_wire::Platform>()
            .as_deref()
            .copied(),
        Some(foundation_ui_wire::Platform::Ios | foundation_ui_wire::Platform::Android)
    )
}

/// Return true when the action context targets iOS or Android.
pub(super) fn is_mobile_context(ctx: &Context) -> bool {
    matches!(
        ctx.platform(),
        foundation_ui_wire::Platform::Ios | foundation_ui_wire::Platform::Android
    )
}

pub(super) fn uses_mounted_updates<const SERVER: bool>(ctx: &Context) -> bool {
    !SERVER || ctx.surface() == MountSurface::Native
}

/// Refresh the desktop `#component-catalog` shell appearance, language, and optional direction.
pub(super) fn refresh_catalog_shell(
    ctx: &Context,
    document: &Document,
    direction: Option<crate::components::language::LayoutDirection>,
) -> ActionResult {
    let is_desktop = ctx.platform() == foundation_ui_wire::Platform::Desktop;
    if !is_desktop || document.mount.is_none() {
        return Ok(());
    }
    let class = if matches!(document.appearance, Appearance::Inverted) {
        "gallery-shell gallery-opposite"
    } else {
        "gallery-shell"
    };
    let locale = document.locale();
    let shell = match direction {
        Some(dir) => dir.apply(
            foundation_ui_runtime::html! {
                <Stack id="component-catalog" class={class}/>
            },
            locale.tag(),
        ),
        None => foundation_ui_runtime::html! {
            <Stack id="component-catalog" class={class} lang={locale.tag()} dir={locale.direction()}/>
        },
    };
    let render = render_context(ctx, document);
    document
        .mounted_view()?
        .refresh(&render, ctx.receiver(), &shell, &["component-catalog"])
}

pub(super) fn open_view<const SERVER: bool>(
    ctx: &Context,
    render: &Context,
    state: &mut Document,
    view: &Html,
) -> ActionResult {
    if uses_mounted_updates::<SERVER>(ctx) {
        state.mount = full_view_with_mount(render, ctx.receiver(), view, None::<&()>)?;
        Ok(())
    } else {
        full_view(render, ctx.receiver(), view, None::<&()>)?;
        state.mount = None;
        Ok(())
    }
}

#[cfg(not(target_family = "wasm"))]
type WebReplaceChildrenFn = dyn Fn(&Ctx, &str, &Html) -> Result<foundation_ui_wire::OperationT, ErrorTrace<ActionError>>
    + Send
    + Sync;

/// Host callback that builds a web morph operation replacing a named element's children.
#[cfg(not(target_family = "wasm"))]
#[derive(Clone)]
pub struct WebReplaceChildren(pub Arc<WebReplaceChildrenFn>);

/// Install the server session store and identifier source on `ctx`.
#[cfg(not(target_family = "wasm"))]
pub fn install_server(ctx: &Ctx) {
    drop(ctx.get_or_insert(ViewIds::for_origin(Origin::Server)));
    ctx.store(Sessions::new(
        ctx.get_cloned::<sessions::SessionConfig>()
            .unwrap_or_default(),
    ));
}

#[cfg(not(target_family = "wasm"))]
fn server_sessions(ctx: &Context) -> Result<Arc<Sessions>, ErrorTrace<ActionError>> {
    ctx.get::<Sessions>()
        .ok_or_else(|| input_error("The explorer view service is unavailable"))
}

#[cfg(not(target_family = "wasm"))]
fn new_document(
    ctx: &Context,
    case: LanguageCase,
) -> Result<Arc<Session>, ErrorTrace<ActionError>> {
    let navigation = ctx
        .inner()
        .get_cloned::<NavigationConfig>()
        .unwrap_or_default();
    server_sessions(ctx)?.create(ctx.inner(), Document::new(case, navigation))
}

#[cfg(not(target_family = "wasm"))]
pub(super) fn with_new_document<T>(
    ctx: &Context,
    apply: impl FnOnce(&mut Document) -> T,
) -> Result<T, ErrorTrace<ActionError>> {
    new_document(ctx, language::CASES[0])?.with(apply)
}

pub(super) fn with_state<const SERVER: bool, T>(
    ctx: &Context,
    value: &str,
    apply: impl FnOnce(&mut Document, &str) -> T,
) -> Result<T, ErrorTrace<ActionError>> {
    if SERVER {
        #[cfg(not(target_family = "wasm"))]
        {
            let (token, argument) = SessionToken::split(value)?;
            return server_sessions(ctx)?
                .get(ctx.inner(), token)?
                .with(|state| apply(state, argument));
        }
        #[cfg(target_family = "wasm")]
        return Err(input_error("The explorer server is unavailable"));
    }
    ctx.get::<Session>()
        .ok_or_else(|| input_error("The explorer document is unavailable"))?
        .with(|state| apply(state, value))
}

#[cfg(not(target_family = "wasm"))]
struct InitialDocument(Arc<Session>);

#[cfg(not(target_family = "wasm"))]
pub(super) fn initial_view(
    ctx: &Context,
    case: LanguageCase,
    section: Section,
    render: impl FnOnce(&Document) -> Result<Html, ErrorTrace<ActionError>>,
) -> Result<Html, ErrorTrace<ActionError>> {
    let document = new_document(ctx, case)?;
    let view = document.with(|state| {
        state.set_catalog_section(section);
        ctx.inner().store(state.render_language());
        render(state)
    })??;
    if ctx.surface() == MountSurface::Native {
        ctx.inner().store(InitialDocument(document));
    }
    Ok(view)
}

/// Attach the native mount from `ctx` to its initial explorer document.
///
/// # Errors
/// Return an error when no initial explorer document is active on `ctx`.
#[cfg(not(target_family = "wasm"))]
pub fn capture_mount(ctx: &Ctx, mount: MountedView) -> ActionResult {
    let document = ctx
        .remove::<InitialDocument>()
        .ok_or_else(|| input_error("The initial explorer document is unavailable"))?;
    document.0.with(|state| state.mount = Some(mount))
}

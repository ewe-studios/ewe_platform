//! Exercise enabled and locked switches through the explorer's named actions.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "The actions queue their frames immediately"
)]

use std::borrow::Cow;

use crate::{
    components::{language::Label, Button, NavigationTitle, SheetTitle, Switch},
    shared::ui_base::SwitchState,
};
use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{full_view_with_mount, template_types::Html, typed_action_reference, RenderPlatform},
};
use foundation_ui_wire::MountSurface;

use crate::stories::explorer::{
    catalog::Catalog,
    document::{self, input_error, CaseState, Document},
};

const PRODUCT_UPDATES: &str = "product-updates-switch";
const CHANGE_COUNT: &str = "accepted-setting-changes";
const RESET: &str = "reset-settings";

/// A launchable settings case and its initial lock state.
#[derive(Clone, Copy, Debug)]
pub struct SettingCase {
    /// The stable case name used in routes and actions.
    pub name: &'static str,
    locked: Option<bool>,
}

/// All launchable settings story cases.
pub const CASES: &[SettingCase] = &[
    SettingCase {
        name: "product-updates",
        locked: None,
    },
    SettingCase {
        name: "locked-updates-off",
        locked: Some(false),
    },
    SettingCase {
        name: "locked-updates-on",
        locked: Some(true),
    },
];

impl SettingCase {
    pub(super) fn title(self, ctx: &Ctx) -> Cow<'static, str> {
        match self.locked {
            None => foundation_i18n::text!(ctx, "Change product updates"),
            Some(false) => foundation_i18n::text!(ctx, "Product updates locked off"),
            Some(true) => foundation_i18n::text!(ctx, "Product updates locked on"),
        }
    }
}

#[derive(Debug)]
pub(super) struct Settings {
    case: SettingCase,
    product: SwitchState,
    accepted: usize,
}

impl Settings {
    fn new(case: SettingCase) -> Self {
        Self {
            case,
            product: SwitchState {
                checked: case.locked.unwrap_or_default(),
                enabled: case.locked.is_none(),
            },
            accepted: 0,
        }
    }
}

fn switch<const SERVER: bool>(settings: &Settings, ctx: &Ctx) -> Html {
    let name = foundation_i18n::text!(ctx, "Product updates");
    let action = if SERVER {
        typed_action_reference::<ServerChange, String>()
    } else {
        typed_action_reference::<LocalChange, String>()
    };
    let control = Switch::new(PRODUCT_UPDATES, name, action);
    let control = if SERVER {
        control.with_action_state()
    } else {
        control
    };
    control.render(settings.product)
}

fn count(settings: &Settings, ctx: &Ctx) -> Html {
    let message =
        foundation_i18n::text!(ctx, "Accepted changes: {count}", count = settings.accepted);
    foundation_ui_runtime::html! { <Text id={CHANGE_COUNT}>{message}</Text> }
}

fn screen<const SERVER: bool>(state: &Document, settings: &Settings, render: &Context) -> Html {
    let ctx = render.inner();
    let shell = if render.surface() == MountSurface::Native {
        "explorer-shell"
    } else {
        ""
    };
    let title = settings.case.title(ctx);
    let product = switch::<SERVER>(settings, ctx);
    let label = (render.surface() == MountSurface::Web).then(|| {
        let name = foundation_i18n::text!(ctx, "Product updates");
        Label::new("product-updates-label", name).render()
    });
    let locked = settings.case.locked.is_none().then(|| {
        let label = foundation_i18n::text!(ctx, "Locked preference");
        let text = (render.surface() == MountSurface::Web)
            .then(|| Label::new("locked-preference-label", label.clone()).render());
        let control =
            Switch::new("locked-preference", label, "host:product_updates").render(SwitchState {
                checked: true,
                enabled: false,
            });
        foundation_ui_runtime::html! { <Stack axis="horizontal" align="center" spacing="10">{text}{control}</Stack> }
    });
    let navigation_title = NavigationTitle::new(
        "settings-navigation",
        foundation_i18n::text!(ctx, "Settings"),
    )
    .with_utility_classes("explorer-case-heading")
    .render();
    let show_catalog = Button::new(
        "show-catalog",
        foundation_i18n::text!(ctx, "Back to stories"),
        typed_action_reference::<Catalog<SERVER>, String>(),
    )
    .with_utility_classes("explorer-detail-back")
    .with_value(state.action_value(""))
    .render(true);
    let sheet_title = SheetTitle::new("settings-heading", title)
        .with_utility_classes("explorer-detail-title")
        .render();
    let reset = Button::new(
        RESET,
        foundation_i18n::text!(ctx, "Reset example"),
        typed_action_reference::<Reset<SERVER>, String>(),
    )
    .with_utility_classes("explorer-detail-action")
    .with_value(state.action_value(settings.case.name))
    .render(true);
    foundation_ui_runtime::html! {
        <Stack id="settings-case" class={shell} lang={state.locale().tag()} dir={state.locale().direction()}>
            {navigation_title}
            {crate::stories::explorer::catalog::live::story_control(state, settings.case.name)}
            <Scroll class="explorer-results">
                <Stack class="explorer-detail" align="start">
                    {show_catalog}
                    {sheet_title}
                    <Stack class="explorer-detail-sample explorer-case-fields" align="start">
                        <Stack axis="horizontal" align="center" spacing="10">{label}{product}</Stack>
                        {locked}
                        {count(settings, ctx)}
                        {reset}
                    </Stack>
                </Stack>
            </Scroll>
        </Stack>
    }
}

fn settings(state: &Document) -> Result<&Settings, ErrorTrace<ActionError>> {
    let CaseState::Settings(settings) = &state.case else {
        return Err(inactive());
    };
    Ok(settings)
}

fn settings_mut(state: &mut Document) -> Result<&mut Settings, ErrorTrace<ActionError>> {
    let CaseState::Settings(settings) = &mut state.case else {
        return Err(inactive());
    };
    Ok(settings)
}

pub(super) fn open<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
    case: SettingCase,
) -> ActionResult {
    let guard = state.enter_route(document::NavRoute::Story(document::StoryRoute::Settings(
        case.name,
    )));
    let previous = std::mem::replace(&mut state.case, CaseState::Settings(Settings::new(case)));
    let render = document::render_context(ctx, state);
    let current = match settings(state) {
        Ok(current) => current,
        Err(error) => {
            state.case = previous;
            state.rollback_route(guard);
            return Err(error);
        }
    };
    let view = screen::<SERVER>(state, current, &render);
    let document = SERVER.then(|| state.action_value(case.name));
    match full_view_with_mount(&render, ctx.receiver(), &view, document.as_ref()) {
        Ok(mount) => {
            state.mount = mount;
            Ok(())
        }
        Err(error) => {
            state.case = previous;
            state.rollback_route(guard);
            Err(error)
        }
    }
}

/// Open a settings case from the existing explorer catalog.
#[derive(Debug)]
pub(super) struct Open<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "open_settings")]
impl<const SERVER: bool> RenderPlatform for Open<SERVER> {
    fn origin() -> Option<Origin> {
        Some(document::origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        #[cfg(not(target_family = "wasm"))]
        if SERVER && event.event_name.is_empty() && event.input_value.is_empty() {
            return document::with_new_document(ctx, |state| open::<SERVER>(ctx, state, CASES[0]))?;
        }
        document::with_state::<SERVER, _>(ctx, &event.input_value, |state, argument| {
            let case = if event.event_name.is_empty() && argument.is_empty() {
                CASES[0]
            } else {
                CASES
                    .iter()
                    .copied()
                    .find(|case| case.name == argument)
                    .ok_or_else(|| input_error("Choose a registered settings case"))?
            };
            if !event.event_name.is_empty() && (!SERVER || ctx.surface() == MountSurface::Native) {
                state.check_event(case.name, &event)?;
            }
            open::<SERVER>(ctx, state, case)
        })?
    }
}

fn update<const SERVER: bool>(ctx: &Context, state: &Document) -> ActionResult {
    let render = document::render_context(ctx, state);
    let settings = settings(state)?;
    let markup = foundation_ui_runtime::html! { <Stack>{switch::<SERVER>(settings, render.inner())}{count(settings, render.inner())}</Stack> };
    state.mounted_view()?.refresh(
        &render,
        ctx.receiver(),
        &markup,
        &[PRODUCT_UPDATES, CHANGE_COUNT],
    )
}

fn inactive() -> ErrorTrace<ActionError> {
    input_error("Open a settings case before changing the preference")
}

fn change<const SERVER: bool, T>(
    ctx: &Context,
    event: &Interaction<T>,
    document: &str,
) -> ActionResult {
    let requested = event
        .input_value
        .parse::<bool>()
        .ok()
        .filter(|_| event.event_name == "change")
        .ok_or_else(|| input_error("Product updates requires a Boolean change"))?;
    document::with_state::<SERVER, _>(ctx, document, |state, case| {
        state.check_event(PRODUCT_UPDATES, event)?;
        let settings = settings_mut(state)?;
        if SERVER && settings.case.name != case {
            return Err(input_error("The settings case has changed"));
        }
        if settings.product.request(requested) {
            settings.accepted = settings.accepted.saturating_add(1);
        }
        update::<SERVER>(ctx, state)
    })?
}

struct LocalChange;

#[foundation_ui_runtime::view_defaults(name = "product_updates")]
impl RenderPlatform for LocalChange {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        change::<false, _>(ctx, &event, "")
    }
}

struct ServerChange;

impl RenderPlatform for ServerChange {
    type State = String;
    type Input = String;
    const NAME: &'static str = "product_updates";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        change::<true, _>(ctx, &event, &event.state)
    }
}

struct Reset<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "reset_settings")]
impl<const SERVER: bool> RenderPlatform for Reset<SERVER> {
    fn origin() -> Option<Origin> {
        Some(document::origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        document::with_state::<SERVER, _>(ctx, &event.input_value, |state, case| {
            state.check_event(RESET, &event)?;
            let settings = settings_mut(state)?;
            if settings.case.name != case {
                return Err(input_error("The settings case has changed"));
            }
            *settings = Settings::new(settings.case);
            update::<SERVER>(ctx, state)
        })?
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    actions.register(Open::<SERVER>)?;
    actions.register(Reset::<SERVER>)?;
    if SERVER {
        actions.register(ServerChange)
    } else {
        actions.register(LocalChange)
    }
}

/// Render the initial server frame for a settings case.
///
/// # Errors
/// Return an error when the server document cannot be created or rendered.
#[cfg(not(target_family = "wasm"))]
pub fn initial_frame(ctx: &Context, case: SettingCase) -> ActionResult {
    document::with_new_document(ctx, |state| open::<true>(ctx, state, case))?
}

pub(super) fn preview(case: SettingCase, ctx: &Ctx, surface: MountSurface) -> Html {
    let row = foundation_i18n::text!(ctx, "Update notifications");
    let toggle =
        Switch::new(format!("story-switch-{}", case.name), row.clone(), "").render(SwitchState {
            checked: case.locked.unwrap_or_default(),
            enabled: false,
        });
    let row =
        (surface == MountSurface::Web).then(|| foundation_ui_runtime::html! { <Text>{row}</Text> });
    let state = match case.locked {
        Some(true) => foundation_i18n::text!(ctx, "On · Managed by your organization"),
        Some(false) => foundation_i18n::text!(ctx, "Off · Managed by your organization"),
        None => foundation_i18n::text!(ctx, "Off · Change this setting"),
    };
    foundation_ui_runtime::html! {
        <Stack align="start" spacing="6">
            <Stack axis="horizontal" align="center" spacing="8">{row}{toggle}</Stack>
            <Text class="explorer-story-preview-hint">{state}</Text>
        </Stack>
    }
}

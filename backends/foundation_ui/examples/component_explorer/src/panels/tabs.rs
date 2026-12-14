//! Change the selected item with the public Tab component.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui::components::Tab;
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{
        template_types::{Html, Part},
        typed_action_reference, RenderPlatform,
    },
};

use super::Site;

use crate::document::{input_error, with_state};

const OVERVIEW: &str = "tabs-overview";
const DETAILS: &str = "tabs-details";
const SELECTED: &str = "tabs-selected";
const COUNT: &str = "tabs-selection-count";

#[derive(Debug)]
pub(super) struct State {
    selected: &'static str,
    selections: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            selected: "overview",
            selections: 0,
        }
    }
}

pub(super) fn title(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Tabs")
}

fn tab<const SERVER: bool>(
    id: &'static str,
    label: Cow<'static, str>,
    key: &'static str,
    selected: bool,
) -> Html {
    let action = if SERVER {
        typed_action_reference::<ServerSelect, String>()
    } else {
        typed_action_reference::<LocalSelect, String>()
    };
    let mut tab = Tab::new(id, label, action).render(key, selected);
    if SERVER {
        tab.parts.push(Part::state_marker(0));
    }
    tab
}

pub(super) fn render<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let overview_label = foundation_i18n::text!(ctx, "Overview");
    let details_label = foundation_i18n::text!(ctx, "Details");
    let overview = tab::<SERVER>(
        OVERVIEW,
        overview_label,
        "overview",
        state.selected == "overview",
    );
    let details = tab::<SERVER>(
        DETAILS,
        details_label,
        "details",
        state.selected == "details",
    );
    let selected = match state.selected {
        "overview" => foundation_i18n::text!(ctx, "Overview is selected"),
        _ => foundation_i18n::text!(ctx, "Details is selected"),
    };
    let count = foundation_i18n::text!(ctx, "Tab changes: {count}", count = state.selections);
    foundation_ui_runtime::html! {
        <Stack id="tabs-sample" align="start" spacing="12">
            <Stack axis="horizontal" align="center" spacing="10">{overview}{details}</Stack>
            <Text id={SELECTED}>{selected}</Text>
            <Text id={COUNT}>{count}</Text>
        </Stack>
    }
}

fn select<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Tabs")?;
        let selected = match event.input_value.as_str() {
            "overview" if site.owns(document, OVERVIEW, event) => "overview",
            "details" if site.owns(document, DETAILS, event) => "details",
            _ => return Err(input_error("Select a mounted tab")),
        };
        let state = &mut document.panel_state.tabs;
        if state.selected != selected {
            state.selected = selected;
            state.selections = state.selections.saturating_add(1);
        }
        site.refresh::<SERVER>(ctx, document, "Tabs", &[OVERVIEW, DETAILS, SELECTED, COUNT])
    })?
}

struct LocalSelect;
struct ServerSelect;

#[foundation_ui_runtime::view_defaults(name = "select_explorer_tab")]
impl RenderPlatform for LocalSelect {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        select::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerSelect {
    type State = String;
    type Input = String;
    const NAME: &'static str = "select_explorer_tab";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        select::<true, _>(ctx, &event.state, &event)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerSelect)
    } else {
        actions.register(LocalSelect)
    }
}

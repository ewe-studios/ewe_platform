//! Change the selected item with the public Tab component.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui::components::{
    navigation::{NavigationTab, Tabs},
    Button, Tab,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use super::Site;

use crate::document::{input_error, with_state};

const OVERVIEW: &str = "tabs-overview";
const DETAILS: &str = "tabs-details";
const SELECTED: &str = "tabs-selected";
const COUNT: &str = "tabs-selection-count";
const MORE: &str = "tabs-more";
const RESET: &str = "tabs-reset";

#[derive(Debug)]
pub(super) struct State {
    selected: &'static str,
    selections: usize,
    more: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            selected: "overview",
            selections: 0,
            more: false,
        }
    }
}

pub(super) fn title(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Tabs")
}

fn tab<const SERVER: bool>(id: &'static str, label: Cow<'static, str>) -> Tab {
    let action = if SERVER {
        typed_action_reference::<ServerSelect, String>()
    } else {
        typed_action_reference::<LocalSelect, String>()
    };
    let tab = Tab::new(id, label, action);
    if SERVER {
        tab.with_action_state()
    } else {
        tab
    }
}

fn selection_text(state: &State, ctx: &Ctx) -> Cow<'static, str> {
    match state.selected {
        "overview" => foundation_i18n::text!(ctx, "Overview is selected"),
        _ => foundation_i18n::text!(ctx, "Details is selected"),
    }
}

pub(super) fn preview<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let overview = tab::<SERVER>(OVERVIEW, foundation_i18n::text!(ctx, "Overview"))
        .render("overview", state.selected == "overview");
    let details = tab::<SERVER>(DETAILS, foundation_i18n::text!(ctx, "Details"))
        .render("details", state.selected == "details");
    let selected = selection_text(state, ctx);
    foundation_ui_runtime::html! {
        <Stack id="tabs-sample" align="start" spacing="8">
            <SegmentedControl id="tabs-strip-sample" class="tabs-strip explorer-preview-tab-row" axis="horizontal" spacing="12">
                {overview}{details}
            </SegmentedControl>
            <Text id={SELECTED}>{selected}</Text>
        </Stack>
    }
}

pub(super) fn render<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let overview_label = foundation_i18n::text!(ctx, "Overview");
    let details_label = foundation_i18n::text!(ctx, "Details");
    let choices = [
        NavigationTab::new("overview", tab::<SERVER>(OVERVIEW, overview_label)),
        NavigationTab::new("details", tab::<SERVER>(DETAILS, details_label)),
        NavigationTab::new(
            "profile",
            tab::<SERVER>("tabs-profile", foundation_i18n::text!(ctx, "Profile")),
        )
        .with_enabled(false),
    ];
    let action = if SERVER {
        typed_action_reference::<ServerSelect, String>()
    } else {
        typed_action_reference::<LocalSelect, String>()
    };
    let more =
        Button::new(MORE, foundation_i18n::text!(ctx, "More"), action.clone()).with_value("more");
    let reset =
        Button::new(RESET, foundation_i18n::text!(ctx, "Reset"), action).with_value("reset");
    let more = if SERVER {
        more.with_action_state()
    } else {
        more
    };
    let reset = if SERVER {
        reset.with_action_state()
    } else {
        reset
    }
    .render(true);
    let sample = Tabs::new("tabs-strip-sample", state.selected).render_responsive(
        &choices,
        1,
        (&more, state.more),
    );
    let selected = selection_text(state, ctx);
    let count = foundation_i18n::text!(ctx, "Tab changes: {count}", count = state.selections);
    foundation_ui_runtime::html! {
        <Stack id="tabs-sample" align="start" spacing="12">
            {sample}
            <Text id={SELECTED}>{selected}</Text>
            <Text id={COUNT}>{count}</Text>
            {reset}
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
            "more" if site.owns(document, MORE, event) => {
                document.panel_state.tabs.more = !document.panel_state.tabs.more;
                return site.replace::<SERVER>(ctx, document, "Tabs");
            }
            "reset" if site.owns(document, RESET, event) => {
                document.panel_state.tabs = State::default();
                return site.replace::<SERVER>(ctx, document, "Tabs");
            }
            _ => return Err(input_error("Select a mounted tab")),
        };
        let state = &mut document.panel_state.tabs;
        if state.selected != selected {
            state.selected = selected;
            state.selections = state.selections.saturating_add(1);
        }
        if state.more {
            state.more = false;
            return site.replace::<SERVER>(ctx, document, "Tabs");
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

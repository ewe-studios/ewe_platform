//! Demonstrate language, focus, announcements and palette state.

mod label_gallery;
mod layout_direction_gallery;
mod live_region_gallery;
mod theme_colors_gallery;

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use crate::components::{
    language::{
        AnnouncementPriority, Label, LayoutDirection, LiveRegion, ThemeColors, ThemePalette,
    },
    navigation::{NavigationTab, Tabs},
    Tab, TextInput,
};
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};
use foundation_ui_wire::MountSurface;

use crate::stories::explorer::document::{input_error, with_state, Document};

use super::{
    sample_actions::{self, Family, Update},
    Category, Panel, Site,
};

const PRIVATE_SAMPLE: &str = "AAA中文BB";

#[derive(Debug)]
pub(super) struct State {
    query: String,
    mask: bool,
    rtl: bool,
    tab: &'static str,
    direction_result: &'static str,
    polite: LiveRegion,
    urgent: LiveRegion,
    colors: ThemeColors,
    preview_ink: bool,
    label_gallery: label_gallery::Gallery,
    live_region_gallery: live_region_gallery::Gallery,
    layout_direction_gallery: layout_direction_gallery::Gallery,
    theme_colors_gallery: theme_colors_gallery::Gallery,
}

impl Default for State {
    fn default() -> Self {
        Self {
            query: String::new(),
            mask: false,
            rtl: false,
            tab: "overview",
            direction_result: "",
            polite: LiveRegion::new("live-region-save-status", AnnouncementPriority::Polite),
            urgent: LiveRegion::new("live-region-error-status", AnnouncementPriority::Assertive),
            colors: ThemeColors::new(palette(false)),
            preview_ink: false,
            label_gallery: label_gallery::Gallery::default(),
            live_region_gallery: live_region_gallery::Gallery::default(),
            layout_direction_gallery: layout_direction_gallery::Gallery::default(),
            theme_colors_gallery: theme_colors_gallery::Gallery::default(),
        }
    }
}

struct Language;

impl Family for Language {
    const ACTION: &'static str = "change_explorer_language_sample";

    fn change(
        doc: &mut Document,
        key: &str,
        command: &str,
    ) -> Result<Update, ErrorTrace<ActionError>> {
        let state = &mut doc.panel_state.language;
        match (key, command) {
            ("Label", "highlight") => state.query = "中文".into(),
            ("Label", "mask") => state.mask = !state.mask,
            ("Label", "reset") => {
                state.mask = false;
                state.query.clear();
            }
            ("LayoutDirection", "flip") => state.rtl = !state.rtl,
            ("LayoutDirection", "overview") => state.tab = "overview",
            ("LayoutDirection", "details") => state.tab = "details",
            ("LayoutDirection", "save") => state.direction_result = "Saved",
            ("LayoutDirection", "cancel") => state.direction_result = "Cancelled",
            ("LayoutDirection", "reset") => {
                state.rtl = false;
                state.tab = "overview";
                state.direction_result = "";
            }
            ("LiveRegion", "save") => {
                if !state.polite.update("Saved") {
                    return Ok(Update::None);
                }
                return Ok(Update::Refresh(&["live-region-save-status"]));
            }
            ("LiveRegion", "fail") => {
                if !state.urgent.update("Save failed") {
                    return Ok(Update::None);
                }
                return Ok(Update::Refresh(&["live-region-error-status"]));
            }
            ("LiveRegion", "reset") => {
                state.polite.update("");
                state.urgent.update("");
                return Ok(Update::Refresh(&[
                    "live-region-save-status",
                    "live-region-error-status",
                ]));
            }
            ("ThemeColors", "preview") => {
                state.preview_ink = !state.preview_ink;
                state.colors.preview(palette(state.preview_ink));
            }
            ("ThemeColors", "apply") => {
                state.colors.apply();
            }
            ("ThemeColors", "reset") => {
                state.colors = ThemeColors::new(palette(false));
                state.preview_ink = false;
            }
            _ => return Err(input_error("Choose a language sample command")),
        }
        Ok(Update::Replace)
    }
}

fn palette(ink: bool) -> ThemePalette {
    if ink {
        ThemePalette::new("ink", "Ink", "explorer-palette-ink")
    } else {
        ThemePalette::new("paper", "Paper", "explorer-palette-paper")
    }
}

fn b<const SERVER: bool>(
    key: &str,
    command: &str,
    label: impl Into<foundation_ui_runtime::view::template_types::HtmlText>,
) -> Html {
    sample_actions::button::<SERVER, Language>(key, command, label).render(true)
}

fn render<const SERVER: bool>(
    doc: &Document,
    ctx: &Ctx,
    _: MountSurface,
    site: Site,
    key: &'static str,
) -> Html {
    let state = &doc.panel_state.language;
    let detail = matches!(site, Site::Detail);
    let demo = match key {
        "Label" if detail => return state.label_gallery.render::<SERVER>(),
        "Label" => label::<SERVER>(state, ctx, detail),
        "LayoutDirection" if detail => return state.layout_direction_gallery.render::<SERVER>(),
        "LayoutDirection" => direction::<SERVER>(state, ctx),
        "LiveRegion" if detail => return state.live_region_gallery.render::<SERVER>(),
        "LiveRegion" => live::<SERVER>(state, ctx),
        "ThemeColors" if detail => return state.theme_colors_gallery.render::<SERVER>(),
        "ThemeColors" => theme::<SERVER>(state, ctx),
        _ => unreachable!("An active language panel has a registered renderer"),
    };
    let reset = detail.then(|| b::<SERVER>(key, "reset", foundation_i18n::text!(ctx, "Reset")));
    let id = sample_actions::name(key, "demo");
    foundation_ui_runtime::html! { <Stack id={id} spacing="8">{demo}{reset}</Stack> }
}

fn label<const SERVER: bool>(state: &State, ctx: &Ctx, detail: bool) -> Html {
    let original = Label::new("label-value", PRIVATE_SAMPLE);
    let text = if state.mask {
        original.render_masked()
    } else {
        original.render_highlighted(PRIVATE_SAMPLE, &state.query)
    };
    let highlight = b::<SERVER>(
        "Label",
        "highlight",
        foundation_i18n::text!(ctx, "Find 中文"),
    );
    let mask = b::<SERVER>(
        "Label",
        "mask",
        foundation_i18n::text!(ctx, "Toggle masking"),
    );
    let input = detail.then(|| {
        let action = if SERVER {
            typed_action_reference::<ServerQuery, String>()
        } else {
            typed_action_reference::<LocalQuery, String>()
        };
        let input = TextInput::new("label-query", foundation_i18n::text!(ctx, "Find in label"))
            .with_submit(action);
        if SERVER {
            input.with_action_state().render(state.query.clone())
        } else {
            input.render(state.query.clone())
        }
    });
    foundation_ui_runtime::html! { <Stack spacing="8">{text}{input}<Stack axis="horizontal" spacing="8">{highlight}{mask}</Stack></Stack> }
}

fn direction<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let save = b::<SERVER>(
        "LayoutDirection",
        "save",
        foundation_i18n::text!(ctx, "Save"),
    );
    let cancel = b::<SERVER>(
        "LayoutDirection",
        "cancel",
        foundation_i18n::text!(ctx, "Cancel"),
    );
    let flip = b::<SERVER>(
        "LayoutDirection",
        "flip",
        foundation_i18n::text!(ctx, "Change direction"),
    );
    let choices = [
        ("overview", foundation_i18n::text!(ctx, "Overview")),
        ("details", foundation_i18n::text!(ctx, "Details")),
    ]
    .map(|(key, label)| {
        let mut tab = Tab::new(
            sample_actions::name("LayoutDirection", key),
            label,
            sample_actions::action::<SERVER, Language>(),
        );
        if SERVER {
            tab = tab.with_action_state();
        }
        NavigationTab::new(sample_actions::value("LayoutDirection", key), tab)
    });
    let selected = sample_actions::value("LayoutDirection", state.tab);
    let tabs = Tabs::new("layout-direction-tabs", selected).render(&choices, 2, None);
    let message = state.direction_result;
    let row = foundation_ui_runtime::html! {
        <Stack id="layout-direction-controls" spacing="8">
            <Stack id="layout-direction-row" axis="horizontal" spacing="8">{save}{cancel}</Stack>
            {tabs}
            <Text id="layout-direction-result">{message}</Text>
        </Stack>
    };
    let row = if state.rtl {
        LayoutDirection::RightToLeft.apply(row, "ar")
    } else {
        LayoutDirection::LeftToRight.apply(row, "en")
    };
    foundation_ui_runtime::html! { <Stack spacing="8">{row}{flip}</Stack> }
}

fn live<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let save = b::<SERVER>("LiveRegion", "save", foundation_i18n::text!(ctx, "Save"));
    let fail = b::<SERVER>(
        "LiveRegion",
        "fail",
        foundation_i18n::text!(ctx, "Fail Save"),
    );
    let polite = state.polite.render();
    let urgent = state.urgent.render();
    foundation_ui_runtime::html! {
        <Stack spacing="8"><Stack axis="horizontal" spacing="8">{save}{fail}</Stack>{polite}{urgent}</Stack>
    }
}

fn theme<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let preview = b::<SERVER>(
        "ThemeColors",
        "preview",
        foundation_i18n::text!(ctx, "Preview palette"),
    );
    let apply = sample_actions::button::<SERVER, Language>(
        "ThemeColors",
        "apply",
        foundation_i18n::text!(ctx, "Apply"),
    );
    let shell = state.colors.render_current(foundation_ui_runtime::html! { <Stack id="theme-colors-shell"><Text>Current workspace</Text></Stack> });
    let sample = state.colors.render(
        "theme-colors-current", "theme-colors-candidate",
        foundation_ui_runtime::html! { <Stack id="theme-colors-sample"><Text>Preview workspace</Text></Stack> },
        &apply,
    );
    foundation_ui_runtime::html! { <Stack spacing="8">{shell}{sample}{preview}</Stack> }
}

fn query<const SERVER: bool, S>(
    ctx: &Context,
    token: &str,
    event: &Interaction<S>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Label")?;
        if event.event_name != "submit" || !site.owns(document, "label-query", event) {
            return Err(input_error("Submit the visible label query"));
        }
        document
            .panel_state
            .language
            .query
            .clone_from(&event.input_value);
        site.replace::<SERVER>(ctx, document, "Label")
    })?
}

struct LocalQuery;
struct ServerQuery;

#[foundation_ui_runtime::view_defaults(name = "search_explorer_label")]
impl RenderPlatform for LocalQuery {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        query::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerQuery {
    type State = String;
    type Input = String;
    const NAME: &'static str = "search_explorer_label";
    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        query::<true, _>(ctx, &event.state, &event)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    sample_actions::register::<SERVER, Language>(actions)?;
    label_gallery::register::<SERVER>(actions)?;
    live_region_gallery::register::<SERVER>(actions)?;
    layout_direction_gallery::register::<SERVER>(actions)?;
    theme_colors_gallery::register::<SERVER>(actions)?;
    if SERVER {
        actions.register(ServerQuery)
    } else {
        actions.register(LocalQuery)
    }
}

pub(super) const PANELS: &[Panel] = &[
    Panel::new(
        "Label",
        |ctx| foundation_i18n::text!(ctx, "Label"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Display concise text with hierarchy, highlighting, and masking."
            )
        },
        "private-name",
        Category::Language,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "LayoutDirection",
        |ctx| foundation_i18n::text!(ctx, "Layout Direction"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Right-to-left layout follows one global direction for the whole app."
            )
        },
        "focused-command",
        Category::Language,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "LiveRegion",
        |ctx| foundation_i18n::text!(ctx, "LiveRegion"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Announce status changes to screen readers without moving focus."
            )
        },
        "concurrent-list",
        Category::Language,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "ThemeColors",
        |ctx| foundation_i18n::text!(ctx, "Theme Colors"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "A color theme viewer to explore colors organized by categories."
            )
        },
        "updated-list",
        Category::Language,
        [render::<false>, render::<true>],
    ),
];

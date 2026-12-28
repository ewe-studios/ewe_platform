//! Render the Kit `LiveRegion` gallery with Polite and Assertive sections.

use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::{
    components::{
        language::{AnnouncementPriority, LiveRegion},
        Button,
    },
    stories::explorer::{
        document::{input_error, with_state},
        panels::Site,
    },
};

#[derive(Debug)]
pub(in super::super) struct Gallery {
    save_count: usize,
    polite: LiveRegion,
    urgent: LiveRegion,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            save_count: 0,
            polite: LiveRegion::new("live-region-save-status", AnnouncementPriority::Polite)
                .with_initial_message("Not saved")
                .with_utility_classes("kit-live-status kit-live-status-gap"),
            urgent: LiveRegion::new("live-region-error-status", AnnouncementPriority::Assertive)
                .with_utility_classes("kit-live-status kit-live-error kit-live-status-empty"),
        }
    }
}

struct LocalLiveRegion;
struct ServerLiveRegion;

#[foundation_ui_runtime::view_defaults(name = "explorer_live_region_gallery")]
impl RenderPlatform for LocalLiveRegion {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The live region action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerLiveRegion {
    type State = String;
    type Input = String;
    const NAME: &'static str = "explorer_live_region_gallery";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The live region action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerLiveRegion)
    } else {
        actions.register(LocalLiveRegion)
    }
}

fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerLiveRegion, String>()
    } else {
        typed_action_reference::<LocalLiveRegion, String>()
    }
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "LiveRegion")?;
        if !matches!(event.event_name.as_str(), "tap" | "click") {
            return Err(input_error("Activate Save or Fail Save"));
        }
        let owns_save = site.owns(document, "live-region-save", event);
        let owns_fail = site.owns(document, "live-region-fail", event);
        let gallery = &mut document.panel_state.language.live_region_gallery;
        match event.input_value.as_str() {
            "save" if owns_save => {
                gallery.save_count += 1;
                let message = if gallery.save_count == 1 {
                    "Saved 1 time".to_owned()
                } else {
                    format!("Saved {} times", gallery.save_count)
                };
                gallery.polite.update(message);
                gallery
                    .polite
                    .set_utility_classes("kit-live-status kit-live-status-gap");
                gallery.urgent.clear_silently();
                gallery
                    .urgent
                    .set_utility_classes("kit-live-status kit-live-error kit-live-status-empty");
                site.refresh::<SERVER>(
                    ctx,
                    document,
                    "LiveRegion",
                    &["live-region-save-status", "live-region-error-status"],
                )
            }
            "fail" if owns_fail => {
                if !gallery.urgent.update("Could not save: disk full") {
                    return Ok(());
                }
                gallery
                    .urgent
                    .set_utility_classes("kit-live-status kit-live-error kit-live-status-gap");
                site.refresh::<SERVER>(ctx, document, "LiveRegion", &["live-region-error-status"])
            }
            _ => Err(input_error("Choose a LiveRegion command")),
        }
    })?
}

impl Gallery {
    pub(in super::super) fn render<const SERVER: bool>(&self) -> Html {
        let act = action::<SERVER>();
        let mut save = Button::new("live-region-save", "Save", act.clone())
            .with_value("save")
            .with_utility_classes("kit-live-btn");
        let mut fail = Button::new("live-region-fail", "Fail Save", act)
            .with_value("fail")
            .with_utility_classes("kit-live-btn");
        if SERVER {
            save = save.with_action_state();
            fail = fail.with_action_state();
        }
        let polite_row = foundation_ui_runtime::html! {
            <Stack id="live-region-polite-row" axis="horizontal" align="center" spacing="0" class="kit-live-row">
                {save.render(true)}
                {self.polite.render()}
            </Stack>
        };
        let assertive_row = foundation_ui_runtime::html! {
            <Stack id="live-region-assertive-row" axis="horizontal" align="center" spacing="0" class="kit-live-row">
                {fail.render(true)}
                {self.urgent.render()}
            </Stack>
        };

        let polite_section = section(
            "live-region-polite",
            "Polite",
            "Focus stays on the button; the status is announced after current speech.",
            polite_row,
        );
        let assertive_section = section(
            "live-region-assertive",
            "Assertive",
            "Interrupts current speech. Reserve for errors that block the task.",
            assertive_row,
        );

        foundation_ui_runtime::html! {
            <Stack id="live-region-gallery" class="kit-live-page" spacing="48">
                {polite_section}
                {assertive_section}
            </Stack>
        }
    }
}

fn section(id: &str, title: &str, description: &str, body: Html) -> Html {
    let heading = format!("{id}-heading");
    let caption = format!("{id}-description");
    let frame = format!("{id}-frame");
    let title = title.to_owned();
    let description = description.to_owned();
    foundation_ui_runtime::html! {
        <Stack id={id.to_owned()} class="kit-live-section" spacing="0">
            <Text id={heading} class="kit-live-heading">{title}</Text>
            <Text id={caption} class="kit-live-caption">{description}</Text>
            <Stack id={frame} class="kit-live-frame" align="center">
                {body}
            </Stack>
        </Stack>
    }
}

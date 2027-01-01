//! Render the Kit `Label` gallery with Default, Highlighting, Layout, and Masked sections.

use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::{
    components::{
        language::{Label, LabelAlignment},
        menus::{Menu, MenuCommand, MenuEntry},
        visuals::Icon,
        Button, TextInput, Toggle, ToggleVariant,
    },
    stories::explorer::{
        catalog::replace_sample_target,
        document::{input_error, with_state},
        panels::Site,
    },
};

const LATIN_SAMPLE: &str = "Design system documentation";
const CJK_SAMPLE: &str = "AAA中文BB";
const BALANCE_SAMPLE: &str = "$9,182.10";

#[derive(Debug, Default)]
pub(in super::super) struct Gallery {
    query: String,
    mask: bool,
    prefix_match: bool,
    options_open: bool,
}

struct LocalLabel;
struct ServerLabel;

#[foundation_ui_runtime::view_defaults(name = "explorer_label_gallery")]
impl RenderPlatform for LocalLabel {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The label gallery action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerLabel {
    type State = String;
    type Input = String;
    const NAME: &'static str = "explorer_label_gallery";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The label gallery action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerLabel)
    } else {
        actions.register(LocalLabel)
    }
}

fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerLabel, String>()
    } else {
        typed_action_reference::<LocalLabel, String>()
    }
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Label")?;
        if matches!(event.event_name.as_str(), "input" | "change" | "submit")
            && site.owns(document, "label-query", event)
        {
            document
                .panel_state
                .language
                .label_gallery
                .query
                .clone_from(&event.input_value);
            return replace_sample_target::<SERVER>(
                ctx,
                document,
                "Label",
                site,
                "label-highlighting-box",
            );
        }
        if event.event_name == "change" && site.owns(document, "label-mask", event) {
            let gallery = &mut document.panel_state.language.label_gallery;
            gallery.mask = event.input_value == "true";
            gallery.options_open = false;
            replace_sample_target::<SERVER>(ctx, document, "Label", site, "label-highlighting-box")?;
            replace_sample_target::<SERVER>(ctx, document, "Label", site, "label-masked-box")?;
            return site.refresh::<SERVER>(ctx, document, "Label", &["label-mask"]);
        }
        if !matches!(event.event_name.as_str(), "tap" | "click") {
            return Err(input_error("Activate a Label gallery control"));
        }
        let owns_options = site.owns(document, "label-options", event);
        let owns_prefix = site.owns(document, "label-option-prefix", event);
        let owns_toggle = site.owns(document, "label-masked-toggle", event);
        let gallery = &mut document.panel_state.language.label_gallery;
        match event.input_value.as_str() {
            "options" if owns_options => {
                gallery.options_open = !gallery.options_open;
                replace_sample_target::<SERVER>(ctx, document, "Label", site, "label-options-row")
            }
            "prefix-match" if owns_prefix => {
                gallery.prefix_match = !gallery.prefix_match;
                gallery.options_open = false;
                replace_sample_target::<SERVER>(ctx, document, "Label", site, "label-options-row")?;
                replace_sample_target::<SERVER>(
                    ctx,
                    document,
                    "Label",
                    site,
                    "label-highlighting-box",
                )
            }
            "toggle-mask" if owns_toggle => {
                gallery.mask = !gallery.mask;
                gallery.options_open = false;
                replace_sample_target::<SERVER>(
                    ctx,
                    document,
                    "Label",
                    site,
                    "label-highlighting-box",
                )?;
                replace_sample_target::<SERVER>(ctx, document, "Label", site, "label-masked-box")?;
                site.refresh::<SERVER>(ctx, document, "Label", &["label-mask"])
            }
            _ => Err(input_error("Choose a Label gallery command")),
        }
    })?
}

impl Gallery {
    pub(in super::super) fn render<const SERVER: bool>(&self) -> Html {
        let act = action::<SERVER>();
        let options_row = self.render_options::<SERVER>(&act);
        let default_section = render_default_section();
        let highlighting_section = self.render_highlighting_section::<SERVER>(&act);
        let layout_section = render_layout_section();
        let masked_section = self.render_masked_section::<SERVER>(&act);

        foundation_ui_runtime::html! {
            <Stack id="label-gallery" class="kit-label-page" spacing="24">
                {options_row}
                <Stack class="kit-label-page" spacing="48">
                    {default_section}
                    {highlighting_section}
                    {layout_section}
                    {masked_section}
                </Stack>
            </Stack>
        }
    }

    fn render_options<const SERVER: bool>(&self, act: &str) -> Html {
        let trigger = Button::new("label-options", "Options", act.to_owned())
            .with_value("options")
            .with_utility_classes("kit-label-options-trigger");
        let trigger = if SERVER {
            trigger.with_action_state()
        } else {
            trigger
        };
        let prefix = MenuCommand::new(
            "label-option-prefix",
            "Prefix Match",
            act.to_owned(),
            "prefix-match",
        )
        .with_checked(self.prefix_match);
        let prefix = if SERVER {
            prefix.with_action_state()
        } else {
            prefix
        };
        let menu = Menu::new(
            "label-options-menu",
            "Options",
            trigger,
            vec![MenuEntry::Command(prefix)],
        )
        .with_popup_id("label-options-popup")
        .with_popup_anchor("label-options")
        .with_popup_classes("kit-alert-menu kit-label-options-menu")
        .render(self.options_open);
        foundation_ui_runtime::html! {
            <Stack id="label-options-row" axis="horizontal" class="kit-label-options-row">
                {menu}
            </Stack>
        }
    }

    fn render_highlighting_section<const SERVER: bool>(&self, act: &str) -> Html {
        let mut search = TextInput::new("label-query", "Search labels")
            .with_placeholder("Search labels")
            .with_change(act.to_owned())
            .with_submit(act.to_owned())
            .with_clear_on_escape()
            .with_utility_classes("kit-label-search");
        if SERVER {
            search = search.with_action_state();
        }
        let search_input = search.render(self.query.clone());
        let mask_classes = if self.mask {
            "kit-label-mask-toggle kit-label-mask-toggle-on center-face"
        } else {
            "kit-label-mask-toggle center-face"
        };
        let mut mask_toggle = Toggle::new("label-mask", "Mask", act.to_owned())
            .with_text("Mask")
            .with_variant(ToggleVariant::Ghost)
            .with_utility_classes(mask_classes);
        if SERVER {
            mask_toggle = mask_toggle.with_action_state();
        }
        let mask_box = mask_toggle.render(self.mask, true);

        let results = self.render_highlighting_box();

        section(
            "label-highlighting",
            "Highlighting",
            "Find matching text across Latin and CJK content.",
            foundation_ui_runtime::html! {
                <Stack class="kit-label-sample-column" spacing="16">
                    <Stack id="label-highlighting-controls" axis="horizontal" align="center" spacing="8" class="kit-label-controls-row">
                        {search_input}
                        {mask_box}
                    </Stack>
                    {results}
                </Stack>
            },
        )
    }

    fn render_highlighting_box(&self) -> Html {
        let latin = Label::new("label-highlight-latin", LATIN_SAMPLE)
            .with_utility_classes("kit-label-text")
            .with_match_classes("kit-label-match");
        let cjk = Label::new("label-highlight-cjk", CJK_SAMPLE)
            .with_utility_classes("kit-label-text")
            .with_match_classes("kit-label-match");
        let (latin_view, cjk_view) = if self.mask {
            (latin.render_masked(), cjk.render_masked())
        } else {
            (
                latin.render_highlighted_with_options(LATIN_SAMPLE, &self.query, self.prefix_match),
                cjk.render_highlighted_with_options(CJK_SAMPLE, &self.query, self.prefix_match),
            )
        };
        foundation_ui_runtime::html! {
            <Stack id="label-highlighting-box" class="kit-label-inner-box" spacing="12">
                {latin_view}
                {cjk_view}
            </Stack>
        }
    }

    fn render_masked_section<const SERVER: bool>(&self, act: &str) -> Html {
        let box_view = self.render_masked_box::<SERVER>(act);
        section(
            "label-masked",
            "Masked",
            "Reveal or conceal sensitive values in place.",
            box_view,
        )
    }

    fn render_masked_box<const SERVER: bool>(&self, act: &str) -> Html {
        let caption = Label::new("label-masked-caption", "Available balance")
            .with_utility_classes("kit-label-caption")
            .render();
        let balance_label = Label::new("label-masked-balance", BALANCE_SAMPLE)
            .with_utility_classes("kit-label-balance");
        let balance = if self.mask {
            balance_label.render_masked()
        } else {
            balance_label.render()
        };
        let (eye_label, eye_asset) = if self.mask {
            ("Reveal balance", "/explorer-media/eye-off.svg")
        } else {
            ("Mask balance", "/explorer-media/eye.svg")
        };
        let eye_icon = Icon::new("label-masked-eye-icon", "")
            .with_size(16)
            .with_utility_classes("icon-tint kit-label-eye-icon")
            .render(eye_asset);
        let mut toggle = Button::new("label-masked-toggle", eye_label, act.to_owned())
            .with_value("toggle-mask")
            .with_utility_classes("kit-label-eye-btn");
        if SERVER {
            toggle = toggle.with_action_state();
        }
        let eye_btn = toggle.render_with_content(eye_icon, true);

        foundation_ui_runtime::html! {
            <Stack id="label-masked-box" axis="horizontal" align="center" class="kit-label-inner-box kit-label-masked-row">
                <Stack class="kit-label-balance-col" spacing="4">
                    {caption}
                    {balance}
                </Stack>
                {eye_btn}
            </Stack>
        }
    }
}

fn render_default_section() -> Html {
    let account = Label::new("label-default-account", "Account details")
        .with_utility_classes("kit-label-text")
        .render();
    let company = Label::new("label-default-company", "Company address")
        .with_utility_classes("kit-label-text")
        .with_secondary_name("label-default-company-secondary")
        .with_secondary_classes("kit-label-secondary")
        .render_with_secondary("Optional");
    let owner = Label::new("label-default-owner", "Workspace owner")
        .with_utility_classes("kit-label-semibold")
        .with_secondary_name("label-default-owner-secondary")
        .with_secondary_classes("kit-label-secondary")
        .render_with_secondary("Administrator");
    section(
        "label-default",
        "Default",
        "Present primary text with optional supporting context.",
        foundation_ui_runtime::html! {
            <Stack class="kit-label-sample-column" spacing="16">
                {account}
                {company}
                {owner}
            </Stack>
        },
    )
}

fn render_layout_section() -> Html {
    let start = Label::new("label-layout-start", "Start aligned")
        .with_alignment(LabelAlignment::Start)
        .with_utility_classes("kit-label-text kit-label-full")
        .render();
    let center = Label::new("label-layout-center", "Center aligned")
        .with_alignment(LabelAlignment::Center)
        .with_utility_classes("kit-label-text kit-label-full")
        .render();
    let end = Label::new("label-layout-end", "End aligned")
        .with_alignment(LabelAlignment::End)
        .with_utility_classes("kit-label-text kit-label-full")
        .render();
    let wrap = Label::new(
        "label-layout-wrap",
        "Long labels wrap cleanly inside constrained layouts.",
    )
    .with_utility_classes("kit-label-wrap")
    .render();

    section(
        "label-layout",
        "Layout",
        "Labels support alignment and natural wrapping.",
        foundation_ui_runtime::html! {
            <Stack class="kit-label-sample-column" spacing="16">
                <Stack id="label-layout-aligned-box" class="kit-label-muted-box" spacing="8">
                    {start}
                    {center}
                    {end}
                </Stack>
                <Stack id="label-layout-wrap-box" class="kit-label-wrap-box">
                    {wrap}
                </Stack>
            </Stack>
        },
    )
}

fn section(id: &str, title: &str, description: &str, body: Html) -> Html {
    let heading = format!("{id}-heading");
    let caption = format!("{id}-description");
    let frame = format!("{id}-frame");
    let title = title.to_owned();
    let description = description.to_owned();
    foundation_ui_runtime::html! {
        <Stack id={id.to_owned()} class="kit-label-section" spacing="0">
            <Text id={heading} class="kit-label-heading">{title}</Text>
            <Text id={caption} class="kit-label-caption-text">{description}</Text>
            <Stack id={frame} class="kit-label-frame" align="center">
                {body}
            </Stack>
        </Stack>
    }
}

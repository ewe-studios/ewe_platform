//! Render the Kit `LayoutDirection` gallery with Direction and Arabic Form sections.

use std::num::NonZeroU32;

use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::{
    components::{
        language::{Label, LayoutDirection},
        navigation::{NavigationTab, Tabs},
        visuals::Icon,
        Button, Checkbox, Slider, Switch, SwitchColor, Tab, TextInput,
    },
    shared::{
        slider::SliderRange,
        tabs::TabStyle,
        ui_base::{CheckState, SwitchState},
    },
    stories::explorer::{
        document::{input_error, render_context, with_state, Appearance, Document},
        panels::Site,
    },
};

#[derive(Debug)]
pub(in super::super) struct Gallery {
    direction: LayoutDirection,
    tab: &'static str,
    name: String,
    search: String,
    notifications: bool,
    volume: u32,
    remember: bool,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            direction: LayoutDirection::LeftToRight,
            tab: "account",
            name: "مرحبا بالعالم".to_owned(),
            search: String::new(),
            notifications: true,
            volume: 30,
            remember: false,
        }
    }
}

struct LocalLayoutDirection;
struct ServerLayoutDirection;

#[foundation_ui_runtime::view_defaults(name = "explorer_layout_direction_gallery")]
impl RenderPlatform for LocalLayoutDirection {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The layout direction action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerLayoutDirection {
    type State = String;
    type Input = String;
    const NAME: &'static str = "explorer_layout_direction_gallery";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The layout direction action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerLayoutDirection)
    } else {
        actions.register(LocalLayoutDirection)
    }
}

fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerLayoutDirection, String>()
    } else {
        typed_action_reference::<LocalLayoutDirection, String>()
    }
}

fn refresh_catalog_direction(
    ctx: &Context,
    document: &mut Document,
    direction: LayoutDirection,
) -> ActionResult {
    let is_desktop = ctx.platform() == foundation_ui_wire::Platform::Desktop;
    if is_desktop && document.mount.is_some() {
        let class = if matches!(document.appearance, Appearance::Inverted) {
            "gallery-shell gallery-opposite"
        } else {
            "gallery-shell"
        };
        let shell = direction.apply(
            foundation_ui_runtime::html! {
                <Stack id="component-catalog" class={class}/>
            },
            document.locale().tag(),
        );
        let render = render_context(ctx, document);
        document
            .mounted_view()?
            .refresh(&render, ctx.receiver(), &shell, &["component-catalog"])?;
    }
    Ok(())
}

fn handle_change<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    site: Site,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    if event.event_name != "change" {
        return None;
    }
    if site.owns(document, "layout-direction-name", event) {
        document
            .panel_state
            .language
            .layout_direction_gallery
            .name
            .clone_from(&event.input_value);
        return Some(Ok(()));
    }
    if site.owns(document, "layout-direction-search", event) {
        document
            .panel_state
            .language
            .layout_direction_gallery
            .search
            .clone_from(&event.input_value);
        return Some(Ok(()));
    }
    if site.owns(document, "layout-direction-notifications", event) {
        document
            .panel_state
            .language
            .layout_direction_gallery
            .notifications = event.input_value == "true";
        return Some(site.refresh::<SERVER>(
            ctx,
            document,
            "LayoutDirection",
            &["layout-direction-notifications"],
        ));
    }
    if site.owns(document, "layout-direction-volume", event) {
        let value = match event.input_value.parse::<u32>() {
            Ok(val) => val.min(100),
            Err(_) => return Some(Err(input_error("Supply a numeric volume level"))),
        };
        document
            .panel_state
            .language
            .layout_direction_gallery
            .volume = value;
        return Some(site.refresh::<SERVER>(
            ctx,
            document,
            "LayoutDirection",
            &["layout-direction-volume"],
        ));
    }
    if site.owns(document, "layout-direction-remember", event) {
        document
            .panel_state
            .language
            .layout_direction_gallery
            .remember = event.input_value == "true";
        return Some(site.refresh::<SERVER>(
            ctx,
            document,
            "LayoutDirection",
            &["layout-direction-remember"],
        ));
    }
    None
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "LayoutDirection")?;
        if let Some(result) = handle_change::<SERVER, _>(ctx, document, site, event) {
            return result;
        }
        if !matches!(event.event_name.as_str(), "tap" | "click") {
            return Err(input_error("Activate a Layout Direction control"));
        }
        handle_tap::<SERVER, _>(ctx, document, site, event)
    })?
}

fn handle_tap<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    site: Site,
    event: &Interaction<T>,
) -> ActionResult {
    match event.input_value.as_str() {
        "flip" if site.owns(document, "layout-direction-flip", event) => {
            let next_dir = {
                let gallery = &mut document.panel_state.language.layout_direction_gallery;
                gallery.direction = gallery.direction.toggle();
                gallery.direction
            };
            refresh_catalog_direction(ctx, document, next_dir)?;
            site.refresh::<SERVER>(
                ctx,
                document,
                "LayoutDirection",
                &[
                    "layout-direction-status",
                    "layout-direction-flip",
                    "layout-direction-next-icon",
                    "layout-direction-form-root",
                ],
            )
        }
        "account" | "profile" | "settings" => {
            let tab = match event.input_value.as_str() {
                "account" if site.owns(document, "layout-direction-tab-account", event) => {
                    "account"
                }
                "profile" if site.owns(document, "layout-direction-tab-profile", event) => {
                    "profile"
                }
                "settings" if site.owns(document, "layout-direction-tab-settings", event) => {
                    "settings"
                }
                _ => return Err(input_error("Select a valid Arabic form tab")),
            };
            document
                .panel_state
                .language
                .layout_direction_gallery
                .tab = tab;
            site.refresh::<SERVER>(
                ctx,
                document,
                "LayoutDirection",
                &[
                    "layout-direction-tab-account",
                    "layout-direction-tab-profile",
                    "layout-direction-tab-settings",
                ],
            )
        }
        "save" if site.owns(document, "layout-direction-save", event) => Ok(()),
        "cancel" if site.owns(document, "layout-direction-cancel", event) => Ok(()),
        "next" if site.owns(document, "layout-direction-next", event) => Ok(()),
        _ => Err(input_error("Choose a Layout Direction command")),
    }
}

impl Gallery {
    pub(in super::super) fn render<const SERVER: bool>(&self) -> Html {
        let act = action::<SERVER>();
        let direction_section = self.render_direction_section::<SERVER>(&act);
        let form_section = self.render_arabic_form_section::<SERVER>(&act);
        let root = foundation_ui_runtime::html! {
            <Stack id="layout-direction-gallery" class="kit-dir-page" spacing="48">
                {direction_section}
                {form_section}
            </Stack>
        };
        self.direction.apply(root, "en")
    }

    fn render_direction_section<const SERVER: bool>(&self, act: &str) -> Html {
        let mut toggle = Button::new(
            "layout-direction-flip",
            self.direction.toggle_button_label(),
            act.to_owned(),
        )
        .with_value("flip")
        .with_utility_classes("kit-dir-btn");
        if SERVER {
            toggle = toggle.with_action_state();
        }
        let status = Label::new("layout-direction-status", self.direction.status_label())
            .with_utility_classes("kit-dir-status")
            .render();
        let row = foundation_ui_runtime::html! {
            <Stack id="layout-direction-direction-row" axis="horizontal" align="center" spacing="12" class="kit-dir-row">
                {status}
                {toggle.render(true)}
            </Stack>
        };
        foundation_ui_runtime::html! {
            <Stack id="layout-direction-direction-section" class="kit-dir-section" spacing="0">
                <Text id="layout-direction-heading" class="kit-dir-heading">{"Direction"}</Text>
                <Text id="layout-direction-description" class="kit-dir-caption">{"One global setting; components never take a per-instance direction."}</Text>
                <Stack id="layout-direction-direction-frame" class="kit-dir-frame" align="center">
                    {row}
                </Stack>
            </Stack>
        }
    }

    fn render_arabic_form_section<const SERVER: bool>(&self, act: &str) -> Html {
        let tabs = self.render_arabic_tabs::<SERVER>(act);
        let (name_field, search_field, notifications, volume_slider, remember) =
            self.render_arabic_controls::<SERVER>(act);
        let actions = self.render_arabic_actions::<SERVER>(act);

        let name_label = Label::new("layout-direction-name-label", "الاسم")
            .with_utility_classes("kit-dir-field-label")
            .render();
        let notif_label = Label::new("layout-direction-notifications-label", "الإشعارات")
            .with_utility_classes("kit-dir-field-label")
            .render();
        let notif_desc = Label::new(
            "layout-direction-notifications-desc",
            "تلقي التحديثات حول نشاط حسابك.",
        )
        .with_utility_classes("kit-dir-field-desc")
        .render();
        let volume_label = Label::new("layout-direction-volume-label", "مستوى الصوت")
            .with_utility_classes("kit-dir-field-label")
            .render();

        let form_inner = foundation_ui_runtime::html! {
            <Stack id="layout-direction-form" class="kit-dir-form" spacing="16">
                {tabs}
                <Stack id="layout-direction-name-group" class="kit-dir-field-group" spacing="4">
                    {name_label}
                    {name_field}
                </Stack>
                {search_field}
                <Stack id="layout-direction-notifications-row" axis="horizontal" align="center" class="kit-dir-notif-row">
                    <Stack class="kit-dir-notif-copy" spacing="4">
                        {notif_label}
                        {notif_desc}
                    </Stack>
                    {notifications}
                </Stack>
                <Stack id="layout-direction-volume-group" class="kit-dir-field-group" spacing="8">
                    {volume_label}
                    {volume_slider}
                </Stack>
                {remember}
                {actions}
            </Stack>
        };
        let form_root = self.direction.apply(
            foundation_ui_runtime::html! {
                <Stack id="layout-direction-form-root" class="kit-dir-form-root" align="center">
                    {form_inner}
                </Stack>
            },
            "ar",
        );

        foundation_ui_runtime::html! {
            <Stack id="layout-direction-form-section" class="kit-dir-section" spacing="0">
                <Text id="layout-direction-form-heading" class="kit-dir-heading">{"Arabic Form"}</Text>
                <Stack id="layout-direction-form-frame" class="kit-dir-frame" align="center">
                    {form_root}
                </Stack>
            </Stack>
        }
    }

    fn render_arabic_tabs<const SERVER: bool>(&self, act: &str) -> Html {
        let choices = [
            ("account", "layout-direction-tab-account", "الحساب"),
            ("profile", "layout-direction-tab-profile", "الملف الشخصي"),
            ("settings", "layout-direction-tab-settings", "الإعدادات"),
        ]
        .map(|(value, id, label)| {
            let mut tab = Tab::new(id, label, act.to_owned()).with_style(TabStyle::Underline);
            if SERVER {
                tab = tab.with_action_state();
            }
            NavigationTab::new(value, tab)
        });
        let mut tabs = Tabs::new("layout-direction-tabs", self.tab).render(&choices, 3, None);
        if let Some(strip) = tabs.children.first_mut() {
            crate::stories::explorer::catalog::sample_class(strip, "kit-dir-tabs");
            for child in &mut strip.children {
                crate::stories::explorer::catalog::sample_class(child, "kit-dir-tab");
            }
        }
        tabs
    }

    fn render_arabic_controls<const SERVER: bool>(&self, act: &str) -> (Html, Html, Html, Html, Html) {
        let mut name_input = TextInput::new("layout-direction-name", "الاسم الكامل")
            .with_placeholder("الاسم الكامل")
            .with_change(act.to_owned())
            .with_utility_classes("kit-dir-input");
        let mut search_input = TextInput::new("layout-direction-search", "بحث…")
            .with_search_icon()
            .with_placeholder("بحث…")
            .with_change(act.to_owned())
            .with_utility_classes("kit-dir-input kit-dir-search");
        let mut notif_switch = Switch::new("layout-direction-notifications", "الإشعارات", act.to_owned())
            .with_color(SwitchColor::Neutral)
            .without_label();
        let mut remember_box = Checkbox::new("layout-direction-remember", "تذكرني", act.to_owned())
            .with_visible_label()
            .with_utility_classes("kit-dir-checkbox");
        if SERVER {
            name_input = name_input.with_action_state();
            search_input = search_input.with_action_state();
            notif_switch = notif_switch.with_action_state();
            remember_box = remember_box.with_action_state();
        }
        let volume_slider = Slider::new(
            "layout-direction-volume",
            "مستوى الصوت",
            SliderRange::new(0, 100, NonZeroU32::MIN).expect("Non-zero step"),
            act.to_owned(),
        )
        .with_utility_classes("kit-slider-neutral")
        .render(self.volume, true);
        let remember_state = if self.remember {
            CheckState::Checked
        } else {
            CheckState::Unchecked
        };
        (
            name_input.render(self.name.clone()),
            search_input.render(self.search.clone()),
            notif_switch.render(SwitchState {
                checked: self.notifications,
                enabled: true,
            }),
            volume_slider,
            remember_box.render(remember_state, true),
        )
    }

    fn render_arabic_actions<const SERVER: bool>(&self, act: &str) -> Html {
        let mut save = Button::new("layout-direction-save", "حفظ", act.to_owned())
            .with_value("save")
            .with_utility_classes("kit-dir-primary");
        let mut cancel = Button::new("layout-direction-cancel", "إلغاء", act.to_owned())
            .with_value("cancel")
            .with_utility_classes("kit-dir-outline");
        let mut next = Button::new("layout-direction-next", "التالي", act.to_owned())
            .with_value("next")
            .with_utility_classes("kit-dir-ghost");
        if SERVER {
            save = save.with_action_state();
            cancel = cancel.with_action_state();
            next = next.with_action_state();
        }
        let chevron_asset = if self.direction.is_rtl() {
            "/explorer-media/chevron-left.svg"
        } else {
            "/explorer-media/chevron-right.svg"
        };
        let chevron = Icon::new("layout-direction-next-icon", "")
            .with_size(16)
            .with_utility_classes("icon-tint kit-dir-next-icon")
            .render(chevron_asset);
        let next_btn =
            next.render_with_icons(Some(chevron), None, None, "8", "kit-dir-next-face", true);
        foundation_ui_runtime::html! {
            <Stack id="layout-direction-actions" axis="horizontal" align="center" spacing="8" class="kit-dir-actions">
                {save.render(true)}
                {cancel.render(true)}
                {next_btn}
            </Stack>
        }
    }
}

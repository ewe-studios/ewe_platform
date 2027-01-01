//! Show dismissal, local feedback, and optional loading motion.

use crate::components::{
    CancelButton,
    menus::{Menu, MenuCheckSide, MenuCommand, MenuEntry, MenuIcons, MenuPopupPlacement},
    navigation::{Separator, SeparatorAxis},
    overlays::{
        Alert, HoverCard, Notification, Popover, Progress, ProgressFormat, Severity, Shimmer,
        Spinner, Tooltip,
    },
    visuals::Icon,
};
use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{ActionError, ActionRegistry, RegistrationError},
    view::template_types::{Html, HtmlText},
};
use foundation_ui_wire::MountSurface;

use crate::stories::explorer::document::{Document, input_error};

use super::{
    Category, Panel, Site,
    sample_actions::{self, Family, Update},
};

#[derive(Debug, Default)]
pub(super) struct State {
    alerts: alert_examples::Examples,
    confirmation: alert_dialog_examples::Examples,
    hover_open: bool,
    notice_one: bool,
    notice_two: bool,
    notification_gallery: notification_gallery::Gallery,
    popover: popover_examples::Examples,
    progress: Upload,
    sheet: sheet_examples::Examples,
    shimmer: shimmer_examples::Examples,
    spinner: spinner_examples::Examples,
    tips: tooltip_examples::Examples,
}

#[path = "alert_dialog_examples.rs"]
mod alert_dialog_examples;
#[path = "alert_examples.rs"]
mod alert_examples;
#[path = "hover_card_gallery.rs"]
mod hover_card_gallery;
#[path = "notification_gallery.rs"]
mod notification_gallery;
#[path = "sheet_examples.rs"]
mod sheet_examples;
#[path = "shimmer_examples.rs"]
mod shimmer_examples;
#[path = "skeleton_examples.rs"]
mod skeleton_examples;
#[path = "spinner_examples.rs"]
mod spinner_examples;
#[path = "tooltip_examples.rs"]
mod tooltip_examples;

struct Samples;

impl Family for Samples {
    const ACTION: &'static str = "change_explorer_overlay_sample";

    fn change(
        document: &mut Document,
        key: &str,
        command: &str,
    ) -> Result<Update, ErrorTrace<ActionError>> {
        let state = &mut document.panel_state.overlays;
        match (key, command) {
            ("Alert", command) if state.alerts.change(command) => {}
            ("AlertDialog", command) if state.confirmation.change(command) => {}
            ("HoverCard", "toggle") => state.hover_open = !state.hover_open,
            ("HoverCard", "reset") => state.hover_open = false,
            ("Notification", "first") if state.notice_one => {
                return Ok(Update::Refresh(&["notification-task-one"]));
            }
            ("Notification", "second") if state.notice_two => {
                return Ok(Update::Refresh(&["notification-task-two"]));
            }
            ("Notification", "first") => state.notice_one = true,
            ("Notification", "second") => state.notice_two = true,
            ("Notification", "reset") => {
                state.notice_one = false;
                state.notice_two = false;
            }
            ("Popover", "reset") => state.popover = popover_examples::Examples::default(),
            ("Progress", command) => state.progress.change(command)?,
            ("Sheet", "reset") => state.sheet.reset(),
            ("Shimmer", command) if state.shimmer.change(command) => {}
            ("Skeleton", command) if skeleton_examples::Examples::change(command) => {}
            ("Spinner", command) if state.spinner.change(command) => {}
            ("Tooltip", "remove") => state.tips.set_removed(true),
            ("Tooltip", "restore") => state.tips.set_removed(false),
            ("Tooltip", "reset") => state.tips = tooltip_examples::Examples::default(),
            (
                "Tooltip",
                "search" | "info" | "right" | "immediate" | "default" | "slow" | "custom",
            ) => return Ok(Update::None),
            _ => return Err(input_error("Choose a named overlay command")),
        }
        Ok(Update::Replace)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    popover_examples::register::<SERVER>(actions)?;
    notification_gallery::register::<SERVER>(actions)?;
    sheet_examples::register::<SERVER>(actions)?;
    tooltip_examples::register::<SERVER>(actions)?;
    sample_actions::register::<SERVER, Samples>(actions)
}

fn control<const SERVER: bool>(key: &str, command: &str, label: impl Into<HtmlText>) -> Html {
    sample_actions::button::<SERVER, Samples>(key, command, label).render(true)
}

fn hover_card<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let trigger = control::<SERVER>(
        "HoverCard",
        "toggle",
        foundation_i18n::text!(ctx, "Show file details"),
    );
    let mut card = HoverCard::new(
        "hover-card-details",
        foundation_i18n::text!(ctx, "Project brief details"),
    )
    .with_anchor("hover-card-toggle");
    if state.hover_open {
        card.open();
    }
    let lines = (1..=14)
        .map(|line| {
            foundation_ui_runtime::html! {
                <Stack id={format!("hover-card-detail-{line}")} height="24">
                    <Text>{foundation_i18n::text!(ctx, "Project note {line}", line = line)}</Text>
                </Stack>
            }
        })
        .collect::<Vec<_>>();
    let details = card.render(foundation_ui_runtime::html! {
        <Stack width="220" height="116"><Scroll id="hover-card-scroll">{lines}</Scroll></Stack>
    });
    foundation_ui_runtime::html! { <Stack>{trigger}{details}</Stack> }
}

fn notifications<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let mut notices = Notification::new("notification-list");
    if state.notice_one {
        notices.push(
            "notification-task-one",
            foundation_i18n::text!(ctx, "First task cancelled"),
        );
    }
    if state.notice_two {
        notices.push(
            "notification-task-two",
            foundation_i18n::text!(ctx, "Second task cancelled"),
        );
    }
    let notices = notices.render();
    let first = control::<SERVER>(
        "Notification",
        "first",
        foundation_i18n::text!(ctx, "Cancel first task"),
    );
    let second = control::<SERVER>(
        "Notification",
        "second",
        foundation_i18n::text!(ctx, "Cancel second task"),
    );
    foundation_ui_runtime::html! { <Stack>{first}{second}{notices}</Stack> }
}

mod popover_examples {
    use super::{Ctx, Html, HtmlText, Popover, Site, input_error, sample_actions::with_class};
    use crate::stories::explorer::document::with_state;
    use crate::{
        components::{
            Button, Checkbox, TextInput,
            collections::Scrollbar,
            fields::FOCUS_ON_UPDATE_CLASS,
            menus::{Menu as PopupMenu, MenuCommand, MenuEntry, MenuIcons},
            navigation::{Separator, SeparatorAxis},
        },
        shared::ui_base::CheckState,
    };
    use foundation_ui_runtime::{
        action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
        view::{RenderPlatform, typed_action_reference},
    };

    #[derive(Debug, Default, PartialEq)]
    enum Menu {
        #[default]
        Closed,
        Loading,
        Loaded,
    }

    #[derive(Debug)]
    enum Feedback {
        Copied,
        Dismissed,
        Info(usize),
    }

    #[derive(Debug, Default)]
    pub(super) struct Examples {
        trigger: Option<String>,
        dismissed: Option<String>,
        draft: String,
        query: String,
        arrow: bool,
        menu: Menu,
        result: Option<Feedback>,
    }

    impl Examples {
        fn active(&self, site: Site) -> Option<&str> {
            match site {
                Site::Preview => self
                    .trigger
                    .as_deref()
                    .filter(|name| *name == "popover-open"),
                Site::Detail => self
                    .trigger
                    .as_deref()
                    .or(self.dismissed.is_none().then_some("popover-default")),
            }
        }

        fn close(&mut self, site: Site) {
            self.dismissed = self.active(site).map(str::to_owned);
            self.trigger = None;
            self.menu = Menu::Closed;
            self.query.clear();
        }
    }

    const EDGES: [(&str, &str, crate::components::overlays::PopoverPlacement); 8] = {
        use crate::components::overlays::PopoverPlacement;
        [
            ("popover-TopLeft", "TopLeft", PopoverPlacement::TopLeft),
            (
                "popover-TopCenter",
                "TopCenter",
                PopoverPlacement::TopCenter,
            ),
            ("popover-TopRight", "TopRight", PopoverPlacement::TopRight),
            (
                "popover-LeftCenter",
                "LeftCenter",
                PopoverPlacement::LeftCenter,
            ),
            (
                "popover-RightCenter",
                "RightCenter",
                PopoverPlacement::RightCenter,
            ),
            (
                "popover-BottomLeft",
                "BottomLeft",
                PopoverPlacement::BottomLeft,
            ),
            (
                "popover-BottomCenter",
                "BottomCenter",
                PopoverPlacement::BottomCenter,
            ),
            (
                "popover-BottomRight",
                "BottomRight",
                PopoverPlacement::BottomRight,
            ),
        ]
    };

    fn change<const SERVER: bool, T>(
        ctx: &Context,
        token: &str,
        event: &Interaction<T>,
    ) -> ActionResult {
        with_state::<SERVER, _>(ctx, token, |document, _| {
            let site = Site::for_panel(document, "Popover")?;
            let owns = |name: &str| site.owns(document, name, event);
            let value = event.input_value.as_str();
            let state = &document.panel_state.overlays.popover;
            let active = state.active(site);
            match event.event_name.as_str() {
                "input" | "change" | "submit"
                    if active == Some("popover-edit") && owns("popover-input") =>
                {
                    document
                        .panel_state
                        .overlays
                        .popover
                        .draft
                        .clone_from(&event.input_value);
                    return Ok(());
                }
                "input" | "change" | "submit"
                    if active == Some("popover-list") && owns("popover-search") =>
                {
                    if event.event_name == "submit" {
                        document.panel_state.overlays.popover.close(site);
                    } else {
                        document
                            .panel_state
                            .overlays
                            .popover
                            .query
                            .clone_from(&event.input_value);
                        return crate::stories::explorer::catalog::replace_sample_target::<SERVER>(
                            ctx,
                            document,
                            "Popover",
                            site,
                            "popover-rows",
                        );
                    }
                }
                "change" if owns("popover-arrow") => {
                    document.panel_state.overlays.popover.arrow = value
                        .parse()
                        .map_err(|_| input_error("Choose an arrow state"))?;
                }
                "tap" | "click" if value == "popover-right" && owns(value) => return Ok(()),
                "tap" | "click"
                    if value == "loaded:popover-submenu"
                        && owns("popover-submenu")
                        && state.menu == Menu::Loading =>
                {
                    document.panel_state.overlays.popover.menu = Menu::Loaded;
                }
                "tap" | "click" => {
                    let name = if value == "context:popover-right" {
                        "popover-right"
                    } else {
                        value
                    };
                    if !owns(name) {
                        return Err(input_error("Use a mounted popover command"));
                    }
                    let state = &mut document.panel_state.overlays.popover;
                    match name {
                        "popover-submenu" => state.menu = Menu::Loading,
                        "popover-close" | "popover-submit" | "popover-copy" | "popover-dismiss" => {
                            if name == "popover-copy" {
                                state.result = Some(Feedback::Copied);
                            }
                            if name == "popover-dismiss" {
                                state.result = Some(Feedback::Dismissed);
                            }
                            state.close(site);
                        }
                        item if item.starts_with("popover-item-") => state.close(site),
                        item if item.starts_with("popover-loaded-") => {
                            let index = item["popover-loaded-".len()..]
                                .parse()
                                .map_err(|_| input_error("Choose a loaded item"))?;
                            state.result = Some(Feedback::Info(index));
                            state.close(site);
                        }
                        "popover-open" | "popover-default" | "popover-edit" | "popover-list"
                        | "popover-right" | "popover-style" | "popover-async" | "popover-free"
                        | "popover-bounded" => open(state, name),
                        edge if EDGES.iter().any(|(id, _, _)| *id == edge) => open(state, name),
                        _ => return Err(input_error("Choose a popover command")),
                    }
                }
                _ => return Err(input_error("Choose a popover control")),
            }
            site.replace::<SERVER>(ctx, document, "Popover")
        })?
    }

    fn open(state: &mut Examples, name: &str) {
        state.trigger = Some(name.to_owned());
        state.dismissed = None;
        state.menu = Menu::Closed;
    }

    struct LocalChange;
    struct ServerChange;
    #[foundation_ui_runtime::view_defaults(name = "change_explorer_popover")]
    impl RenderPlatform for LocalChange {
        #[expect(
            clippy::unused_async_trait_impl,
            reason = "The action queues its update immediately"
        )]
        async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
            change::<false, _>(ctx, "", &event)
        }
    }
    impl RenderPlatform for ServerChange {
        type State = String;
        type Input = String;
        const NAME: &'static str = "change_explorer_popover";
        fn origin() -> Option<Origin> {
            Some(Origin::Server)
        }
        #[expect(
            clippy::unused_async_trait_impl,
            reason = "The action queues its update immediately"
        )]
        async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
            change::<true, _>(ctx, &event.state, &event)
        }
    }
    pub(super) fn register<const SERVER: bool>(
        actions: &mut ActionRegistry,
    ) -> Result<(), RegistrationError> {
        if SERVER {
            actions.register(ServerChange)
        } else {
            actions.register(LocalChange)
        }
    }
    fn action<const SERVER: bool>() -> String {
        if SERVER {
            typed_action_reference::<ServerChange, String>()
        } else {
            typed_action_reference::<LocalChange, String>()
        }
    }
    fn button<const SERVER: bool>(name: &str, label: impl Into<HtmlText>) -> Html {
        let button =
            Button::new(name.to_owned(), label, action::<SERVER>()).with_value(name.to_owned());
        let button = if SERVER {
            button.with_action_state()
        } else {
            button
        };
        button.render(true)
    }
    fn field<const SERVER: bool>(
        name: &'static str,
        label: impl Into<HtmlText>,
        value: &str,
    ) -> Html {
        let input = TextInput::new(name, label)
            .with_change(action::<SERVER>())
            .with_submit(action::<SERVER>());
        let input = if SERVER {
            input.with_action_state()
        } else {
            input
        };
        with_class(input.render(value.to_owned()), FOCUS_ON_UPDATE_CLASS)
    }
    fn close<const SERVER: bool>(ctx: &Ctx) -> Html {
        let button = super::CancelButton::new(
            "popover-close",
            foundation_i18n::text!(ctx, "Close"),
            action::<SERVER>(),
        )
        .with_value("popover-close");
        let button = if SERVER {
            button.with_action_state()
        } else {
            button
        };
        button.render(true)
    }

    fn list<const SERVER: bool>(state: &Examples, ctx: &Ctx) -> Html {
        let search = field::<SERVER>(
            "popover-search",
            foundation_i18n::text!(ctx, "Search items"),
            &state.query,
        );
        let query = state.query.to_lowercase();
        let items = (0..10)
            .filter_map(|index| {
                let text = foundation_i18n::text!(ctx, "Item {index}", index = index);
                text.to_lowercase()
                    .contains(&query)
                    .then(|| button::<SERVER>(&format!("popover-item-{index}"), text))
            })
            .collect::<Vec<_>>();
        let rows = Scrollbar::new("popover-rows", items.len(), 4).render_rows(items);
        foundation_ui_runtime::html! {<Stack width="238" spacing="4">{search}<Stack height="130">{rows}</Stack></Stack>}
    }

    fn menu_entry<const SERVER: bool>(
        id: &'static str,
        label: impl Into<HtmlText>,
        utility: &'static str,
        submenu: bool,
    ) -> MenuEntry {
        let mut cmd = MenuCommand::new(id, label.into(), action::<SERVER>(), id)
            .with_submenu_indicator(submenu);
        if !utility.is_empty() {
            cmd = cmd.with_utility_classes(utility);
        }
        if SERVER {
            cmd = cmd.with_action_state();
        }
        MenuEntry::Command(cmd)
    }

    fn async_menu_popup<const SERVER: bool>(state: &Examples, ctx: &Ctx, close_btn: Html) -> Html {
        let copy_label = foundation_i18n::text!(ctx, "Copy");
        let submenu_label = foundation_i18n::text!(ctx, "Async Submenu");
        let mut entries = vec![
            menu_entry::<SERVER>("popover-copy", copy_label, "", false),
            MenuEntry::Separator,
            menu_entry::<SERVER>("popover-submenu", submenu_label, "popup-load-trigger", true),
        ];
        match state.menu {
            Menu::Closed => (),
            Menu::Loading => entries.push(MenuEntry::Label {
                id: "popover-loading".into(),
                text: "Loading...".into(),
            }),
            Menu::Loaded => entries.extend((1..=3).map(|index| {
                let id = match index {
                    1 => "popover-loaded-1",
                    2 => "popover-loaded-2",
                    _ => "popover-loaded-3",
                };
                menu_entry::<SERVER>(
                    id,
                    foundation_i18n::text!(ctx, "Loaded Item {index}", index = index),
                    "",
                    false,
                )
            })),
        }
        entries.push(MenuEntry::Custom(close_btn));
        let popup_classes = if state.menu == Menu::Loading {
            "kit-menu-popup kit-popover-menu popup-dropdown popup-gap-4 popup-loading popup-delay-ms-1000"
        } else {
            "kit-menu-popup kit-popover-menu popup-dropdown popup-gap-4"
        };
        PopupMenu::popup("popover-async-menu", entries)
            .with_rich_items(true)
            .with_icons(MenuIcons::from_root("/explorer-media"))
            .with_separator_prefix("popover-async-separator")
            .with_popup_id("popover-form")
            .with_entries_id("popover-async-menu")
            .with_popup_anchor("popover-async")
            .with_popup_classes(popup_classes)
            .render_popup()
    }

    fn popover_body<const SERVER: bool>(state: &Examples, ctx: &Ctx, trigger: &str) -> Html {
        match trigger {
            "popover-default" => {
                foundation_ui_runtime::html! {<Text>This popover is open by default when first rendered.</Text>}
            }
            "popover-open" => {
                let greeting = foundation_i18n::text!(ctx, "Hello, this is a Popover.");
                let divider = Separator::new("popover-divider", SeparatorAxis::Horizontal, false)
                    .with_utility_classes("kit-popover-divider")
                    .render(None);
                let description = foundation_i18n::text!(
                    ctx,
                    "You can put any content here, including text, buttons, forms, and more."
                );
                foundation_ui_runtime::html! {
                    <Stack spacing="6">
                        <Text id="popover-greeting">{greeting}</Text>
                        {divider}
                        <Text>{description}</Text>
                    </Stack>
                }
            }
            "popover-edit" => {
                let input = field::<SERVER>(
                    "popover-input",
                    foundation_i18n::text!(ctx, "Form entry"),
                    &state.draft,
                );
                let submit = with_class(
                    button::<SERVER>("popover-submit", foundation_i18n::text!(ctx, "Submit")),
                    "kit-popover-primary-btn",
                );
                foundation_ui_runtime::html! {<Stack spacing="6"><Text>This is a form container.</Text><Text>Click submit to dismiss the popover.</Text>{input}{submit}</Stack>}
            }
            "popover-list" => list::<SERVER>(state, ctx),
            "popover-right" => {
                let dismiss = with_class(
                    button::<SERVER>("popover-dismiss", foundation_i18n::text!(ctx, "Dismiss")),
                    "kit-popover-primary-btn",
                );
                let greeting =
                    foundation_i18n::text!(ctx, "Hello, this is a Popover on the Bottom Right.");
                let divider =
                    Separator::new("popover-right-divider", SeparatorAxis::Horizontal, false)
                        .with_utility_classes("kit-popover-divider")
                        .render(None);
                foundation_ui_runtime::html! {
                    <Stack spacing="6"><Text id="popover-greeting">{greeting}</Text>{divider}{dismiss}</Stack>
                }
            }
            "popover-style" => {
                foundation_ui_runtime::html! {<Text>A styled Popover with custom background and text color.</Text>}
            }
            "popover-free" | "popover-bounded" => {
                let description = foundation_i18n::text!(
                    ctx,
                    "Opens leftward from the trigger, wider than the room."
                );
                foundation_ui_runtime::html! {<Text>{description}</Text>}
            }
            _ => foundation_ui_runtime::html! {<Text>Popover content</Text>},
        }
    }
    fn panel<const SERVER: bool>(state: &Examples, site: Site, ctx: &Ctx) -> Option<Html> {
        let trigger = state.active(site)?;
        let mut close_btn = close::<SERVER>(ctx);
        if matches!(site, Site::Detail) {
            close_btn = with_class(close_btn, "popup-escape-dismiss");
            close_btn.attributes.push(("hidden".into(), "true".into()));
        } else if !matches!(trigger, "popover-edit" | "popover-list") {
            close_btn = with_class(close_btn, FOCUS_ON_UPDATE_CLASS);
            if trigger == "popover-default" {
                close_btn = with_class(close_btn, "popup-initial-focus");
            }
        }
        if trigger == "popover-async" {
            return Some(async_menu_popup::<SERVER>(state, ctx, close_btn));
        }
        let mut popup = Popover::new("popover-form", foundation_i18n::text!(ctx, "Popover"))
            .with_anchor(trigger.to_owned())
            .with_arrow_id("popover-tip")
            .with_dismiss_on_outside_click(true)
            .with_escape_dismiss(true)
            .with_auto_focus(trigger == "popover-default");
        popup.open();
        let body = popover_body::<SERVER>(state, ctx, trigger);
        let edge = EDGES.iter().find(|(id, _, _)| *id == trigger);
        if let Some((_, _, placement)) = edge {
            popup = popup.with_placement(*placement).with_arrow(state.arrow);
        }
        popup = match trigger {
            "popover-bounded" => {
                popup.with_utility_classes("popup-top-right popup-bounded picker-popover")
            }
            "popover-free" => popup.with_utility_classes("popup-top-right picker-popover"),
            "popover-style" => popup.with_utility_classes("popup-primary"),
            _ => popup.with_utility_classes("picker-popover"),
        };
        let width = match trigger {
            "popover-open" => Some("382"),
            "popover-free" | "popover-bounded" => Some("194"),
            "popover-list" => Some("238"),
            _ if edge.is_some() => Some("128"),
            "popover-default" => None,
            _ => Some("270"),
        };
        let mut content_attrs = vec![
            ("id".into(), "popover-content".into()),
            ("spacing".into(), "6".into()),
        ];
        if trigger == "popover-default" {
            content_attrs.push(("class".into(), "popover-default-body".into()));
        }
        if let Some(width) = width {
            content_attrs.push(("width".into(), width.into()));
        }
        let mut content = Html::view_element("Stack", content_attrs, false);
        content.children.extend([body, close_btn]);
        popup.render(content)
    }
    fn section(id: &str, heading: &str, caption: &str, body: Html) -> Html {
        foundation_ui_runtime::html! {
            <Stack class="example-block" spacing="0">
                <Text id={format!("popover-heading-{id}")} class="att-heading">{heading}</Text>
                <Text id={format!("popover-caption-{id}")} class="att-caption">{caption}</Text>
                <Stack id={format!("popover-frame-{id}")} class="att-frame" align="center">
                    {body}
                </Stack>
            </Stack>
        }
    }

    #[allow(clippy::too_many_lines)]
    pub(super) fn render<const SERVER: bool>(state: &Examples, site: Site, ctx: &Ctx) -> Html {
        let active = state.active(site);
        let trigger = |name: &str, label: HtmlText| {
            let button = with_class(button::<SERVER>(name, label), "kit-popover-outline-btn");
            let button = if active == Some(name) {
                with_class(button, "kit-popover-open-btn")
            } else {
                button
            };
            if state.dismissed.as_deref() == Some(name) {
                with_class(button, FOCUS_ON_UPDATE_CLASS)
            } else {
                button
            }
        };
        let opener = trigger(
            "popover-open",
            foundation_i18n::text!(ctx, "Popover").into(),
        );
        let popup = panel::<SERVER>(state, site, ctx);
        if matches!(site, Site::Preview) {
            return foundation_ui_runtime::html! {<Stack>{opener}{popup}</Stack>};
        }
        let default = trigger(
            "popover-default",
            foundation_i18n::text!(ctx, "Default Open").into(),
        );
        let edit = trigger(
            "popover-edit",
            foundation_i18n::text!(ctx, "Popup Form").into(),
        );
        let list = trigger(
            "popover-list",
            foundation_i18n::text!(ctx, "Popup List").into(),
        );
        let right = with_class(
            trigger(
                "popover-right",
                foundation_i18n::text!(ctx, "Right Click Popover").into(),
            ),
            "context-trigger",
        );
        let style = trigger(
            "popover-style",
            foundation_i18n::text!(ctx, "Style Popover").into(),
        );
        let menu = trigger(
            "popover-async",
            foundation_i18n::text!(ctx, "Async Menu").into(),
        );
        let free = trigger("popover-free", foundation_i18n::text!(ctx, "Open").into());
        let bounded = trigger(
            "popover-bounded",
            foundation_i18n::text!(ctx, "Open").into(),
        );
        let arrow = Checkbox::new(
            "popover-arrow",
            foundation_i18n::text!(ctx, "Arrow"),
            action::<SERVER>(),
        )
        .with_utility_classes("kit-checkbox");
        let arrow = if SERVER {
            arrow.with_action_state()
        } else {
            arrow
        };
        let arrow = arrow.render(
            if state.arrow {
                CheckState::Checked
            } else {
                CheckState::Unchecked
            },
            true,
        );
        let [tl, tc, tr, lc, rc, bl, bc, br] =
            EDGES.map(|(id, label, _)| trigger(id, label.into()));
        let result = state.result.as_ref().map(|feedback| {
            let text = match feedback {
                Feedback::Copied => foundation_i18n::text!(ctx, "You have clicked copy"),
                Feedback::Dismissed => {
                    foundation_i18n::text!(ctx, "You have clicked dismiss via DismissEvent.")
                }
                Feedback::Info(index) => {
                    foundation_i18n::text!(ctx, "You have clicked info: {index}", index = index)
                }
            };
            foundation_ui_runtime::html! {
                <Text id="popover-result" class="live-region-polite att-caption">{text}</Text>
            }
        });
        let async_body = foundation_ui_runtime::html! {
            <Stack align="center" spacing="8">{menu}{result}</Stack>
        };
        let boundary_body = foundation_ui_runtime::html! {
            <Stack axis="horizontal" spacing="16" class="kit-popover-boundary-row">
                <Stack id="popover-free-pane" class="kit-popover-boundary-pane" align="start" spacing="8">
                    <Text class="kit-popover-boundary-title">Without</Text>{free}
                </Stack>
                <Stack id="popover-bounded-pane" class="kit-popover-boundary-pane" align="start" spacing="8">
                    <Text class="kit-popover-boundary-title">With boundary</Text>{bounded}
                </Stack>
            </Stack>
        };
        let anchor_section = foundation_ui_runtime::html! {
            <Stack class="example-block" spacing="0">
                <Stack axis="horizontal" align="start" class="kit-popover-anchor-header">
                    <Stack spacing="0" class="kit-popover-anchor-copy">
                        <Text id="popover-heading-anchor" class="att-heading">{"Anchor"}</Text>
                        <Text id="popover-caption-anchor" class="att-caption">{"Position content from each edge of the trigger."}</Text>
                    </Stack>
                    {arrow}
                </Stack>
                <Stack id="popover-frame-anchor" class="att-frame kit-popover-anchor-frame" spacing="16">
                    <Stack axis="horizontal" spacing="10" class="kit-popover-anchor-row">{tl}{tc}{tr}</Stack>
                    <Stack axis="horizontal" spacing="10" class="kit-popover-anchor-row">{lc}{rc}</Stack>
                    <Stack axis="horizontal" spacing="10" class="kit-popover-anchor-row">{bl}{bc}{br}</Stack>
                </Stack>
            </Stack>
        };
        foundation_ui_runtime::html! {
            <Stack id="popover-gallery" class="kit-popover-page" spacing="48">
                {section("default", "Default", "Display lightweight contextual content.", foundation_ui_runtime::html! {
                    <Stack axis="horizontal" align="center" spacing="16">{opener}{default}</Stack>
                })}
                {section("form", "Form", "Keep focus and controlled open state around a form.", edit)}
                {section("list", "List", "Place a scrollable selection list in the popover.", list)}
                {section("right", "Right click", "Open from the secondary mouse button.", right)}
                {section("style", "Custom style", "Customize appearance, radius, and shadow.", style)}
                {section("async", "Async submenu", "Rebuild submenu content after asynchronous loading.", async_body)}
                {section("boundary", "Boundary", "Keep a popover inside the pane its trigger sits in, not just the window.", boundary_body)}
                {anchor_section}
                {popup}
            </Stack>
        }
    }
}
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Upload tracks independent progress controls and open menus"
)]
struct Upload {
    value: Option<u8>,
    size: &'static str,
    loading: bool,
    playing: bool,
    cancelled: bool,
    size_menu: bool,
    value_menu: bool,
    options_menu: bool,
}

impl Default for Upload {
    fn default() -> Self {
        Self {
            value: Some(25),
            size: "medium",
            loading: false,
            playing: false,
            cancelled: false,
            size_menu: false,
            value_menu: false,
            options_menu: false,
        }
    }
}

impl Upload {
    fn change(&mut self, command: &str) -> Result<(), ErrorTrace<ActionError>> {
        match command {
            "size-menu" => {
                self.size_menu = !self.size_menu;
                self.value_menu = false;
                self.options_menu = false;
                return Ok(());
            }
            "value-menu" => {
                self.value_menu = !self.value_menu;
                self.size_menu = false;
                self.options_menu = false;
                return Ok(());
            }
            "options-menu" => {
                self.options_menu = !self.options_menu;
                self.size_menu = false;
                self.value_menu = false;
                return Ok(());
            }
            "reset" => {
                *self = Self {
                    value: None,
                    ..Self::default()
                }
            }
            "cancel" => {
                self.cancelled = true;
                self.value = None;
                self.playing = false;
                self.loading = false;
            }
            "loading" => {
                self.loading = !self.loading;
                self.cancelled = false;
                self.value.get_or_insert(25);
            }
            "xsmall" => self.size = "xsmall",
            "small" => self.size = "small",
            "medium" => self.size = "medium",
            "large" => self.size = "large",
            "step" if self.playing => {
                let next = (self.value.unwrap_or_default() + 2).min(100);
                self.value = Some(next);
                self.playing = next < 100;
            }
            _ => {
                let percent = match command {
                    "start" => 60,
                    "play" | "value-0" => 0,
                    "value-25" => 25,
                    "value-75" => 75,
                    "value-100" => 100,
                    _ => return Err(input_error("Choose a progress command")),
                };
                self.value = Some(percent);
                self.playing = command == "play";
                self.cancelled = false;
                if command == "start" {
                    self.loading = false;
                }
            }
        }
        self.size_menu = false;
        self.value_menu = false;
        self.options_menu = false;
        Ok(())
    }

    fn progress(&self, name: &'static str, label: HtmlText) -> Progress {
        let mut progress = Progress::new(name, label);
        if self.cancelled {
            progress.cancel();
        } else if let Some(value) = self.value.filter(|_| !self.loading) {
            progress = progress.with_value(u64::from(value), 100);
        }
        progress
    }

    fn display(&self, name: &'static str, label: HtmlText, format: ProgressFormat) -> Html {
        self.progress(name, label).render(format)
    }
}

fn progress_controls<const SERVER: bool>(
    upload: &Upload,
    ctx: &Ctx,
) -> (Vec<Html>, Vec<Html>, Html, Html, Option<Html>) {
    let option = |command: &str, label: &str, selected| {
        sample_actions::button::<SERVER, Samples>("Progress", command, label.to_owned())
            .with_selected(selected)
            .render(true)
    };
    let presets = [0, 25, 75, 100]
        .into_iter()
        .map(|value| {
            option(
                &format!("value-{value}"),
                &format!("{value}%"),
                upload.value == Some(value),
            )
        })
        .collect::<Vec<_>>();
    let sizes = ["XSmall", "Small", "Medium", "Large"]
        .into_iter()
        .map(|label| {
            let key = label.to_ascii_lowercase();
            option(&key, label, upload.size == key)
        })
        .collect::<Vec<_>>();
    let loading = option("loading", "Loading", upload.loading);
    let play = control::<SERVER>("Progress", "play", foundation_i18n::text!(ctx, "Play"));
    let step = upload.playing.then(|| {
        let advance = sample_actions::button::<SERVER, Samples>("Progress", "step", "Advance 2%")
            .with_utility_classes("progress-step")
            .render(true);
        foundation_ui_runtime::html! {
            <Stack id="progress-clock" class="progress-interval-ms-15">{advance}</Stack>
        }
    });
    (presets, sizes, loading, play, step)
}

fn progress<const SERVER: bool>(state: &State, ctx: &Ctx, site: Site) -> Html {
    let upload = &state.progress;
    let static_preview = matches!(site, Site::Preview);
    let (presets, sizes, loading, play, step) = progress_controls::<SERVER>(upload, ctx);
    let (start, cancel) = upload_controls::<SERVER>(ctx);
    let label = foundation_i18n::text!(ctx, "Sample upload");
    let linear = upload.display(
        "progress-linear",
        if upload.loading {
            foundation_i18n::text!(ctx, "Calculating…").into()
        } else {
            label.clone().into()
        },
        ProgressFormat::Linear,
    );
    let radial = upload.display(
        "progress-radial",
        if upload.loading {
            foundation_i18n::text!(ctx, "Preparing analysis…").into()
        } else {
            label.into()
        },
        ProgressFormat::Radial,
    );
    let measured = upload.value.filter(|_| !upload.loading);
    let estimate = measured.map(|_| {
        foundation_ui_runtime::html! {
            <Text id="progress-estimate">{"About 1 min left"}</Text>
        }
    });
    let description = measured.map(|_| {
        foundation_ui_runtime::html! {
            <Text id="progress-description">{"Scanning components and dependencies."}</Text>
        }
    });
    let retained = upload.loading.then(|| {
        let value = format!("{}%", upload.value.unwrap_or_default());
        foundation_ui_runtime::html! {<Text id="progress-upload-value">{value}</Text>}
    });
    let bar = if upload.loading {
        let mut sweep = Shimmer::new("progress-sweep", "");
        if static_preview {
            sweep = sweep
                .with_running(false)
                .with_utility_classes("static-preview");
        } else {
            sweep.replay();
        }
        sweep.render()
    } else {
        upload
            .progress("progress-bar", "".into())
            .render_track("progress-bar", ProgressFormat::Linear)
    };
    let ring = if upload.loading {
        let spinner = Spinner::new("progress-spinner", "Analyzing project").render();
        if static_preview {
            sample_actions::with_class(spinner, "static-preview")
        } else {
            spinner
        }
    } else {
        let track = upload
            .progress("progress-ring", "".into())
            .render_track("progress-ring", ProgressFormat::Radial);
        if static_preview {
            sample_actions::with_class(track, "static-preview")
        } else {
            track
        }
    };
    foundation_ui_runtime::html! {
        <Stack spacing="8">
            <Stack axis="horizontal" class="explorer-wrapping-row" spacing="4">{presets}{loading}{play}{step}</Stack>
            <Stack axis="horizontal" class="explorer-wrapping-row" spacing="4">{sizes}</Stack>
            <Text>{"Upload"}</Text>
            <Stack class="static-table-bordered" spacing="4">
                <Stack axis="horizontal" spacing="8"><Text id="progress-upload">{"Uploading design-assets.zip"}</Text>{retained}{linear}</Stack>
                {bar}
                <Stack axis="horizontal" spacing="8"><Text id="progress-transfer">{"24.8 MB of 96 MB"}</Text>{estimate}</Stack>
            </Stack>
            <Text>{"Circular"}</Text>
            <Stack class="static-table-bordered" axis="horizontal" align="center" spacing="8">
                {ring}
                <Stack spacing="4"><Text id="progress-analysis">{"Analyzing project"}</Text>{radial}{description}</Stack>
            </Stack>
            <Stack axis="horizontal" class="explorer-wrapping-row" spacing="4">{start}{cancel}</Stack>
        </Stack>
    }
}

fn progress_menu_entry<const SERVER: bool>(
    id: String,
    label: String,
    command: &str,
    checked: bool,
) -> MenuEntry {
    let mut cmd = MenuCommand::new(
        id,
        label,
        sample_actions::action::<SERVER, Samples>(),
        sample_actions::value("Progress", command),
    )
    .with_checked(checked)
    .with_utility_classes("kit-menu-row notif-menu-row");
    if SERVER {
        cmd = cmd.with_action_state();
    }
    MenuEntry::Command(cmd)
}

fn progress_toolbar_menus<const SERVER: bool>(
    upload: &Upload,
) -> (Option<Html>, Option<Html>, Option<Html>) {
    let size_menu = upload.size_menu.then(|| {
        let entries = [
            ("xsmall", "XSmall"),
            ("small", "Small"),
            ("medium", "Medium"),
            ("large", "Large"),
        ]
        .into_iter()
        .map(|(cmd, label)| {
            progress_menu_entry::<SERVER>(
                format!("progress-{cmd}"),
                label.to_owned(),
                cmd,
                upload.size == cmd,
            )
        })
        .collect();
        Menu::popup("progress-size-popup", entries)
            .with_popup_anchor("progress-size-menu")
            .with_popup_placement(MenuPopupPlacement::Dropdown)
            .with_rich_items(true)
            .with_check_side(MenuCheckSide::Left)
            .with_icons(MenuIcons::from_root("/explorer-media"))
            .with_popup_classes("kit-menu-popup kit-menu-short")
            .render_popup()
    });
    let value_menu = upload.value_menu.then(|| {
        let entries = [0_u8, 25, 75, 100]
            .into_iter()
            .map(|preset| {
                let cmd = format!("value-{preset}");
                progress_menu_entry::<SERVER>(
                    format!("progress-{cmd}"),
                    format!("{preset}%"),
                    &cmd,
                    upload.value == Some(preset),
                )
            })
            .collect();
        Menu::popup("progress-value-popup", entries)
            .with_popup_anchor("progress-value-menu")
            .with_popup_placement(MenuPopupPlacement::Dropdown)
            .with_rich_items(true)
            .with_check_side(MenuCheckSide::Left)
            .with_icons(MenuIcons::from_root("/explorer-media"))
            .with_popup_classes("kit-menu-popup kit-menu-short")
            .render_popup()
    });
    let options_menu = upload.options_menu.then(|| {
        let entries = vec![progress_menu_entry::<SERVER>(
            "progress-loading".to_owned(),
            "Loading".to_owned(),
            "loading",
            upload.loading,
        )];
        Menu::popup("progress-options-popup", entries)
            .with_popup_anchor("progress-options-menu")
            .with_popup_placement(MenuPopupPlacement::Dropdown)
            .with_rich_items(true)
            .with_check_side(MenuCheckSide::Left)
            .with_icons(MenuIcons::from_root("/explorer-media"))
            .with_popup_classes("kit-menu-popup kit-menu-short")
            .render_popup()
    });
    (size_menu, value_menu, options_menu)
}

fn progress_toolbar<const SERVER: bool>(upload: &Upload) -> Html {
    let size_label = match upload.size {
        "xsmall" => "XSmall",
        "small" => "Small",
        "large" => "Large",
        _ => "Medium",
    };
    let percent = upload.value.unwrap_or_default();
    let size_btn = sample_actions::button::<SERVER, Samples>(
        "Progress",
        "size-menu",
        format!("Size: {size_label}"),
    )
    .with_utility_classes("notif-toolbar-btn")
    .render(true);
    let value_btn = sample_actions::button::<SERVER, Samples>(
        "Progress",
        "value-menu",
        format!("Value: {percent}%"),
    )
    .with_utility_classes("notif-toolbar-btn")
    .render(true);
    let options_btn =
        sample_actions::button::<SERVER, Samples>("Progress", "options-menu", "Options")
            .with_utility_classes("notif-toolbar-btn")
            .render(true);
    let mut play_icon = Icon::new("progress-play-icon", "")
        .with_utility_classes("icon-tint kit-progress-play-icon")
        .render("/explorer-media/play.svg");
    play_icon.attributes.extend([
        ("width".into(), "12".into()),
        ("height".into(), "12".into()),
    ]);
    let play_btn = sample_actions::button::<SERVER, Samples>("Progress", "play", "Play")
        .with_utility_classes("kit-progress-play-btn")
        .render_with_content(play_icon, true);
    let sep = |id: &str| {
        Separator::new(id.to_owned(), SeparatorAxis::Vertical, false)
            .with_utility_classes("notif-toolbar-sep")
            .render(None)
    };
    let (size_menu, value_menu, options_menu) = progress_toolbar_menus::<SERVER>(upload);
    let clock_step = upload.playing.then(|| {
        let advance = sample_actions::button::<SERVER, Samples>("Progress", "step", "Advance 2%")
            .with_utility_classes("progress-step")
            .render(true);
        foundation_ui_runtime::html! {
            <Stack id="progress-clock" class="progress-interval-ms-15">{advance}</Stack>
        }
    });
    foundation_ui_runtime::html! {
        <Stack id="progress-toolbar" axis="horizontal" class="example-toolbar notif-toolbar">
            <Stack axis="horizontal" align="center" spacing="0" class="notif-toolbar-pair">
                {size_btn}
                {sep("progress-toolbar-sep-1")}
                {value_btn}
                {sep("progress-toolbar-sep-2")}
                {options_btn}
                {sep("progress-toolbar-sep-3")}
                {play_btn}
            </Stack>
            {size_menu}
            {value_menu}
            {options_menu}
            {clock_step}
        </Stack>
    }
}

fn progress_section(id: &str, heading: &'static str, caption: &'static str, body: Html) -> Html {
    foundation_ui_runtime::html! {
        <Stack class="example-block" spacing="0">
            <Text id={format!("progress-heading-{id}")} class="att-heading">{heading}</Text>
            <Text id={format!("progress-caption-{id}")} class="att-caption">{caption}</Text>
            <Stack id={format!("progress-frame-{id}")} class="att-frame" align="center">
                {body}
            </Stack>
        </Stack>
    }
}

fn progress_gallery<const SERVER: bool>(state: &State) -> Html {
    let upload = &state.progress;
    let percent = upload.value.unwrap_or_default();
    let percent_label = format!("{percent}%");
    let toolbar = progress_toolbar::<SERVER>(upload);
    let bar = if upload.loading {
        let mut sweep = Shimmer::new("progress-sweep", "");
        sweep.replay();
        let mut node = sweep.render();
        node.attributes.extend([
            ("width".into(), "100%".into()),
            ("height".into(), "8".into()),
        ]);
        node
    } else {
        sample_actions::with_class(
            upload
                .progress("progress-bar", "".into())
                .render_track("progress-bar", ProgressFormat::Linear),
            "kit-progress-track",
        )
    };
    let estimate_text = if upload.loading {
        "Calculating…"
    } else {
        "About 1 min left"
    };
    let upload_card = foundation_ui_runtime::html! {
        <Stack id="progress-upload-card" class="kit-progress-upload-card" spacing="16">
            <Stack axis="horizontal" align="center" class="kit-progress-between">
                <Text id="progress-upload" class="kit-progress-card-title">{"Uploading design-assets.zip"}</Text>
                <Text id="progress-upload-value" class="kit-progress-value">{percent_label.clone()}</Text>
            </Stack>
            <Stack class="kit-progress-bar-wrap">{bar}</Stack>
            <Stack axis="horizontal" align="center" class="kit-progress-between">
                <Text id="progress-transfer" class="kit-progress-meta">{"24.8 MB of 96 MB"}</Text>
                <Text id="progress-estimate" class="kit-progress-meta">{estimate_text}</Text>
            </Stack>
        </Stack>
    };
    let upload_section = progress_section(
        "upload",
        "Upload",
        "Pair progress with a clear label, value, and status.",
        upload_card,
    );
    let ring = if upload.loading {
        Spinner::new("progress-spinner", "Analyzing project")
            .with_color_class("kit-spinner-fg")
            .render()
    } else {
        sample_actions::with_class(
            upload
                .progress("progress-ring", "".into())
                .render_track("progress-ring", ProgressFormat::Radial),
            "kit-progress-track",
        )
    };
    let radial_overlay = (!upload.loading).then(|| {
        foundation_ui_runtime::html! {
            <Stack class="kit-progress-ring-overlay" align="center">
                <Text id="progress-radial" class="kit-progress-ring-value">{percent_label}</Text>
            </Stack>
        }
    });
    let analysis_desc = if upload.loading {
        "Preparing analysis…"
    } else {
        "Scanning components and dependencies."
    };
    let circular_card = foundation_ui_runtime::html! {
        <Stack id="progress-circular-card" axis="horizontal" align="center" spacing="20" class="kit-progress-circular-card">
            <Stack class="kit-progress-ring-box" align="center">
                {ring}
                {radial_overlay}
            </Stack>
            <Stack spacing="4" class="kit-progress-analysis-copy">
                <Text id="progress-analysis" class="kit-progress-card-title">{"Analyzing project"}</Text>
                <Text id="progress-description" class="kit-progress-desc">{analysis_desc}</Text>
            </Stack>
        </Stack>
    };
    let circular_section = progress_section(
        "circular",
        "Circular",
        "Use a compact radial indicator for focused tasks.",
        circular_card,
    );
    foundation_ui_runtime::html! {
        <Stack id="progress-gallery" class="example-block" spacing="12">
            {toolbar}
            <Stack class="example-block" spacing="36">
                {upload_section}
                {circular_section}
            </Stack>
        </Stack>
    }
}

fn render<const SERVER: bool>(
    document: &Document,
    ctx: &Ctx,
    _surface: MountSurface,
    site: Site,
    key: &'static str,
) -> Html {
    let state = &document.panel_state.overlays;
    let gallery = matches!(site, Site::Detail);
    let content = match key {
        "Alert" if gallery => return state.alerts.render::<SERVER>(),
        "Alert" => state.alerts.render::<SERVER>(),
        "AlertDialog" => state.confirmation.render::<SERVER>(),
        "HoverCard" if gallery => return hover_card_gallery::render(),
        "HoverCard" => hover_card::<SERVER>(state, ctx),
        "Notification" if gallery => return state.notification_gallery.render::<SERVER>(),
        "Notification" => notifications::<SERVER>(state, ctx),
        "Popover" if gallery => {
            return popover_examples::render::<SERVER>(&state.popover, site, ctx);
        }
        "Popover" => popover_examples::render::<SERVER>(&state.popover, site, ctx),
        "Progress" if gallery => return progress_gallery::<SERVER>(state),
        "Progress" => progress::<SERVER>(state, ctx, site),
        "Sheet" if gallery => return state.sheet.render::<SERVER>(site, ctx),
        "Sheet" => state.sheet.render::<SERVER>(site, ctx),
        "Shimmer" if gallery => return state.shimmer.render::<SERVER>(site),
        "Shimmer" => state.shimmer.render::<SERVER>(site),
        "Skeleton" if gallery => return skeleton_examples::Examples::render(site),
        "Skeleton" => skeleton_examples::Examples::render(site),
        "Spinner" if gallery => return state.spinner.render::<SERVER>(site),
        "Spinner" => state.spinner.render::<SERVER>(site),
        "Tooltip" if gallery => return tooltip_examples::render::<SERVER>(&state.tips),
        "Tooltip" => tooltip_examples::render::<SERVER>(&state.tips),
        _ => unreachable!("Render a registered overlay sample"),
    };
    let reset = control::<SERVER>(key, "reset", foundation_i18n::text!(ctx, "Reset sample"));
    foundation_ui_runtime::html! { <Stack spacing="8">{content}{reset}</Stack> }
}

pub(super) const PANELS: &[Panel] = &[
    Panel::new(
        "Alert",
        |ctx| foundation_i18n::text!(ctx, "Alert"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Communicate important status changes without interrupting the user's workflow."
            )
        },
        "",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "AlertDialog",
        |ctx| foundation_i18n::text!(ctx, "AlertDialog"),
        |ctx| foundation_i18n::text!(ctx, "Require a response before the user can continue."),
        "",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "HoverCard",
        |ctx| foundation_i18n::text!(ctx, "HoverCard"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "A hover card displays content when hovering over a trigger element, with configurable delays."
            )
        },
        "",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Notification",
        |ctx| foundation_i18n::text!(ctx, "Notification"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Show transient feedback without interrupting the current task."
            )
        },
        "",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Popover",
        |ctx| foundation_i18n::text!(ctx, "Popover"),
        |ctx| foundation_i18n::text!(ctx, "Show focused content beside a trigger."),
        "",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Progress",
        |ctx| foundation_i18n::text!(ctx, "Progress"),
        |ctx| foundation_i18n::text!(ctx, "Compare linear and radial upload status."),
        "",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Sheet",
        |ctx| foundation_i18n::text!(ctx, "Sheet"),
        |ctx| foundation_i18n::text!(ctx, "Sheet for open a popup in the edge of the window"),
        "",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Shimmer",
        |ctx| foundation_i18n::text!(ctx, "Shimmer"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Reusable, theme-aware text loading effects with composable timing and appearance."
            )
        },
        "",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Skeleton",
        |ctx| foundation_i18n::text!(ctx, "Skeleton"),
        |ctx| foundation_i18n::text!(ctx, "Use to show a placeholder while content is loading."),
        "",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Spinner",
        |ctx| foundation_i18n::text!(ctx, "Spinner"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Displays an spinner showing the completion progress of a task."
            )
        },
        "",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Tooltip",
        |ctx| foundation_i18n::text!(ctx, "Tooltip"),
        |ctx| foundation_i18n::text!(ctx, "Describe a control on hover."),
        "",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
];

fn upload_controls<const SERVER: bool>(ctx: &Ctx) -> (Html, Html) {
    let start = control::<SERVER>(
        "Progress",
        "start",
        foundation_i18n::text!(ctx, "Start upload"),
    );
    let cancel = control::<SERVER>(
        "Progress",
        "cancel",
        foundation_i18n::text!(ctx, "Cancel upload"),
    );

    (start, cancel)
}

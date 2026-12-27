//! Render the eleven Kit Notification sections and toolbar using `foundation_ui::components::overlays`.

use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::{
    components::{
        menus::{Menu, MenuCheckSide, MenuCommand, MenuEntry, MenuIcons, MenuPopupPlacement},
        navigation::{Separator, SeparatorAxis},
        overlays::{Notification, NotificationItem, NotificationKind, NotificationPlacement},
        Button,
    },
    stories::explorer::document::{input_error, with_state},
};

use super::{Site, Update};

const PLACEMENTS: [(&str, &str, NotificationPlacement); 8] = [
    ("top-left", "TopLeft", NotificationPlacement::TopLeft),
    ("top-center", "TopCenter", NotificationPlacement::TopCenter),
    ("top-right", "TopRight", NotificationPlacement::TopRight),
    ("left-center", "LeftCenter", NotificationPlacement::LeftCenter),
    ("right-center", "RightCenter", NotificationPlacement::RightCenter),
    ("bottom-left", "BottomLeft", NotificationPlacement::BottomLeft),
    ("bottom-center", "BottomCenter", NotificationPlacement::BottomCenter),
    ("bottom-right", "BottomRight", NotificationPlacement::BottomRight),
];

const MAX_ITEMS: [usize; 5] = [1, 2, 3, 5, 10];

#[derive(Debug)]
pub(super) struct Gallery {
    stack: Notification,
    placement_open: bool,
    max_open: bool,
    counter: u64,
    click_count: usize,
    close_count: usize,
    system_deliveries: Vec<(&'static str, &'static str)>,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            stack: Notification::new("notif-stack-root")
                .with_placement(NotificationPlacement::TopRight)
                .with_max_items(10),
            placement_open: false,
            max_open: false,
            counter: 0,
            click_count: 0,
            close_count: 0,
            system_deliveries: Vec::new(),
        }
    }
}

struct LocalNotice;
struct ServerNotice;

#[foundation_ui_runtime::view_defaults(name = "change_explorer_notification")]
impl RenderPlatform for LocalNotice {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerNotice {
    type State = String;
    type Input = String;
    const NAME: &'static str = "change_explorer_notification";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerNotice)
    } else {
        actions.register(LocalNotice)
    }
}

fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerNotice, String>()
    } else {
        typed_action_reference::<LocalNotice, String>()
    }
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Notification")?;
        if !matches!(event.event_name.as_str(), "tap" | "click") {
            return Err(input_error("Activate a Notification control"));
        }
        let command = event.input_value.as_str();
        if command == "Notification/custom-link" {
            if !site.owns(document, "notification-custom-link", event) {
                return Err(input_error("Activate a mounted Notification control"));
            }
            return Ok(());
        }
        let expected_id = if let Some(key) = command.strip_prefix("dismiss:") {
            if key.starts_with("notif-action-") {
                if site.owns(document, "notif-inline-retry", event) {
                    "notif-inline-retry".to_owned()
                } else if site.owns(document, &format!("{key}-expire"), event) {
                    format!("{key}-expire")
                } else {
                    format!("{key}-close")
                }
            } else if site.owns(document, &format!("{key}-expire"), event) {
                format!("{key}-expire")
            } else {
                format!("{key}-close")
            }
        } else if let Some(key) = command.strip_prefix("body:") {
            key.to_owned()
        } else if let Some(key) = command.strip_prefix("close:") {
            format!("{key}-close")
        } else if let Some(id) = command.strip_prefix("set-placement-") {
            format!("notif-menu-place-{id}")
        } else if let Some(limit) = command.strip_prefix("set-max-") {
            format!("notif-menu-max-{limit}")
        } else {
            format!("notif-{command}")
        };
        if !site.owns(document, &expected_id, event) {
            return Err(input_error("Activate a mounted Notification control"));
        }
        match document
            .panel_state
            .overlays
            .notification_gallery
            .change::<SERVER>(command)?
        {
            Update::None => Ok(()),
            Update::Replace => site.replace::<SERVER>(ctx, document, "Notification"),
            Update::Refresh(names) => site.refresh::<SERVER>(ctx, document, "Notification", names),
        }
    })?
}

impl Gallery {
    fn next_key(&mut self, prefix: &str) -> String {
        self.counter += 1;
        format!("notif-{prefix}-{}", self.counter)
    }

    fn item<const SERVER: bool>(key: String, kind: NotificationKind) -> NotificationItem {
        let close_value = format!("dismiss:{key}");
        NotificationItem::new(key, kind).with_close_action(action::<SERVER>(), close_value)
    }

    pub(super) fn change<const SERVER: bool>(
        &mut self,
        command: &str,
    ) -> Result<Update, ErrorTrace<ActionError>> {
        if let Some(update) = self.change_dynamic::<SERVER>(command)? {
            return Ok(update);
        }
        if self.change_kind_examples::<SERVER>(command)
            || self.change_interaction_examples::<SERVER>(command)
            || self.change_system_custom_examples::<SERVER>(command)
        {
            return Ok(Update::Replace);
        }
        Err(input_error("Choose a visible Notification command"))
    }

    fn change_dynamic<const SERVER: bool>(
        &mut self,
        command: &str,
    ) -> Result<Option<Update>, ErrorTrace<ActionError>> {
        if let Some(key) = command.strip_prefix("dismiss:") {
            self.stack.dismiss(key);
            return Ok(Some(Update::Replace));
        }
        if let Some(key) = command.strip_prefix("body:") {
            if key == "notif-lifecycle-card" {
                self.click_count += 1;
                self.close_count += 1;
            }
            self.stack.dismiss(key);
            return Ok(Some(Update::Replace));
        }
        if let Some(key) = command.strip_prefix("close:") {
            if key == "notif-lifecycle-card" {
                self.close_count += 1;
            }
            self.stack.dismiss(key);
            return Ok(Some(Update::Replace));
        }
        if let Some(token) = command.strip_prefix("set-placement-") {
            let (_, _, placement) = PLACEMENTS
                .into_iter()
                .find(|(id, _, _)| *id == token)
                .ok_or_else(|| input_error("Choose a notification placement"))?;
            self.stack.set_placement(placement);
            self.placement_open = false;
            return Ok(Some(Update::Replace));
        }
        if let Some(limit_str) = command.strip_prefix("set-max-") {
            let limit: usize = limit_str
                .parse()
                .map_err(|_| input_error("Choose a notification limit"))?;
            self.stack.set_max_items(limit);
            self.max_open = false;
            return Ok(Some(Update::Replace));
        }
        if let Some(token) = command.strip_prefix("override-") {
            let (_, label, placement) = PLACEMENTS
                .into_iter()
                .find(|(id, _, _)| *id == token)
                .ok_or_else(|| input_error("Choose an override placement"))?;
            let key = self.next_key("override");
            self.stack.upsert_item(
                Self::item::<SERVER>(key, NotificationKind::Info)
                    .with_title("Placement Override")
                    .with_message(format!("This notification is placed at {label}"))
                    .with_placement(placement),
            );
            return Ok(Some(Update::Replace));
        }
        Ok(None)
    }

    fn change_kind_examples<const SERVER: bool>(&mut self, command: &str) -> bool {
        match command {
            "placement-btn" => {
                self.placement_open = !self.placement_open;
                self.max_open = false;
            }
            "max-btn" => {
                self.max_open = !self.max_open;
                self.placement_open = false;
            }
            "default" => {
                let key = self.next_key("default");
                self.stack.upsert_item(
                    Self::item::<SERVER>(key, NotificationKind::Plain)
                        .with_message("This is a notification."),
                );
            }
            "type-info" => {
                let key = self.next_key("info");
                self.stack.upsert_item(
                    Self::item::<SERVER>(key, NotificationKind::Info)
                        .with_message("You have been saved file successfully."),
                );
            }
            "type-success" => {
                let key = self.next_key("success");
                self.stack.upsert_item(
                    Self::item::<SERVER>(key, NotificationKind::Success)
                        .with_message("We have received your payment successfully."),
                );
            }
            "type-warning" => {
                let key = self.next_key("warning");
                self.stack.upsert_item(
                    Self::item::<SERVER>(key, NotificationKind::Warning)
                        .with_message("The network is not stable, please check your connection."),
                );
            }
            "type-error" => {
                let key = self.next_key("error");
                self.stack.upsert_item(
                    Self::item::<SERVER>(key, NotificationKind::Error)
                        .with_message("There have some error occurred. Please try again later."),
                );
            }
            "titled-info" => {
                let key = self.next_key("t-info");
                self.stack.upsert_item(
                    Self::item::<SERVER>(key, NotificationKind::Info)
                        .with_title("All changes saved")
                        .with_message("Your changes have been saved to the cloud and will sync across all of your devices."),
                );
            }
            "titled-success" => {
                let key = self.next_key("t-success");
                self.stack.upsert_item(
                    Self::item::<SERVER>(key, NotificationKind::Success)
                        .with_title("Payment received")
                        .with_message("Your payment of $99.00 was processed and a receipt has been emailed to you."),
                );
            }
            "titled-warning" => {
                let key = self.next_key("t-warning");
                self.stack.upsert_item(
                    Self::item::<SERVER>(key, NotificationKind::Warning)
                        .with_title("Connection unstable")
                        .with_message("Your network connection is unstable. Some changes may take longer to save."),
                );
            }
            "titled-error" => {
                let key = self.next_key("t-error");
                self.stack.upsert_item(
                    Self::item::<SERVER>(key, NotificationKind::Error)
                        .with_title("Request failed")
                        .with_message("We couldn't reach the server. Check your internet connection and try again."),
                );
            }
            _ => return false,
        }
        true
    }

    fn change_interaction_examples<const SERVER: bool>(&mut self, command: &str) -> bool {
        match command {
            "unique" => {
                let key = String::from("notif-unique-card");
                self.stack.replace_by_kind(
                    Self::item::<SERVER>(key, NotificationKind::Info)
                        .with_message("This is a unique notification."),
                );
            }
            "keyed-a" => {
                let key = String::from("notif-key-a");
                self.stack.upsert_item(
                    Self::item::<SERVER>(key, NotificationKind::Info)
                        .with_explicit_key(true)
                        .with_message("This is A unique notification."),
                );
            }
            "keyed-b" => {
                let key = String::from("notif-key-b");
                self.stack.upsert_item(
                    Self::item::<SERVER>(key, NotificationKind::Info)
                        .with_explicit_key(true)
                        .with_message("This is B unique notification."),
                );
            }
            "action" => {
                let key = self.next_key("action");
                let mut retry = Button::new("notif-inline-retry", "Retry", action::<SERVER>())
                    .with_value(format!("dismiss:{key}"));
                if SERVER {
                    retry = retry.with_action_state();
                }
                self.stack.upsert_item(
                    Self::item::<SERVER>(key, NotificationKind::Plain)
                        .with_title("Uh oh! Something went wrong.")
                        .with_message("There was a problem with your request.")
                        .with_action(retry),
                );
            }
            "lifecycle" => {
                let key = String::from("notif-lifecycle-card");
                let act = action::<SERVER>();
                let body_val = format!("body:{key}");
                let close_val = format!("close:{key}");
                self.stack.upsert_item(
                    NotificationItem::new(key, NotificationKind::Info)
                        .with_title("on_click vs on_close")
                        .with_message("Click the body to fire on_click; click the X to close. Watch the console.")
                        .with_auto_dismiss_ms(None)
                        .with_click_action(act.clone(), body_val)
                        .with_close_action(act, close_val),
                );
            }
            _ => return false,
        }
        true
    }

    fn change_system_custom_examples<const SERVER: bool>(&mut self, command: &str) -> bool {
        match command {
            "sys-only" => {
                self.system_deliveries.push((
                    "Build finished",
                    "Delivered straight to the notification center.",
                ));
            }
            "sys-both" => {
                self.system_deliveries.push((
                    "Build finished",
                    "Shown as a toast and in the notification center.",
                ));
                let key = self.next_key("sys-both");
                self.stack.upsert_item(
                    Self::item::<SERVER>(key, NotificationKind::Info)
                        .with_title("Build finished")
                        .with_message("Shown as a toast and in the notification center.")
                        .with_auto_dismiss_ms(None),
                );
            }
            "custom" => {
                let key = self.next_key("custom");
                let mut link = Button::new("notification-custom-link", "Click here", action::<SERVER>())
                    .with_utility_classes("hc-api-link")
                    .as_link("Notification/custom-link");
                if SERVER {
                    link = link.with_action_state();
                }
                let link = link.render(true);
                let content = foundation_ui_runtime::html! {
                    <Stack id="notif-custom-content" spacing="4">
                        <Text id="notif-custom-intro" class="hc-plain-text">{"This is a custom notification."}</Text>
                        <Text id="notif-custom-item-1" class="hc-card-body">{"• List item 1"}</Text>
                        <Text id="notif-custom-item-2" class="hc-card-body">{"• List item 2"}</Text>
                        <Stack axis="horizontal" align="center" spacing="4">
                            <Text class="hc-card-body">{"•"}</Text>
                            {link}
                        </Stack>
                    </Stack>
                };
                self.stack.upsert_item(
                    Self::item::<SERVER>(key, NotificationKind::Plain)
                        .with_custom_content(content),
                );
            }
            "manual-show" => {
                let key = self.next_key("manual");
                self.stack.upsert_item(
                    Self::item::<SERVER>(key, NotificationKind::Plain)
                        .with_message("You can close this notification by clicking the Close button.")
                        .with_manual(true),
                );
            }
            "manual-dismiss-all" => {
                self.stack.dismiss_manual();
            }
            _ => return false,
        }
        true
    }

    pub(super) fn render<const SERVER: bool>(&self) -> Html {
        let toolbar = self.render_toolbar::<SERVER>();
        let sections = render_sections::<SERVER>();
        let stacks = self.stack.render_stacks();
        let system_requests: Vec<Html> = self
            .system_deliveries
            .iter()
            .enumerate()
            .map(|(index, (title, body))| {
                foundation_ui_runtime::html! {
                    <Stack
                        id={format!("notif-system-delivery-{}", index + 1)}
                        class="system-notification-request"
                        hidden="true"
                    >
                        <Text class="system-notification-title" hidden="true">{*title}</Text>
                        <Text class="system-notification-body" hidden="true">{*body}</Text>
                    </Stack>
                }
            })
            .collect();
        foundation_ui_runtime::html! {
            <Stack id="notification-gallery" class="example-block" spacing="12">
                {toolbar}
                <Stack class="example-block" spacing="36">
                    {sections}
                </Stack>
                {stacks}
                {system_requests}
            </Stack>
        }
    }

    fn render_toolbar<const SERVER: bool>(&self) -> Html {
        let current_placement = PLACEMENTS
            .into_iter()
            .find(|(_, _, p)| *p == self.stack.placement())
            .map_or("TopRight", |(_, label, _)| label);
        let placement_label = format!("Placement: {current_placement}");
        let max_label = format!("Max items: {}", self.stack.max_items());

        let placement_btn = cmd_btn::<SERVER>("placement-btn", &placement_label, "notif-toolbar-btn");
        let max_btn = cmd_btn::<SERVER>("max-btn", &max_label, "notif-toolbar-btn");

        let placement_menu = self.placement_open.then(|| {
            let entries = PLACEMENTS
                .map(|(id, label, placement)| {
                    let mut cmd = MenuCommand::new(
                        format!("notif-menu-place-{id}"),
                        label,
                        action::<SERVER>(),
                        format!("set-placement-{id}"),
                    )
                    .with_checked(self.stack.placement() == placement)
                    .with_utility_classes("kit-menu-row notif-menu-row");
                    if SERVER {
                        cmd = cmd.with_action_state();
                    }
                    MenuEntry::Command(cmd)
                })
                .to_vec();
            Menu::popup("notif-placement-menu", entries)
                .with_popup_anchor("notif-placement-btn")
                .with_popup_placement(MenuPopupPlacement::Dropdown)
                .with_rich_items(true)
                .with_check_side(MenuCheckSide::Left)
                .with_icons(MenuIcons::from_root("/explorer-media"))
                .with_popup_classes("kit-menu-popup kit-menu-short")
                .render_popup()
        });

        let max_menu = self.max_open.then(|| {
            let entries = MAX_ITEMS
                .map(|limit| {
                    let mut cmd = MenuCommand::new(
                        format!("notif-menu-max-{limit}"),
                        limit.to_string(),
                        action::<SERVER>(),
                        format!("set-max-{limit}"),
                    )
                    .with_checked(self.stack.max_items() == limit)
                    .with_utility_classes("kit-menu-row notif-menu-row");
                    if SERVER {
                        cmd = cmd.with_action_state();
                    }
                    MenuEntry::Command(cmd)
                })
                .to_vec();
            Menu::popup("notif-max-menu", entries)
                .with_popup_anchor("notif-max-btn")
                .with_popup_placement(MenuPopupPlacement::Dropdown)
                .with_rich_items(true)
                .with_check_side(MenuCheckSide::Left)
                .with_icons(MenuIcons::from_root("/explorer-media"))
                .with_popup_classes("kit-menu-popup kit-menu-list")
                .render_popup()
        });

        let sep = Separator::new("notif-toolbar-sep", SeparatorAxis::Vertical, false)
            .with_utility_classes("notif-toolbar-sep")
            .render(None);

        foundation_ui_runtime::html! {
            <Stack id="notif-toolbar" axis="horizontal" class="example-toolbar notif-toolbar">
                <Stack axis="horizontal" align="center" spacing="0" class="notif-toolbar-pair">
                    {placement_btn}
                    {sep}
                    {max_btn}
                </Stack>
                {placement_menu}
                {max_menu}
            </Stack>
        }
    }

}

fn render_sections<const SERVER: bool>() -> Vec<Html> {
    let type_buttons = |prefix: &'static str| {
        foundation_ui_runtime::html! {
            <Stack axis="horizontal" align="center" spacing="16">
                {cmd_btn::<SERVER>(&format!("{prefix}-info"), "Info", "notif-type-info")}
                {cmd_btn::<SERVER>(&format!("{prefix}-success"), "Success", "notif-type-success")}
                {cmd_btn::<SERVER>(&format!("{prefix}-warning"), "Warning", "notif-type-warning")}
                {cmd_btn::<SERVER>(&format!("{prefix}-error"), "Error", "notif-type-error")}
            </Stack>
        }
    };
    let keyed_body = foundation_ui_runtime::html! {
        <Stack axis="horizontal" align="center" spacing="12">
            {outline_btn::<SERVER>("keyed-a", "A Notification")}
            {outline_btn::<SERVER>("keyed-b", "B Notification")}
        </Stack>
    };
    let mut items = vec![
        section(
            1,
            "Default",
            "Show a short message.",
            outline_btn::<SERVER>("default", "Show Notification"),
        ),
        section(
            2,
            "Types",
            "Use semantic treatments for common outcomes.",
            type_buttons("type"),
        ),
        section(
            3,
            "Title and description",
            "Pair a concise title with supporting detail.",
            type_buttons("titled"),
        ),
        section(
            4,
            "Unique",
            "Replace duplicate notifications by type.",
            outline_btn::<SERVER>("unique", "Unique Notification"),
        ),
        section(
            5,
            "Keyed",
            "Keep separate unique notifications with keys.",
            keyed_body,
        ),
        section(
            6,
            "Action",
            "Add an inline action to the notification.",
            outline_btn::<SERVER>("action", "Notification with Title"),
        ),
        section(
            7,
            "Lifecycle",
            "Handle body clicks and close events independently.",
            outline_btn::<SERVER>("lifecycle", "Click vs Close"),
        ),
    ];
    items.extend(render_lower_sections::<SERVER>());
    items
}

fn render_lower_sections<const SERVER: bool>() -> Vec<Html> {
    let overrides: Vec<Html> = PLACEMENTS
        .into_iter()
        .map(|(id, label, _)| outline_btn::<SERVER>(&format!("override-{id}"), label))
        .collect();
    let overrides_body = foundation_ui_runtime::html! {
        <Stack axis="horizontal" align="center" spacing="16" class="notif-wrap">{overrides}</Stack>
    };
    let system_body = foundation_ui_runtime::html! {
        <Stack axis="horizontal" align="center" spacing="16">
            {outline_btn::<SERVER>("sys-only", "System only")}
            {outline_btn::<SERVER>("sys-both", "In-app and system")}
        </Stack>
    };
    let manual_body = foundation_ui_runtime::html! {
        <Stack axis="horizontal" align="center" spacing="16">
            {outline_btn::<SERVER>("manual-show", "Show")}
            {outline_btn::<SERVER>("manual-dismiss-all", "Dismiss All")}
        </Stack>
    };
    vec![
        section(
            8,
            "Placement per notification",
            "Override the global placement for a single notification.",
            overrides_body,
        ),
        section(
            9,
            "System notification",
            "Deliver to the OS notification center; click the system notification to refocus the app. macOS shows them only when running from a bundled .app; Windows requires cx.set_app_identity().",
            system_body,
        ),
        section(
            10,
            "Custom content",
            "Render application-owned notification content.",
            outline_btn::<SERVER>("custom", "Show Custom Notification"),
        ),
        section(
            11,
            "Manual close",
            "Keep a notification visible until it is dismissed.",
            manual_body,
        ),
    ]
}

fn section(index: usize, heading: &'static str, caption: &'static str, body: Html) -> Html {
    foundation_ui_runtime::html! {
        <Stack class="example-block" spacing="0">
            <Text id={format!("notif-heading-{index}")} class="att-heading">{heading}</Text>
            <Text id={format!("notif-caption-{index}")} class="att-caption">{caption}</Text>
            <Stack id={format!("notif-frame-{index}")} class="att-frame" align="center">
                {body}
            </Stack>
        </Stack>
    }
}

fn cmd_btn<const SERVER: bool>(command: &str, label: &str, class: &'static str) -> Html {
    let mut btn = Button::new(format!("notif-{command}"), label.to_owned(), action::<SERVER>())
        .with_value(command.to_owned())
        .with_utility_classes(class);
    if SERVER {
        btn = btn.with_action_state();
    }
    btn.render(true)
}

fn outline_btn<const SERVER: bool>(command: &str, label: &str) -> Html {
    cmd_btn::<SERVER>(command, label, "notif-outline-btn")
}

//! Show dismissal, local feedback, and optional loading motion.

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui::components::overlays::{
    Alert, AlertDialog, CloseReason, HoverCard, Notification, Popover, Progress, ProgressFormat,
    Severity, Sheet, SheetEdge, Shimmer, Skeleton, Spinner, Tooltip,
};
use foundation_ui_runtime::{
    action::{ActionError, ActionRegistry, RegistrationError},
    view::template_types::{Html, HtmlText},
};
use foundation_ui_wire::MountSurface;

use crate::document::{input_error, Document};

use super::{
    sample_actions::{self, Family, Update},
    Category, Panel, Site,
};

#[derive(Debug, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The controls store independent sample choices"
)]
pub(super) struct State {
    warning_dismissed: bool,
    confirmation: bool,
    hover_open: bool,
    notice_one: bool,
    notice_two: bool,
    popover: popover_examples::Examples,
    progress: Upload,
    sheet_open: bool,
    shimmer_running: bool,
    reduced_motion: bool,
    skeleton_ready: bool,
    spinner_active: bool,
    tooltip_removed: bool,
}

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
            ("Alert", "warning-dismiss") => state.warning_dismissed = true,
            ("Alert", "reset") => state.warning_dismissed = false,
            ("AlertDialog", "open") => state.confirmation = true,
            ("AlertDialog", "confirm") => return Ok(Update::Refresh(&["alert-dialog-modal"])),
            ("AlertDialog", "cancel" | "reset") => state.confirmation = false,
            ("HoverCard", "toggle") => state.hover_open = !state.hover_open,
            ("HoverCard", "reset") => state.hover_open = false,
            ("Notification", "first") if state.notice_one => {
                return Ok(Update::Refresh(&["notification-task-one"]))
            }
            ("Notification", "second") if state.notice_two => {
                return Ok(Update::Refresh(&["notification-task-two"]))
            }
            ("Notification", "first") => state.notice_one = true,
            ("Notification", "second") => state.notice_two = true,
            ("Notification", "reset") => {
                state.notice_one = false;
                state.notice_two = false;
            }
            ("Popover", "reset") => state.popover = popover_examples::Examples::default(),
            ("Progress", command) => state.progress.change(command)?,
            ("Sheet", "open-end") => state.sheet_open = true,
            ("Sheet", "close" | "reset") => state.sheet_open = false,
            ("Shimmer", "replay") if !state.reduced_motion => state.shimmer_running = true,
            ("Shimmer", "motion") => {
                state.reduced_motion = !state.reduced_motion;
                state.shimmer_running = false;
            }
            ("Shimmer", "reset") => {
                state.reduced_motion = false;
                state.shimmer_running = false;
            }
            ("Skeleton", "load") => state.skeleton_ready = true,
            ("Skeleton", "reset") => state.skeleton_ready = false,
            ("Spinner", "start") => state.spinner_active = true,
            ("Spinner", "finish" | "reset") => state.spinner_active = false,
            ("Tooltip", "remove") => state.tooltip_removed = true,
            ("Tooltip", "reset") => state.tooltip_removed = false,
            _ => return Err(input_error("Choose a named overlay command")),
        }
        Ok(Update::Replace)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    popover_examples::register::<SERVER>(actions)?;
    sample_actions::register::<SERVER, Samples>(actions)
}

fn control<const SERVER: bool>(key: &str, command: &str, label: impl Into<HtmlText>) -> Html {
    sample_actions::button::<SERVER, Samples>(key, command, label).render(true)
}

fn cancel<const SERVER: bool>(key: &str, command: &str, label: impl Into<HtmlText>) -> Html {
    let mut button = Html::view_element(
        "CancelButton",
        vec![
            ("id".into(), sample_actions::name(key, command).into()),
            ("value".into(), sample_actions::value(key, command).into()),
            (
                "ewe:on:tap".into(),
                sample_actions::action::<SERVER, Samples>().into(),
            ),
        ],
        SERVER,
    );
    let mut text = Html::new();
    text.text = Some(label.into());
    button.children.push(text);
    button
}

fn alert<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let warning = (!state.warning_dismissed).then(|| {
        let mut alert = Alert::new(
            "alert-warning",
            Severity::Warning,
            foundation_i18n::text!(ctx, "Save your draft before closing this example."),
        )
        .with_dismiss(
            foundation_i18n::text!(ctx, "Dismiss warning"),
            sample_actions::action::<SERVER, Samples>(),
        )
        .render();
        if let Some(button) = alert.children.last_mut() {
            button.attributes.push((
                "value".into(),
                sample_actions::value("Alert", "warning-dismiss").into(),
            ));
        }
        alert
    });
    foundation_ui_runtime::html! { <Stack>{warning}</Stack> }
}

fn confirmation<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let opener = control::<SERVER>(
        "AlertDialog",
        "open",
        foundation_i18n::text!(ctx, "Open confirmation"),
    );
    let modal = state
        .confirmation
        .then(|| {
            let mut dialog = AlertDialog::new(
                "alert-dialog-modal",
                foundation_i18n::text!(ctx, "Remove sample file?"),
            );
            dialog.open();
            let _ = dialog.close(CloseReason::Confirm, |_| false);
            let confirm = control::<SERVER>(
                "AlertDialog",
                "confirm",
                foundation_i18n::text!(ctx, "Remove"),
            );
            let cancel = cancel::<SERVER>(
                "AlertDialog",
                "cancel",
                foundation_i18n::text!(ctx, "Keep file"),
            );
            dialog.render(foundation_ui_runtime::html! {
                <Stack spacing="8">
                    <SheetTitle>Remove sample file?</SheetTitle>
                    <Text>This sample protects the file from removal.</Text>
                    {confirm}{cancel}
                </Stack>
            })
        })
        .flatten();
    foundation_ui_runtime::html! { <Stack>{opener}{modal}</Stack> }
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
    use super::{input_error, sample_actions::with_class, Ctx, Html, HtmlText, Popover, Site};
    use crate::document::with_state;
    use foundation_ui::{
        components::{
            collections::Scrollbar, fields::FOCUS_ON_UPDATE_CLASS, Button, Checkbox, TextInput,
        },
        shared::ui_base::CheckState,
    };
    use foundation_ui_runtime::{
        action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
        view::{typed_action_reference, RenderPlatform},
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

    const EDGES: [(&str, &str, &str); 8] = [
        ("popover-TopLeft", "TopLeft", "popup-top-left"),
        ("popover-TopCenter", "TopCenter", "popup-top-center"),
        ("popover-TopRight", "TopRight", "popup-top-right"),
        ("popover-LeftCenter", "LeftCenter", "popup-left-center"),
        ("popover-RightCenter", "RightCenter", "popup-right-center"),
        ("popover-BottomLeft", "BottomLeft", "popup-bottom-left"),
        (
            "popover-BottomCenter",
            "BottomCenter",
            "popup-bottom-center",
        ),
        ("popover-BottomRight", "BottomRight", "popup-bottom-right"),
    ];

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
                "change" | "submit" if active == Some("popover-edit") && owns("popover-input") => {
                    document
                        .panel_state
                        .overlays
                        .popover
                        .draft
                        .clone_from(&event.input_value);
                    return Ok(());
                }
                "change" | "submit" if active == Some("popover-list") && owns("popover-search") => {
                    if event.event_name == "submit" {
                        document.panel_state.overlays.popover.close(site);
                    } else {
                        document
                            .panel_state
                            .overlays
                            .popover
                            .query
                            .clone_from(&event.input_value);
                        return crate::catalog::replace_sample_target::<SERVER>(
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
                "tap" if value == "popover-right" && owns(value) => return Ok(()),
                "tap"
                    if value == "loaded:popover-submenu"
                        && owns("popover-submenu")
                        && state.menu == Menu::Loading =>
                {
                    document.panel_state.overlays.popover.menu = Menu::Loaded;
                }
                "tap" => {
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
        let label = foundation_i18n::text!(ctx, "Close");
        let mut node = Html::view_element(
            "CancelButton",
            vec![
                ("id".into(), "popover-close".into()),
                ("value".into(), "popover-close".into()),
                ("a11y_label".into(), label.clone().into()),
                ("ewe:on:tap".into(), action::<SERVER>().into()),
            ],
            SERVER,
        );
        let mut text = Html::new();
        text.text = Some(label.into());
        node.children.push(text);
        node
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

    fn menu<const SERVER: bool>(state: &Examples, ctx: &Ctx) -> Html {
        let copy = button::<SERVER>("popover-copy", foundation_i18n::text!(ctx, "Copy"));
        let submenu = with_class(
            button::<SERVER>(
                "popover-submenu",
                foundation_i18n::text!(ctx, "Async Submenu"),
            ),
            "popup-load-trigger",
        );
        let mut entries = foundation_ui_runtime::html! {<Stack spacing="4">{copy}<Stack height="1" class="tree-file-divider"/>{submenu}</Stack>};
        match state.menu {
            Menu::Closed => (),
            Menu::Loading => entries
                .children
                .push(foundation_ui_runtime::html! {<Text id="popover-loading">Loading...</Text>}),
            Menu::Loaded => entries.children.extend((1..=3).map(|index| {
                button::<SERVER>(
                    &format!("popover-loaded-{index}"),
                    foundation_i18n::text!(ctx, "Loaded Item {index}", index = index),
                )
            })),
        }
        entries
    }

    fn popover_body<const SERVER: bool>(state: &Examples, ctx: &Ctx, trigger: &str) -> Html {
        match trigger {
            "popover-default" => {
                foundation_ui_runtime::html! {<Text>This popover is open by default when first rendered.</Text>}
            }
            "popover-open" => {
                let greeting = foundation_i18n::text!(ctx, "Hello, this is a Popover.");
                let description = foundation_i18n::text!(
                    ctx,
                    "You can put any content here, including text, buttons, forms, and more."
                );
                foundation_ui_runtime::html! {
                    <Stack spacing="6">
                        <Text id="popover-greeting">{greeting}</Text>
                        <Stack id="popover-divider" height="1" class="tree-file-divider"/>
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
                    "explorer-share-primary",
                );
                foundation_ui_runtime::html! {<Stack spacing="6"><Text>This is a form container.</Text><Text>Click submit to dismiss the popover.</Text>{input}{submit}</Stack>}
            }
            "popover-list" => list::<SERVER>(state, ctx),
            "popover-right" => {
                let dismiss = with_class(
                    button::<SERVER>("popover-dismiss", foundation_i18n::text!(ctx, "Dismiss")),
                    "explorer-share-primary",
                );
                let greeting =
                    foundation_i18n::text!(ctx, "Hello, this is a Popover on the Bottom Right.");
                foundation_ui_runtime::html! {
                    <Stack spacing="6"><Text id="popover-greeting">{greeting}</Text>{dismiss}</Stack>
                }
            }
            "popover-style" => {
                foundation_ui_runtime::html! {<Text>A styled Popover with custom background and text color.</Text>}
            }
            "popover-async" => menu::<SERVER>(state, ctx),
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
        let mut popup = Popover::new("popover-form", foundation_i18n::text!(ctx, "Popover"))
            .with_anchor(trigger.to_owned());
        popup.open();
        let body = popover_body::<SERVER>(state, ctx, trigger);
        let edge = EDGES.iter().find(|(id, _, _)| *id == trigger);
        let tip = edge.filter(|_| state.arrow).map(|(_, _, class)| {
            let symbol = match *class {
                "popup-left-center" => "◀",
                "popup-right-center" => "▶",
                class if class.starts_with("popup-bottom") => "▼",
                _ => "▲",
            };
            let arrow = foundation_ui_runtime::html! {
                <Stack id="popover-tip" class="popup-tip"><Text>{symbol}</Text></Stack>
            };
            with_class(arrow, class)
        });
        let close = if matches!(trigger, "popover-edit" | "popover-list") {
            close::<SERVER>(ctx)
        } else {
            let close = with_class(close::<SERVER>(ctx), FOCUS_ON_UPDATE_CLASS);
            if trigger == "popover-default" {
                with_class(close, "popup-initial-focus")
            } else {
                close
            }
        };
        let width = match trigger {
            "popover-open" => "382",
            "popover-free" | "popover-bounded" => "194",
            "popover-list" => "238",
            _ if edge.is_some() => "128",
            _ => "270",
        };
        let content = foundation_ui_runtime::html! {<Stack id="popover-content" width={width} spacing="6">{tip}{body}{close}</Stack>};
        let popup = popup.render(content)?;
        Some(match trigger {
            "popover-bounded" => with_class(popup, "popup-top-right popup-bounded"),
            "popover-free" => with_class(popup, "popup-top-right"),
            "popover-style" => with_class(popup, "popup-primary"),
            "popover-async" if state.menu == Menu::Loading => {
                with_class(popup, "popup-loading popup-delay-ms-1000")
            }
            _ => {
                if let Some((_, _, class)) = edge {
                    with_class(popup, class)
                } else {
                    popup
                }
            }
        })
    }
    pub(super) fn render<const SERVER: bool>(state: &Examples, site: Site, ctx: &Ctx) -> Html {
        let trigger = |name: &str, label: HtmlText| {
            let button = with_class(button::<SERVER>(name, label), "explorer-share-secondary");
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
        );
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
        let result = match state.result {
            None => std::borrow::Cow::Borrowed(""),
            Some(Feedback::Copied) => foundation_i18n::text!(ctx, "You have clicked copy"),
            Some(Feedback::Dismissed) => {
                foundation_i18n::text!(ctx, "You have clicked dismiss via DismissEvent.")
            }
            Some(Feedback::Info(index)) => {
                foundation_i18n::text!(ctx, "You have clicked info: {index}", index = index)
            }
        };
        foundation_ui_runtime::html! {
            <Stack align="start" spacing="8">
                <Stack axis="horizontal" spacing="8">{opener}{default}{edit}{list}</Stack>
                <Stack axis="horizontal" spacing="8">{right}{style}{menu}</Stack>
                <Text id="popover-result" class="live-region-polite">{result}</Text>
                <Stack axis="horizontal" spacing="12">
                    <Stack id="popover-free-pane" class="static-table-bordered" width="222" height="160" align="start" spacing="6">
                        <Text>Without</Text>{free}
                    </Stack>
                    <Stack id="popover-bounded-pane" class="static-table-bordered popup-boundary" width="222" height="160" align="start" spacing="6">
                        <Text>With boundary</Text>{bounded}
                    </Stack>
                </Stack>
                {arrow}
                <Stack axis="horizontal" spacing="10">{tl}{tc}{tr}</Stack>
                <Stack axis="horizontal" spacing="10">{lc}<Stack width="112"/>{rc}</Stack>
                <Stack axis="horizontal" spacing="10">{bl}{bc}{br}</Stack>
                {popup}
            </Stack>
        }
    }
}
#[derive(Debug)]
struct Upload {
    value: Option<u8>,
    size: &'static str,
    loading: bool,
    playing: bool,
    cancelled: bool,
}

impl Default for Upload {
    fn default() -> Self {
        Self {
            value: Some(25),
            size: "medium",
            loading: false,
            playing: false,
            cancelled: false,
        }
    }
}

impl Upload {
    fn change(&mut self, command: &str) -> Result<(), ErrorTrace<ActionError>> {
        match command {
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
        Ok(())
    }

    fn display(&self, name: &'static str, label: HtmlText, format: ProgressFormat) -> Html {
        let mut progress = Progress::new(name, label);
        if self.cancelled {
            progress.cancel();
        } else if let Some(value) = self.value.filter(|_| !self.loading) {
            progress = progress.with_value(u64::from(value), 100);
        }
        progress.render(format)
    }
}

fn progress_track(percent: u8, circular: bool) -> Html {
    use foundation_ui_wire::drawing::{Drawing, DrawingCommand, DrawingFit, DrawingMark};
    let mark = |name: &str, color, value: u8| {
        let fraction = f32::from(value) / 100.;
        let commands = if circular {
            (0_u8..=64)
                .map(|step| {
                    let angle = std::f32::consts::TAU * fraction * f32::from(step) / 64.
                        - std::f32::consts::FRAC_PI_2;
                    let point = [0.5 + 0.46 * angle.cos(), 0.5 + 0.46 * angle.sin()];
                    if step == 0 {
                        DrawingCommand::Move(point)
                    } else {
                        DrawingCommand::Line(point)
                    }
                })
                .collect()
        } else {
            vec![
                DrawingCommand::Move([0., 0.5]),
                DrawingCommand::Line([fraction, 0.5]),
            ]
        };
        DrawingMark {
            name: name.into(),
            color,
            stroke_width: if circular { 0.0625 } else { 1. },
            commands,
        }
    };
    let mut marks = vec![mark("track", 0xA5B3_C4FF, 100)];
    if percent > 0 {
        marks.push(mark("fill", 0x426E_CEFF, percent));
    }
    let drawing = Drawing {
        fit: DrawingFit::Stretch,
        marks,
    };
    let (name, width, height) = if circular {
        // The story applies size_20 after the toolbar size.
        ("progress-ring", "80", "80")
    } else {
        ("progress-bar", "100%", "8")
    };
    Html::view_element(
        "DrawingSurface",
        vec![
            ("id".into(), name.into()),
            ("class".into(), "icon".into()),
            ("width".into(), width.into()),
            ("height".into(), height.into()),
            ("drawing".into(), drawing.to_attribute().into()),
        ],
        false,
    )
}

fn progress<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let upload = &state.progress;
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
        sweep.replay();
        sweep.render()
    } else {
        progress_track(measured.unwrap_or_default(), false)
    };
    let ring = if upload.loading {
        Spinner::new("progress-spinner", "Analyzing project").render()
    } else {
        progress_track(measured.unwrap_or_default(), true)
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

fn sheet<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let opener = control::<SERVER>(
        "Sheet",
        "open-end",
        foundation_i18n::text!(ctx, "Open end sheet"),
    );
    let panel = state.sheet_open.then(|| {
        let mut sheet = Sheet::new("sheet-end-panel", foundation_i18n::text!(ctx, "File options"), SheetEdge::End);
        sheet.open();
        let close = cancel::<SERVER>("Sheet", "close", foundation_i18n::text!(ctx, "Close sheet"));
        sheet.render(foundation_ui_runtime::html! {
            <Stack width="180" spacing="8"><SheetTitle>File options</SheetTitle><Text>Project brief</Text>{close}</Stack>
        })
    }).flatten();
    foundation_ui_runtime::html! { <Stack>{opener}{panel}</Stack> }
}

fn shimmer<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let mut shimmer = Shimmer::new(
        "shimmer-text",
        foundation_i18n::text!(ctx, "Loading file information"),
    );
    shimmer.set_reduced_motion(state.reduced_motion);
    if state.shimmer_running {
        shimmer.replay();
    }
    let sample = shimmer.render();
    let replay = sample_actions::button::<SERVER, Samples>(
        "Shimmer",
        "replay",
        foundation_i18n::text!(ctx, "Replay sweep"),
    )
    .render(!state.reduced_motion);
    let motion = control::<SERVER>(
        "Shimmer",
        "motion",
        foundation_i18n::text!(ctx, "Toggle reduced motion"),
    );
    foundation_ui_runtime::html! { <Stack>{sample}{replay}{motion}</Stack> }
}

fn skeleton<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let content = state.skeleton_ready.then(|| {
        foundation_ui_runtime::html! {
            <Text id="skeleton-loaded-name">{"Morgan Lee"}</Text>
        }
    });
    let sample = Skeleton::new(
        "skeleton-slot",
        foundation_i18n::text!(ctx, "Loading profile"),
    )
    .render(content);
    let load = control::<SERVER>(
        "Skeleton",
        "load",
        foundation_i18n::text!(ctx, "Load profile"),
    );
    foundation_ui_runtime::html! { <Stack>{sample}{load}</Stack> }
}

fn spinner<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let sample = state.spinner_active.then(|| {
        Spinner::new(
            "spinner-status",
            foundation_i18n::text!(ctx, "Checking sample file"),
        )
        .compact()
        .render()
    });
    let start = control::<SERVER>(
        "Spinner",
        "start",
        foundation_i18n::text!(ctx, "Start check"),
    );
    let finish = control::<SERVER>(
        "Spinner",
        "finish",
        foundation_i18n::text!(ctx, "Finish check"),
    );
    foundation_ui_runtime::html! { <Stack>{sample}{start}{finish}</Stack> }
}

fn tooltip<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let trigger = (!state.tooltip_removed).then(|| {
        control::<SERVER>(
            "Tooltip",
            "remove",
            foundation_i18n::text!(ctx, "Remove the shortcut target"),
        )
    });
    let hint = Tooltip::new(
        "tooltip-shortcut",
        foundation_i18n::text!(ctx, "Press Enter to remove this target."),
    )
    .with_desktop_trigger()
    .render(trigger);
    foundation_ui_runtime::html! { <Stack>{hint}</Stack> }
}

fn render<const SERVER: bool>(
    document: &Document,
    ctx: &Ctx,
    _: MountSurface,
    site: Site,
    key: &'static str,
) -> Html {
    let state = &document.panel_state.overlays;
    let content = match key {
        "Alert" => alert::<SERVER>(state, ctx),
        "AlertDialog" => confirmation::<SERVER>(state, ctx),
        "HoverCard" => hover_card::<SERVER>(state, ctx),
        "Notification" => notifications::<SERVER>(state, ctx),
        "Popover" => popover_examples::render::<SERVER>(&state.popover, site, ctx),
        "Progress" => progress::<SERVER>(state, ctx),
        "Sheet" => sheet::<SERVER>(state, ctx),
        "Shimmer" => shimmer::<SERVER>(state, ctx),
        "Skeleton" => skeleton::<SERVER>(state, ctx),
        "Spinner" => spinner::<SERVER>(state, ctx),
        "Tooltip" => tooltip::<SERVER>(state, ctx),
        _ => unreachable!("Render a registered overlay sample"),
    };
    let reset = control::<SERVER>(key, "reset", foundation_i18n::text!(ctx, "Reset sample"));
    foundation_ui_runtime::html! { <Stack spacing="8">{content}{reset}</Stack> }
}

pub(super) const PANELS: &[Panel] = &[
    Panel::new(
        "Alert",
        |ctx| foundation_i18n::text!(ctx, "Alert"),
        |ctx| foundation_i18n::text!(ctx, "Dismiss a warning while keeping your work."),
        "interrupt-draft",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "AlertDialog",
        |ctx| foundation_i18n::text!(ctx, "AlertDialog"),
        |ctx| foundation_i18n::text!(ctx, "Try a protected action, then cancel."),
        "interrupt-draft",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "HoverCard",
        |ctx| foundation_i18n::text!(ctx, "HoverCard"),
        |ctx| foundation_i18n::text!(ctx, "Read the final line in a long supporting card."),
        "interrupt-draft",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Notification",
        |ctx| foundation_i18n::text!(ctx, "Notification"),
        |ctx| foundation_i18n::text!(ctx, "Send one local notice per task key."),
        "interrupt-announcement",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Popover",
        |ctx| foundation_i18n::text!(ctx, "Popover"),
        |ctx| foundation_i18n::text!(ctx, "Show focused content beside a trigger."),
        "interrupt-draft",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Progress",
        |ctx| foundation_i18n::text!(ctx, "Progress"),
        |ctx| foundation_i18n::text!(ctx, "Compare linear and radial upload status."),
        "interrupt-cancel-task",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Sheet",
        |ctx| foundation_i18n::text!(ctx, "Sheet"),
        |ctx| foundation_i18n::text!(ctx, "Dismiss a sheet from the logical end edge."),
        "interrupt-draft",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Shimmer",
        |ctx| foundation_i18n::text!(ctx, "Shimmer"),
        |ctx| foundation_i18n::text!(ctx, "Replay a sweep and pause it with reduced motion."),
        "interrupt-announcement",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Skeleton",
        |ctx| foundation_i18n::text!(ctx, "Skeleton"),
        |ctx| foundation_i18n::text!(ctx, "Replace a loading placeholder with a profile."),
        "interrupt-announcement",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Spinner",
        |ctx| foundation_i18n::text!(ctx, "Spinner"),
        |ctx| foundation_i18n::text!(ctx, "Show the status while checking a sample file."),
        "interrupt-announcement",
        Category::Dialogs,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Tooltip",
        |ctx| foundation_i18n::text!(ctx, "Tooltip"),
        |ctx| foundation_i18n::text!(ctx, "Read a shortcut hint and remove its target."),
        "interrupt-draft",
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

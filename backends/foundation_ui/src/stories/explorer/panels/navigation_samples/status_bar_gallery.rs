//! Render the Kit `StatusBar` gallery with Editor, Application, and Alignment sections.

use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::{
    components::{
        navigation::{Separator, SeparatorAxis, StatusBar},
        overlays::{Notification, NotificationItem, NotificationKind, NotificationPlacement},
    },
    stories::explorer::{
        document::{input_error, with_state},
        panels::Site,
    },
};

#[derive(Debug, Default)]
pub(in super::super) struct Gallery {
    notice: Option<&'static str>,
    notice_id: u64,
}

struct LocalStatusBar;
struct ServerStatusBar;

#[foundation_ui_runtime::view_defaults(name = "change_explorer_status_bar")]
impl RenderPlatform for LocalStatusBar {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The status bar action updates immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerStatusBar {
    type State = String;
    type Input = String;
    const NAME: &'static str = "change_explorer_status_bar";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The status bar action updates immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerStatusBar)
    } else {
        actions.register(LocalStatusBar)
    }
}

fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerStatusBar, String>()
    } else {
        typed_action_reference::<LocalStatusBar, String>()
    }
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "StatusBar")?;
        if !matches!(event.event_name.as_str(), "tap" | "click") {
            return Err(input_error("Activate a StatusBar command"));
        }
        let command = event.input_value.as_str();
        let (target, notice) = match command {
            "branch" => ("status-bar-branch", Some("Switch branch")),
            "position" => ("status-bar-position", Some("Go to Line/Column")),
            "encoding" => ("status-bar-encoding", Some("Select encoding")),
            "language" => ("status-bar-language", Some("Select language")),
            "notifications" => ("status-bar-notifications", Some("3 notifications")),
            "dismiss" => ("status-bar-notice-close", None),
            _ => return Err(input_error("Choose a StatusBar command")),
        };
        if !site.owns(document, target, event) {
            return Err(input_error("Activate the visible StatusBar control"));
        }
        let gallery = &mut document.panel_state.navigation.status_gallery;
        gallery.notice = notice;
        if notice.is_some() {
            gallery.notice_id = gallery.notice_id.saturating_add(1);
        }
        site.replace::<SERVER>(ctx, document, "StatusBar")
    })?
}

fn render_editor_start(act: &str, attach_state: bool) -> Html {
    let branch = StatusBar::command(
        "status-bar-branch",
        "main",
        Some((
            "status-bar-branch-icon",
            "/explorer-media/github.svg",
            "kit-status-icon",
        )),
        act.to_owned(),
        "branch",
        Some(("status-bar-branch-tip".into(), "Git branch".into())),
        "kit-status-cmd",
        "kit-status-cmd-face",
        "kit-status-cmd-text",
        attach_state,
    );
    let editor_sep_left =
        Separator::new("status-bar-editor-sep-left", SeparatorAxis::Vertical, false)
            .with_utility_classes("kit-status-sep")
            .render(None);
    let errors_metric = StatusBar::passive_item(
        "status-bar-ok-metric",
        Some((
            "status-bar-ok-icon",
            "/explorer-media/circle-check.svg",
            "kit-status-green-icon",
        )),
        "status-bar-ok-count",
        "0",
        "kit-status-metric",
        "kit-status-text",
    );
    let warnings_metric = StatusBar::passive_item(
        "status-bar-info-metric",
        Some((
            "status-bar-info-icon",
            "/explorer-media/info.svg",
            "kit-status-blue-icon",
        )),
        "status-bar-info-count",
        "2",
        "kit-status-metric",
        "kit-status-text",
    );
    let metrics_pair = StatusBar::region(
        "status-bar-editor-metrics",
        "kit-status-metrics-pair",
        vec![errors_metric, warnings_metric],
    );
    StatusBar::region(
        "status-bar-editor-start",
        "kit-status-region",
        vec![branch, editor_sep_left, metrics_pair],
    )
}

fn render_editor_end(act: &str, attach_state: bool) -> Html {
    let position = StatusBar::command(
        "status-bar-position",
        "Ln 12, Col 34",
        None,
        act.to_owned(),
        "position",
        Some(("status-bar-position-tip".into(), "Go to Line/Column".into())),
        "kit-status-cmd",
        "kit-status-cmd-face",
        "kit-status-cmd-text",
        attach_state,
    );
    let editor_sep_right = Separator::new(
        "status-bar-editor-sep-right",
        SeparatorAxis::Vertical,
        false,
    )
    .with_utility_classes("kit-status-sep")
    .render(None);
    let encoding = StatusBar::command(
        "status-bar-encoding",
        "UTF-8",
        None,
        act.to_owned(),
        "encoding",
        None,
        "kit-status-cmd",
        "kit-status-cmd-face",
        "kit-status-cmd-text",
        attach_state,
    );
    let language = StatusBar::command(
        "status-bar-language",
        "Rust",
        None,
        act.to_owned(),
        "language",
        None,
        "kit-status-cmd",
        "kit-status-cmd-face",
        "kit-status-cmd-text",
        attach_state,
    );
    StatusBar::region(
        "status-bar-editor-end",
        "kit-status-region",
        vec![position, editor_sep_right, encoding, language],
    )
}

fn render_editor_bar(act: &str, attach_state: bool) -> Html {
    let editor_start = render_editor_start(act, attach_state);
    let editor_end = render_editor_end(act, attach_state);
    StatusBar::new("status-bar-editor")
        .with_utility_classes("kit-status-bar")
        .render(Some(editor_start), None, Some(editor_end))
}

fn render_app_bar(act: &str, attach_state: bool) -> Html {
    let connected = StatusBar::passive_item(
        "status-bar-connected",
        Some((
            "status-bar-connected-icon",
            "/explorer-media/check.svg",
            "kit-status-icon",
        )),
        "status-bar-connected-text",
        "Connected",
        "kit-status-metric",
        "kit-status-text",
    );
    let syncing = StatusBar::progress_item(
        "status-bar-syncing",
        "status-bar-sync-ring",
        45,
        "status-bar-sync-label",
        "Syncing…",
        "kit-status-region",
        "kit-status-ring",
        "kit-status-text",
    );
    let saved = StatusBar::passive_item(
        "status-bar-saved",
        None,
        "status-bar-saved-text",
        "All changes saved",
        "kit-status-metric",
        "kit-status-text",
    );
    let notifications = StatusBar::command(
        "status-bar-notifications",
        "3",
        Some((
            "status-bar-bell-icon",
            "/explorer-media/bell.svg",
            "kit-status-icon",
        )),
        act.to_owned(),
        "notifications",
        Some((
            "status-bar-notifications-tip".into(),
            "3 notifications".into(),
        )),
        "kit-status-cmd",
        "kit-status-cmd-face",
        "kit-status-cmd-text",
        attach_state,
    );
    let app_end = StatusBar::region(
        "status-bar-app-end",
        "kit-status-region",
        vec![saved, notifications],
    );
    StatusBar::new("status-bar-app")
        .with_utility_classes("kit-status-bar")
        .render(Some(connected), Some(syncing), Some(app_end))
}

fn passive_align_label(row_id: &str, text_id: &str, label: &str) -> Html {
    StatusBar::passive_item(
        row_id.to_owned(),
        None,
        text_id.to_owned(),
        label.to_owned(),
        "kit-status-metric",
        "kit-status-text",
    )
}

type AlignSlot = (&'static str, &'static str, &'static str);
type AlignRow = (
    &'static str,
    Option<AlignSlot>,
    Option<AlignSlot>,
    Option<AlignSlot>,
);

fn render_align_bars() -> Vec<Html> {
    let specs: [AlignRow; 5] = [
        (
            "status-bar-align-1",
            None,
            Some((
                "status-bar-align-1-center-wrap",
                "status-bar-align-1-center",
                "Center only → start-aligned",
            )),
            None,
        ),
        (
            "status-bar-align-2",
            Some((
                "status-bar-align-2-start-wrap",
                "status-bar-align-2-start",
                "Left",
            )),
            Some((
                "status-bar-align-2-center-wrap",
                "status-bar-align-2-center",
                "Center → end (only left)",
            )),
            None,
        ),
        (
            "status-bar-align-3",
            None,
            Some((
                "status-bar-align-3-center-wrap",
                "status-bar-align-3-center",
                "Center → start (only right)",
            )),
            Some((
                "status-bar-align-3-end-wrap",
                "status-bar-align-3-end",
                "Right",
            )),
        ),
        (
            "status-bar-align-4",
            Some((
                "status-bar-align-4-start-wrap",
                "status-bar-align-4-start",
                "Left",
            )),
            Some((
                "status-bar-align-4-center-wrap",
                "status-bar-align-4-center",
                "Center → centered (left + right)",
            )),
            Some((
                "status-bar-align-4-end-wrap",
                "status-bar-align-4-end",
                "Right",
            )),
        ),
        (
            "status-bar-align-5",
            Some((
                "status-bar-align-5-start-wrap",
                "status-bar-align-5-start",
                "Left",
            )),
            None,
            Some((
                "status-bar-align-5-end-wrap",
                "status-bar-align-5-end",
                "Right",
            )),
        ),
    ];
    specs
        .into_iter()
        .map(|(bar_id, start, center, end)| {
            StatusBar::new(bar_id)
                .with_utility_classes("kit-status-bar")
                .render(
                    start.map(|(w, t, l)| passive_align_label(w, t, l)),
                    center.map(|(w, t, l)| passive_align_label(w, t, l)),
                    end.map(|(w, t, l)| passive_align_label(w, t, l)),
                )
        })
        .collect()
}

impl Gallery {
    pub(in super::super) fn render<const SERVER: bool>(&self) -> Html {
        let act = action::<SERVER>();
        let editor_bar = render_editor_bar(&act, SERVER);
        let app_bar = render_app_bar(&act, SERVER);
        let align_bars = render_align_bars();
        let toast = self.notice.map(|message| {
            let mut stack = Notification::new("status-bar-notice-stack")
                .with_placement(NotificationPlacement::TopCenter);
            let item = NotificationItem::new("status-bar-notice", NotificationKind::Info)
                .with_title(message)
                .with_close_action(act.clone(), "dismiss");
            stack.upsert_item(item);
            stack.render_stacks()
        });

        foundation_ui_runtime::html! {
            <Stack id="status-bar-gallery" class="kit-status-page" spacing="48">
                <Stack id="status-bar-editor-section" class="kit-section kit-status-section" spacing="16">
                    <Stack spacing="2">
                        <Text id="status-bar-editor-heading" class="kit-alert-section-title">{"Editor"}</Text>
                        <Text id="status-bar-editor-description" class="kit-alert-caption">{"Places repository state on the left and document state on the right."}</Text>
                    </Stack>
                    <Stack id="status-bar-editor-frame" class="kit-alert-frame" align="center">
                        <Stack class="kit-status-wrap">{editor_bar}</Stack>
                    </Stack>
                </Stack>

                <Stack id="status-bar-app-section" class="kit-section kit-status-section" spacing="16">
                    <Stack spacing="2">
                        <Text id="status-bar-app-heading" class="kit-alert-section-title">{"Application"}</Text>
                        <Text id="status-bar-app-description" class="kit-alert-caption">{"Combines connectivity, progress, save state, and notifications."}</Text>
                    </Stack>
                    <Stack id="status-bar-app-frame" class="kit-alert-frame" align="center">
                        <Stack class="kit-status-wrap">{app_bar}</Stack>
                    </Stack>
                </Stack>

                <Stack id="status-bar-align-section" class="kit-section kit-status-section" spacing="16">
                    <Stack spacing="2">
                        <Text id="status-bar-align-heading" class="kit-alert-section-title">{"Alignment"}</Text>
                        <Text id="status-bar-align-description" class="kit-alert-caption">{"Center content adapts when either side is empty or populated."}</Text>
                    </Stack>
                    <Stack id="status-bar-align-frame" class="kit-alert-frame" align="center">
                        <Stack class="kit-status-wrap kit-status-align-stack" spacing="24">
                            {align_bars}
                        </Stack>
                    </Stack>
                </Stack>

                {toast}
            </Stack>
        }
    }
}

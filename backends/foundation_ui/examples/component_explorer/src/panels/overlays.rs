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
    popover_open: bool,
    progress_started: bool,
    progress_cancelled: bool,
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
            ("Popover", "open") => state.popover_open = true,
            ("Popover", "close" | "reset") => state.popover_open = false,
            ("Progress", "start") => {
                state.progress_started = true;
                state.progress_cancelled = false;
            }
            ("Progress", "cancel") => state.progress_cancelled = true,
            ("Progress", "reset") => {
                state.progress_started = false;
                state.progress_cancelled = false;
            }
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

fn popover<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let opener = control::<SERVER>(
        "Popover",
        "open",
        foundation_i18n::text!(ctx, "Open format options"),
    );
    let form = state.popover_open.then(|| {
        let mut popover = Popover::new("popover-form", foundation_i18n::text!(ctx, "Format options")).with_anchor("popover-open");
        popover.open();
        let close = cancel::<SERVER>("Popover", "close", foundation_i18n::text!(ctx, "Close options"));
        popover.render(foundation_ui_runtime::html! { <Stack width="160" spacing="8"><Text>Keep draft formatting</Text>{close}</Stack> })
    }).flatten();
    foundation_ui_runtime::html! { <Stack>{opener}{form}</Stack> }
}

fn progress<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let label = foundation_i18n::text!(ctx, "Sample upload");
    let mut linear = Progress::new("progress-linear", label.clone());
    let mut radial = Progress::new("progress-radial", label.clone());
    for display in [&mut linear, &mut radial] {
        if state.progress_started {
            display.update(60, 100);
        }
        if state.progress_cancelled {
            display.cancel();
        }
    }
    let linear = linear.render(ProgressFormat::Linear);
    let radial = radial.render(ProgressFormat::Radial);
    let start = control::<SERVER>(
        "Progress",
        "start",
        foundation_i18n::text!(ctx, "Start upload"),
    );
    let stop = control::<SERVER>(
        "Progress",
        "cancel",
        foundation_i18n::text!(ctx, "Cancel upload"),
    );
    foundation_ui_runtime::html! { <Stack>{linear}{radial}{start}{stop}</Stack> }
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
    _: Site,
    key: &'static str,
) -> Html {
    let state = &document.panel_state.overlays;
    let content = match key {
        "Alert" => alert::<SERVER>(state, ctx),
        "AlertDialog" => confirmation::<SERVER>(state, ctx),
        "HoverCard" => hover_card::<SERVER>(state, ctx),
        "Notification" => notifications::<SERVER>(state, ctx),
        "Popover" => popover::<SERVER>(state, ctx),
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
        |ctx| foundation_i18n::text!(ctx, "Open and close named formatting options."),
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

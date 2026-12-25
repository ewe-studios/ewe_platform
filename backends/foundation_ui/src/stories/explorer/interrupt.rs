//! Close a task dialog without replacing the draft field or its opener.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "The dialog actions queue their updates immediately"
)]

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use crate::components::{Dialog, TextInput};
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{full_view_with_mount, template_types::Html, RenderPlatform},
};
use foundation_ui_wire::MountSurface;

use crate::stories::explorer::{
    catalog::Catalog,
    document::{self, input_error, CaseState, Document},
};

const SLOT: &str = "interrupt-modal-slot";
const STATUS: &str = "interrupt-status";
const COUNT: &str = "interrupt-announcements";
const DIALOG_STATUS: &str = "interrupt-dialog-status";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Task {
    Running,
    Completed,
    Cancelled,
}

impl Task {
    fn label(self, ctx: &Ctx) -> Cow<'static, str> {
        match self {
            Self::Running => foundation_i18n::text!(ctx, "Task in progress"),
            Self::Completed => foundation_i18n::text!(ctx, "Task completed"),
            Self::Cancelled => foundation_i18n::text!(ctx, "Task cancelled"),
        }
    }
}

/// A launchable interruption dialog case.
#[derive(Clone, Copy, Debug)]
pub struct InterruptCase {
    /// The stable case name used in routes and actions.
    pub name: &'static str,
    title: fn(&Ctx) -> Cow<'static, str>,
    allow_finish: bool,
}

impl InterruptCase {
    pub(super) fn title(self, ctx: &Ctx) -> Cow<'static, str> {
        (self.title)(ctx)
    }
}

/// All launchable interruption dialog story cases.
pub const CASES: &[InterruptCase] = &[
    InterruptCase {
        name: "interrupt-draft",
        title: |ctx| foundation_i18n::text!(ctx, "Dismiss a dialog and keep the draft"),
        allow_finish: false,
    },
    InterruptCase {
        name: "interrupt-cancel-task",
        title: |ctx| foundation_i18n::text!(ctx, "Cancel a running task"),
        allow_finish: false,
    },
    InterruptCase {
        name: "interrupt-announcement",
        title: |ctx| foundation_i18n::text!(ctx, "Keep the draft during a task update"),
        allow_finish: true,
    },
];

#[derive(Clone, Copy, Debug)]
pub(super) struct Interruption {
    case: InterruptCase,
    open: bool,
    task: Task,
    reports: usize,
}

impl Interruption {
    fn new(case: InterruptCase) -> Self {
        Self {
            case,
            open: false,
            task: Task::Running,
            reports: 0,
        }
    }

    fn finish(&mut self, outcome: Task) {
        if self.task == Task::Running {
            self.task = outcome;
            self.reports = self.reports.saturating_add(1);
        }
    }
}

fn status(render: &Context, interruption: Interruption) -> Html {
    let ctx = render.inner();
    let label = interruption.task.label(ctx);
    let count = foundation_i18n::text!(ctx, "Task reports: {count}", count = interruption.reports);
    let status = foundation_ui_runtime::html! { <Text id={STATUS}>{label}</Text> };
    let status = if render.surface() == MountSurface::Web {
        foundation_ui_runtime::html! { <div role="status" aria-live="polite">{status}</div> }
    } else {
        status
    };
    foundation_ui_runtime::html! {
        <Stack spacing="8">
            {status}
            <Text id={COUNT}>{count}</Text>
        </Stack>
    }
}

fn dialog<const SERVER: bool>(
    state: &Document,
    interruption: Interruption,
    render: &Context,
) -> Html {
    let modal = interruption.open.then(|| {
        let title = foundation_i18n::text!(render.inner(), "Task options");
        let finish = interruption.case.allow_finish.then(|| foundation_ui_runtime::html! {
            <Button id="interrupt-finish" enabled={interruption.task == Task::Running} value={state.action_value("finish")} on:tap={Change::<SERVER>}>Finish task</Button>
        });
        let status = interruption.task.label(render.inner());
        let status = foundation_ui_runtime::html! { <Text id={DIALOG_STATUS}>{status}</Text> };
        let status = if render.surface() == MountSurface::Web {
            foundation_ui_runtime::html! { <div role="status" aria-live="polite">{status}</div> }
        } else {
            status
        };
        let body = foundation_ui_runtime::html! {
            <Stack padding="20" spacing="12">
                <SheetTitle>{title.clone()}</SheetTitle>
                {status}
                {finish}
                <CancelButton id="interrupt-dismiss" value={state.action_value("dismiss")} on:tap={Change::<SERVER>}>Keep editing</CancelButton>
                <Button id="interrupt-cancel-task" enabled={interruption.task == Task::Running} value={state.action_value("cancel-task")} on:tap={Change::<SERVER>}>Cancel task</Button>
            </Stack>
        };
        Dialog::new("interrupt-dialog", title).render(body)
    });
    foundation_ui_runtime::html! { <Stack id={SLOT}>{modal}</Stack> }
}

fn screen<const SERVER: bool>(state: &Document, interruption: Interruption, ctx: &Context) -> Html {
    let title = interruption.case.title(ctx.inner());
    let label = foundation_i18n::text!(ctx.inner(), "Message draft");
    let mut draft = TextInput::new("interrupt-draft-input", label).render("");
    draft
        .attributes
        .push(("class".into(), "explorer-detail-field".into()));
    let slot = dialog::<SERVER>(state, interruption, ctx);
    let status = status(ctx, interruption);
    foundation_ui_runtime::html! {
        <Stack id="interrupt-case" class="explorer-story-screen" lang={state.locale().tag()} dir={state.locale().direction()}>
            <NavigationTitle class="explorer-story-screen-title">Dialog</NavigationTitle>
            {crate::stories::explorer::catalog::live::story_control(state, interruption.case.name)}
            <Scroll>
                <Stack class="explorer-detail-flow" align="start" spacing="16">
                    <Button id="show-catalog" class="explorer-detail-back" value={state.action_value("")} on:tap={Catalog::<SERVER>}>Back to stories</Button>
                    <SheetTitle class="explorer-detail-title">{title}</SheetTitle>
                    <Text>Message draft</Text>
                    {draft}
                    <Button id="interrupt-open" value={state.action_value("open")} on:tap={Change::<SERVER>}>Open task options</Button>
                    {status}
                    {slot}
                </Stack>
            </Scroll>
        </Stack>
    }
}

fn inactive() -> ErrorTrace<ActionError> {
    input_error("Open a dialog case before changing its task")
}

pub(super) fn open<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
    case: InterruptCase,
) -> ActionResult {
    let next = Interruption::new(case);
    let previous = std::mem::replace(&mut state.case, CaseState::Interruption(next));
    let render = document::render_context(ctx, state);
    let view = screen::<SERVER>(state, next, &render);
    match full_view_with_mount(&render, ctx.receiver(), &view, None::<&()>) {
        Ok(mount) => {
            state.mount = mount;
            Ok(())
        }
        Err(error) => {
            state.case = previous;
            Err(error)
        }
    }
}

pub(super) struct Open<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "open_interrupt_case")]
impl<const SERVER: bool> RenderPlatform for Open<SERVER> {
    fn origin() -> Option<Origin> {
        Some(document::origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        document::with_state::<SERVER, _>(ctx, &event.input_value, |state, argument| {
            let case = CASES
                .iter()
                .copied()
                .find(|case| case.name == argument)
                .ok_or_else(|| input_error("Choose a registered dialog case"))?;
            if document::uses_mounted_updates::<SERVER>(ctx) {
                state.check_event(case.name, &event)?;
            }
            open::<SERVER>(ctx, state, case)
        })?
    }
}

struct Change<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "change_interrupt_task")]
impl<const SERVER: bool> RenderPlatform for Change<SERVER> {
    fn origin() -> Option<Origin> {
        Some(document::origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        document::with_state::<SERVER, _>(ctx, &event.input_value, |state, directive| {
            state.check_event(&format!("interrupt-{directive}"), &event)?;
            let CaseState::Interruption(current) = state.case else {
                return Err(inactive());
            };
            let mut next = current;
            match directive {
                "open" => next.open = true,
                "dismiss" => next.open = false,
                "cancel-task" => {
                    next.open = false;
                    next.finish(Task::Cancelled);
                }
                "finish" if next.case.allow_finish => next.finish(Task::Completed),
                _ => return Err(input_error("Choose a registered dialog action")),
            }
            let render = document::render_context(ctx, state);
            let status = status(&render, next);
            let dialog = dialog::<SERVER>(state, next, &render);
            let mount = state.mount.as_mut().ok_or_else(inactive)?;
            if next.task != current.task {
                mount.refresh(&render, ctx.receiver(), &status, &[STATUS, COUNT])?;
            }
            if next.open != current.open {
                mount.replace_named(&render, ctx.receiver(), SLOT, &dialog, None::<&()>)?;
            } else if next.open && next.task != current.task {
                mount.refresh(
                    &render,
                    ctx.receiver(),
                    &dialog,
                    &[DIALOG_STATUS, "interrupt-finish", "interrupt-cancel-task"],
                )?;
            }
            state.case = CaseState::Interruption(next);
            Ok(())
        })?
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    actions.register(Open::<SERVER>)?;
    actions.register(Change::<SERVER>)
}

/// Render the initial server frame for an interruption case.
///
/// # Errors
/// Return an error when the server document cannot be created or rendered.
#[cfg(not(target_family = "wasm"))]
pub fn initial_frame(ctx: &Context, case: InterruptCase) -> ActionResult {
    document::with_new_document(ctx, |state| open::<true>(ctx, state, case))?
}

pub(super) fn preview(case: InterruptCase, ctx: &Ctx) -> Html {
    let label = foundation_i18n::text!(ctx, "Message draft");
    let mut draft = TextInput::new(format!("story-draft-{}", case.name), label).render_enabled(
        foundation_i18n::text!(ctx, "Review the project brief."),
        false,
    );
    draft
        .attributes
        .push(("class".into(), "explorer-preview-field".into()));
    let status = match case.name {
        "interrupt-draft" => foundation_i18n::text!(ctx, "Draft ready"),
        "interrupt-cancel-task" => foundation_i18n::text!(ctx, "Task in progress"),
        _ => foundation_i18n::text!(ctx, "Ready for a status update"),
    };
    foundation_ui_runtime::html! {
        <Stack align="start" spacing="6">
            {draft}<Text class="explorer-story-preview-hint">{status}</Text>
        </Stack>
    }
}

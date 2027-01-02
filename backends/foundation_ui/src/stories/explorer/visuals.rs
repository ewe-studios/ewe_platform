//! Browse a short chart sequence with a description for every image.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "The visual cases queue their frames immediately"
)]

use std::borrow::Cow;

use crate::{
    components::{Button, NavigationTitle, Picture, SheetTitle},
    shared::carousel::CarouselState,
};
use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{full_view_with_mount, template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::stories::explorer::{
    catalog::Catalog,
    document::{self, input_error, CaseState, Document},
};

const IMAGE: &str = "visual-image";
const DESCRIPTION: &str = "visual-description";
const POSITION: &str = "visual-position";
const PREVIOUS: &str = "visual-previous";
const NEXT: &str = "visual-next";
const CONTROLS: &str = "visual-controls";
const CHANGE: &str = "visual-change";

/// A launchable visual information case.
#[derive(Clone, Copy, Debug)]
pub struct VisualCase {
    /// The stable case name used in routes and actions.
    pub name: &'static str,
    title: fn(&Ctx) -> Cow<'static, str>,
    failed_second: bool,
}

impl VisualCase {
    pub(super) fn title(self, ctx: &Ctx) -> Cow<'static, str> {
        (self.title)(ctx)
    }
}

pub(super) fn preview(case: VisualCase, ctx: &Ctx) -> Html {
    let mut sample = Visuals::new(case);
    match case.name {
        "visual-description" => {
            sample.position.select(1, IMAGES.len());
        }
        "visual-recovery" => {
            sample.position.select(2, IMAGES.len());
        }
        _ => {}
    }
    let (source, description) = sample.image(ctx);
    let id = format!("story-preview-{}-image", case.name);
    let caption = format!("story-preview-{}-description", case.name);
    Picture::new(id, description)
        .with_utility_classes("explorer-story-picture")
        .render_with_description(
            (source != "/explorer-media/unavailable.png").then(|| source.into()),
            caption,
        )
}

/// All launchable visual story cases.
pub const CASES: &[VisualCase] = &[
    VisualCase {
        name: "visual-next-image",
        title: |ctx| foundation_i18n::text!(ctx, "Browse three charts"),
        failed_second: false,
    },
    VisualCase {
        name: "visual-description",
        title: |ctx| foundation_i18n::text!(ctx, "Read the missing image description"),
        failed_second: true,
    },
    VisualCase {
        name: "visual-recovery",
        title: |ctx| foundation_i18n::text!(ctx, "Continue after an image fails"),
        failed_second: true,
    },
];

const IMAGES: [&str; 3] = [
    "/explorer-media/visits.png",
    "/explorer-media/trend.png",
    "/explorer-media/shares.png",
];

#[derive(Clone, Copy, Debug)]
pub(super) struct Visuals {
    case: VisualCase,
    position: CarouselState,
    increased: bool,
}

impl Visuals {
    fn new(case: VisualCase) -> Self {
        Self {
            case,
            position: CarouselState::default(),
            increased: false,
        }
    }

    fn current(self) -> usize {
        self.position.current(IMAGES.len()).unwrap_or_default()
    }

    fn image(self, ctx: &Ctx) -> (&'static str, Cow<'static, str>) {
        match self.current() {
            0 => {
                let (source, tuesday) = if self.increased {
                    ("/explorer-media/visits-updated.png", 9)
                } else {
                    (IMAGES[0], 7)
                };
                let label = foundation_i18n::text!(
                    ctx,
                    "Visits by day. Monday 4, Tuesday {tuesday}, Wednesday 5.",
                    tuesday = tuesday
                );
                (source, label)
            }
            1 => (
                if self.case.failed_second {
                    "/explorer-media/unavailable.png"
                } else {
                    IMAGES[1]
                },
                foundation_i18n::text!(ctx, "A line chart that trends upward across five days."),
            ),
            _ => (
                IMAGES[2],
                foundation_i18n::text!(
                    ctx,
                    "Three stacked bars compare the two sources of visits."
                ),
            ),
        }
    }
}

fn controls<const SERVER: bool>(state: &Document, visuals: Visuals, ctx: &Ctx) -> Html {
    let current = visuals.current() + 1;
    let total = IMAGES.len();
    let move_action = typed_action_reference::<Move<SERVER>, String>();
    let previous = Button::new(
        PREVIOUS,
        foundation_i18n::text!(ctx, "Previous image"),
        move_action.clone(),
    )
    .with_value(state.action_value("previous"))
    .render(current > 1);
    let next = Button::new(NEXT, foundation_i18n::text!(ctx, "Next image"), move_action)
        .with_value(state.action_value("next"))
        .render(current < total);
    foundation_ui_runtime::html! {
        <Stack id={CONTROLS} axis="horizontal" spacing="12">
            {previous}
            {next}
        </Stack>
    }
}

fn change_button<const SERVER: bool>(state: &Document, visuals: Visuals, ctx: &Ctx) -> Html {
    let can_change = visuals.current() == 0 && !visuals.increased;
    Button::new(
        CHANGE,
        foundation_i18n::text!(ctx, "Increase Tuesday visits"),
        typed_action_reference::<Move<SERVER>, String>(),
    )
    .with_value(state.action_value("change"))
    .render(can_change)
}

fn screen<const SERVER: bool>(state: &Document, visuals: Visuals, ctx: &Ctx) -> Html {
    let (source, label) = visuals.image(ctx);
    let picture = Picture::new(IMAGE, label.clone())
        .with_utility_classes("explorer-case-picture")
        .render(source);
    let current = visuals.current() + 1;
    let total = IMAGES.len();
    let position = foundation_i18n::text!(
        ctx,
        "Image {current} of {total}",
        current = current,
        total = total
    );
    let title = visuals.case.title(ctx);
    let navigation_title = NavigationTitle::new(
        "visual-navigation",
        foundation_i18n::text!(ctx, "Visual information"),
    )
    .with_utility_classes("explorer-story-screen-title")
    .render();
    let show_catalog = Button::new(
        "show-catalog",
        foundation_i18n::text!(ctx, "Back to stories"),
        typed_action_reference::<Catalog<SERVER>, String>(),
    )
    .with_value(state.action_value(""))
    .render(true);
    let sheet_title = SheetTitle::new("visual-heading", title).render();
    let control_bar = controls::<SERVER>(state, visuals, ctx);
    let change = change_button::<SERVER>(state, visuals, ctx);
    foundation_ui_runtime::html! {
        <Stack id="visual-case" class="explorer-story-screen" lang={state.locale().tag()} dir={state.locale().direction()}>
            {navigation_title}
            {crate::stories::explorer::catalog::live::story_control(state, visuals.case.name)}
            <Scroll>
                <Stack align="start" padding="20" spacing="14">
                    {show_catalog}
                    {sheet_title}
                    <Text id={POSITION}>{position}</Text>
                    <Text id={DESCRIPTION}>{label}</Text>
                    {control_bar}
                    {picture}
                    {change}
                </Stack>
            </Scroll>
        </Stack>
    }
}

fn inactive() -> ErrorTrace<ActionError> {
    input_error("Open a visual case before moving between images")
}

fn visuals(state: &Document) -> Result<Visuals, ErrorTrace<ActionError>> {
    let CaseState::Visuals(visuals) = state.case else {
        return Err(inactive());
    };
    Ok(visuals)
}

pub(super) fn open<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
    case: VisualCase,
) -> ActionResult {
    let guard = state.enter_route(document::NavRoute::Story(document::StoryRoute::Visuals(
        case.name,
    )));
    let next = Visuals::new(case);
    let previous = std::mem::replace(&mut state.case, CaseState::Visuals(next));
    let render = document::render_context(ctx, state);
    let view = screen::<SERVER>(state, next, render.inner());
    match full_view_with_mount(&render, ctx.receiver(), &view, None::<&()>) {
        Ok(mount) => {
            state.mount = mount;
            Ok(())
        }
        Err(error) => {
            state.case = previous;
            state.rollback_route(guard);
            Err(error)
        }
    }
}

pub(super) struct Open<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "open_visuals")]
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
                .ok_or_else(|| input_error("Choose a registered visual case"))?;
            if document::uses_mounted_updates::<SERVER>(ctx) {
                state.check_event(case.name, &event)?;
            }
            open::<SERVER>(ctx, state, case)
        })?
    }
}

struct Move<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "move_visual")]
impl<const SERVER: bool> RenderPlatform for Move<SERVER> {
    fn origin() -> Option<Origin> {
        Some(document::origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        document::with_state::<SERVER, _>(ctx, &event.input_value, |state, directive| {
            let mut next = visuals(state)?;
            match directive {
                "next" => {
                    state.check_event(NEXT, &event)?;
                    next.position.next(IMAGES.len());
                }
                "previous" => {
                    state.check_event(PREVIOUS, &event)?;
                    next.position.previous();
                }
                "change" => {
                    state.check_event(CHANGE, &event)?;
                    if next.current() == 0 {
                        next.increased = true;
                    }
                }
                _ => return Err(input_error("Choose a registered visual action")),
            }
            let render = document::render_context(ctx, state);
            let view = screen::<SERVER>(state, next, render.inner());
            let control_bar = controls::<SERVER>(state, next, render.inner());
            let change = change_button::<SERVER>(state, next, render.inner());
            let mount = state
                .mount
                .as_mut()
                .ok_or_else(|| input_error("The explorer view is no longer active"))?;
            mount.refresh(
                &render,
                ctx.receiver(),
                &view,
                &[IMAGE, DESCRIPTION, POSITION],
            )?;
            mount.replace_named(&render, ctx.receiver(), CONTROLS, &control_bar, None::<&()>)?;
            mount.replace_named(&render, ctx.receiver(), CHANGE, &change, None::<&()>)?;
            state.case = CaseState::Visuals(next);
            Ok(())
        })?
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    actions.register(Open::<SERVER>)?;
    actions.register(Move::<SERVER>)
}

/// Render the initial server frame for a visual case.
///
/// # Errors
/// Return an error when the server document cannot be created or rendered.
#[cfg(not(target_family = "wasm"))]
pub fn initial_frame(ctx: &Context, case: VisualCase) -> ActionResult {
    document::with_new_document(ctx, |state| open::<true>(ctx, state, case))?
}

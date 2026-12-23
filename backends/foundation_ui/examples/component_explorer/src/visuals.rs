//! Browse a short chart sequence with a description for every image.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "The visual cases queue their frames immediately"
)]

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui::{components::Picture, shared::carousel::CarouselState};
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{full_view_with_mount, template_types::Html, RenderPlatform},
};

use crate::{
    catalog::Catalog,
    document::{self, input_error, CaseState, Document},
};

const IMAGE: &str = "visual-image";
const DESCRIPTION: &str = "visual-description";
const POSITION: &str = "visual-position";
const PREVIOUS: &str = "visual-previous";
const NEXT: &str = "visual-next";
const CHANGE: &str = "visual-change";

#[derive(Clone, Copy, Debug)]
pub(super) struct VisualCase {
    pub(super) name: &'static str,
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

pub(super) const CASES: &[VisualCase] = &[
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

#[cfg(all(feature = "server", not(target_family = "wasm")))]
pub(super) const ASSETS: &[(&str, &[u8])] = &[
    (
        "/explorer-media/avatar-jason.png",
        include_bytes!("../web/explorer-media/avatar-jason.png"),
    ),
    (
        "/explorer-media/avatar-28998859.png",
        include_bytes!("../web/explorer-media/avatar-28998859.png"),
    ),
    (
        "/explorer-media/avatar-20092316.jpg",
        include_bytes!("../web/explorer-media/avatar-20092316.jpg"),
    ),
    (
        "/explorer-media/avatar-22312482.jpg",
        include_bytes!("../web/explorer-media/avatar-22312482.jpg"),
    ),
    (
        "/explorer-media/avatar-150917089.png",
        include_bytes!("../web/explorer-media/avatar-150917089.png"),
    ),
    (
        "/explorer-media/visits.png",
        include_bytes!("../web/explorer-media/visits.png"),
    ),
    (
        "/explorer-media/visits-updated.png",
        include_bytes!("../web/explorer-media/visits-updated.png"),
    ),
    (
        "/explorer-media/trend.png",
        include_bytes!("../web/explorer-media/trend.png"),
    ),
    (
        "/explorer-media/shares.png",
        include_bytes!("../web/explorer-media/shares.png"),
    ),
    (
        "/explorer-media/settings.svg",
        include_bytes!("../web/explorer-media/settings.svg"),
    ),
    (
        "/explorer-media/save.svg",
        include_bytes!("../web/explorer-media/save.svg"),
    ),
    (
        "/explorer-media/undo-2.svg",
        include_bytes!("../web/explorer-media/undo-2.svg"),
    ),
    (
        "/explorer-media/redo-2.svg",
        include_bytes!("../web/explorer-media/redo-2.svg"),
    ),
    (
        "/explorer-media/settings-2.svg",
        include_bytes!("../web/explorer-media/settings-2.svg"),
    ),
    (
        "/explorer-media/eye.svg",
        include_bytes!("../web/explorer-media/eye.svg"),
    ),
    (
        "/explorer-media/palette.svg",
        include_bytes!("../web/explorer-media/palette.svg"),
    ),
    (
        "/explorer-media/book-open.svg",
        include_bytes!("../web/explorer-media/book-open.svg"),
    ),
    (
        "/explorer-media/globe.svg",
        include_bytes!("../web/explorer-media/globe.svg"),
    ),
    (
        "/explorer-media/cpu.svg",
        include_bytes!("../web/explorer-media/cpu.svg"),
    ),
    (
        "/explorer-media/info.svg",
        include_bytes!("../web/explorer-media/info.svg"),
    ),
    (
        "/explorer-media/bell.svg",
        include_bytes!("../web/explorer-media/bell.svg"),
    ),
    (
        "/explorer-media/frame.svg",
        include_bytes!("../web/explorer-media/frame.svg"),
    ),
    (
        "/explorer-media/user.svg",
        include_bytes!("../web/explorer-media/user.svg"),
    ),
    (
        "/explorer-media/circle-user.svg",
        include_bytes!("../web/explorer-media/circle-user.svg"),
    ),
    (
        "/explorer-media/copy.svg",
        include_bytes!("../web/explorer-media/copy.svg"),
    ),
    (
        "/explorer-media/delete.svg",
        include_bytes!("../web/explorer-media/delete.svg"),
    ),
    (
        "/explorer-media/layout-dashboard.svg",
        include_bytes!("../web/explorer-media/layout-dashboard.svg"),
    ),
    (
        "/explorer-media/square-terminal.svg",
        include_bytes!("../web/explorer-media/square-terminal.svg"),
    ),
    (
        "/explorer-media/check.svg",
        include_bytes!("../web/explorer-media/check.svg"),
    ),
    (
        "/explorer-media/sun.svg",
        include_bytes!("../web/explorer-media/sun.svg"),
    ),
    (
        "/explorer-media/asterisk.svg",
        include_bytes!("../web/explorer-media/asterisk.svg"),
    ),
    (
        "/explorer-media/sdk.svg",
        include_bytes!("../web/explorer-media/sdk.svg"),
    ),
    (
        "/explorer-media/file-text.svg",
        include_bytes!("../web/explorer-media/file-text.svg"),
    ),
    (
        "/explorer-media/refresh-cw.svg",
        include_bytes!("../web/explorer-media/refresh-cw.svg"),
    ),
    (
        "/explorer-media/ban.svg",
        include_bytes!("../web/explorer-media/ban.svg"),
    ),
    (
        "/explorer-media/chevrons-up-down.svg",
        include_bytes!("../web/explorer-media/chevrons-up-down.svg"),
    ),
    (
        "/explorer-media/circle-check.svg",
        include_bytes!("../web/explorer-media/circle-check.svg"),
    ),
    (
        "/explorer-media/play.svg",
        include_bytes!("../web/explorer-media/play.svg"),
    ),
    (
        "/explorer-media/button-search.svg",
        include_bytes!("../web/explorer-media/button-search.svg"),
    ),
    (
        "/explorer-media/maximize.svg",
        include_bytes!("../web/explorer-media/maximize.svg"),
    ),
    (
        "/explorer-media/arrow-left.svg",
        include_bytes!("../web/explorer-media/arrow-left.svg"),
    ),
    (
        "/explorer-media/heart.svg",
        include_bytes!("../web/explorer-media/heart.svg"),
    ),
    (
        "/explorer-media/loader.svg",
        include_bytes!("../web/explorer-media/loader.svg"),
    ),
    (
        "/explorer-media/loader-circle.svg",
        include_bytes!("../web/explorer-media/loader-circle.svg"),
    ),
    (
        "/explorer-media/spinner.svg",
        include_bytes!("../web/explorer-media/spinner.svg"),
    ),
    (
        "/explorer-media/triangle-alert.svg",
        include_bytes!("../web/explorer-media/triangle-alert.svg"),
    ),
    (
        "/explorer-media/moon.svg",
        include_bytes!("../web/explorer-media/moon.svg"),
    ),
    (
        "/explorer-media/inbox.svg",
        include_bytes!("../web/explorer-media/inbox.svg"),
    ),
    (
        "/explorer-media/chevron-up.svg",
        include_bytes!("../web/explorer-media/chevron-up.svg"),
    ),
    (
        "/explorer-media/star.svg",
        include_bytes!("../web/explorer-media/star.svg"),
    ),
    (
        "/explorer-media/close.svg",
        include_bytes!("../web/explorer-media/close.svg"),
    ),
    (
        "/explorer-media/select-search.svg",
        include_bytes!("../web/explorer-media/select-search.svg"),
    ),
    (
        "/explorer-media/chevron-down.svg",
        include_bytes!("../web/explorer-media/chevron-down.svg"),
    ),
    (
        "/explorer-media/ellipsis.svg",
        include_bytes!("../web/explorer-media/ellipsis.svg"),
    ),
    (
        "/explorer-media/trending-down.svg",
        include_bytes!("../web/explorer-media/trending-down.svg"),
    ),
    (
        "/explorer-media/trending-up.svg",
        include_bytes!("../web/explorer-media/trending-up.svg"),
    ),
    (
        "/explorer-media/file.svg",
        include_bytes!("../web/explorer-media/file.svg"),
    ),
    (
        "/explorer-media/folder.svg",
        include_bytes!("../web/explorer-media/folder.svg"),
    ),
    (
        "/explorer-media/folder-open.svg",
        include_bytes!("../web/explorer-media/folder-open.svg"),
    ),
    (
        "/explorer-media/calendar.svg",
        include_bytes!("../web/explorer-media/calendar.svg"),
    ),
    (
        "/explorer-media/rotate-cw.svg",
        include_bytes!("../web/explorer-media/rotate-cw.svg"),
    ),
    (
        "/explorer-media/chevron-right.svg",
        include_bytes!("../web/explorer-media/chevron-right.svg"),
    ),
    (
        "/explorer-media/chevron-left.svg",
        include_bytes!("../web/explorer-media/chevron-left.svg"),
    ),
    (
        "/explorer-media/star-fill.svg",
        include_bytes!("../web/explorer-media/star-fill.svg"),
    ),
    (
        "/explorer-media/search.svg",
        include_bytes!("../web/explorer-media/search.svg"),
    ),
    (
        "/explorer-media/invalid-portrait.png",
        include_bytes!("../web/explorer-media/invalid-portrait.png"),
    ),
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
    let can_go_back = current > 1;
    let can_advance = current < total;
    let can_change = current == 1 && !visuals.increased;
    foundation_ui_runtime::html! {
        <Stack id="visual-case" class="explorer-story-screen" lang={state.locale().tag()} dir={state.locale().direction()}>
            <NavigationTitle class="explorer-story-screen-title">Visual information</NavigationTitle>
            {crate::catalog::live::story_control(state, visuals.case.name)}
            <Scroll>
                <Stack align="start" padding="20" spacing="14">
                    <Button id="show-catalog" value={state.action_value("")} on:tap={Catalog::<SERVER>}>Back to stories</Button>
                    <SheetTitle>{title}</SheetTitle>
                    <Text id={POSITION}>{position}</Text>
                    <Text id={DESCRIPTION}>{label}</Text>
                    <Stack axis="horizontal" spacing="12">
                        <Button id={PREVIOUS} enabled={can_go_back} value={state.action_value("previous")} on:tap={Move::<SERVER>}>Previous image</Button>
                        <Button id={NEXT} enabled={can_advance} value={state.action_value("next")} on:tap={Move::<SERVER>}>Next image</Button>
                    </Stack>
                    {picture}
                    <Button id={CHANGE} enabled={can_change} value={state.action_value("change")} on:tap={Move::<SERVER>}>Increase Tuesday visits</Button>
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
            state.mounted_view()?.refresh(
                &render,
                ctx.receiver(),
                &view,
                &[IMAGE, DESCRIPTION, POSITION, PREVIOUS, NEXT, CHANGE],
            )?;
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

#[cfg(all(feature = "server", not(target_family = "wasm")))]
pub(super) fn initial_frame(ctx: &Context, case: VisualCase) -> ActionResult {
    document::with_new_document(ctx, |state| open::<true>(ctx, state, case))?
}

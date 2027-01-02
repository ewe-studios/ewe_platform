//! Keep workspace selection separate from the tab layout.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "The workspace actions queue their frames immediately"
)]

use std::borrow::Cow;

use crate::{
    components::{
        navigation::{NavigationTab, Tabs},
        Button, NavigationTitle, SegmentedControl, SheetTitle, Tab, TextInput,
    },
    shared::tabs::TabState,
};
use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{full_view_with_mount, template_types::Html, typed_action_reference, RenderPlatform},
};
use foundation_ui_wire::{MountSurface, Platform};

use crate::stories::explorer::{
    catalog::Catalog,
    document::{self, input_error, CaseState, Document},
};

const MORE: &str = "workspace-more";
const MENU: &str = "workspace-menu";
const NOTES_PANEL: &str = "workspace-notes-panel";
const PHOTOS_PANEL: &str = "workspace-photos-panel";
const OTHER_PANEL: &str = "workspace-other-panel";
const SELECTIONS: &str = "workspace-selections";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WorkspaceTab {
    Notes,
    Photos,
    Files,
    Calendar,
}

impl WorkspaceTab {
    const fn key(self) -> &'static str {
        match self {
            Self::Notes => "notes",
            Self::Photos => "photos",
            Self::Files => "files",
            Self::Calendar => "calendar",
        }
    }

    fn title(self, ctx: &Ctx) -> Cow<'static, str> {
        match self {
            Self::Notes => foundation_i18n::text!(ctx, "Notes"),
            Self::Photos => foundation_i18n::text!(ctx, "Photos"),
            Self::Files => foundation_i18n::text!(ctx, "Files"),
            Self::Calendar => foundation_i18n::text!(ctx, "Calendar"),
        }
    }
}

const STANDARD: &[WorkspaceTab] = &[WorkspaceTab::Photos, WorkspaceTab::Notes];
const EXTENDED: &[WorkspaceTab] = &[
    WorkspaceTab::Photos,
    WorkspaceTab::Files,
    WorkspaceTab::Calendar,
    WorkspaceTab::Notes,
];

/// A launchable workspace case.
#[derive(Clone, Copy, Debug)]
pub struct WorkspaceCase {
    /// The stable case name used in routes and actions.
    pub name: &'static str,
    title: fn(&Ctx) -> Cow<'static, str>,
    open: &'static [WorkspaceTab],
    visible: usize,
    responsive: bool,
}

impl WorkspaceCase {
    pub(super) fn title(self, ctx: &Ctx) -> Cow<'static, str> {
        (self.title)(ctx)
    }
}

pub(super) fn preview(case: WorkspaceCase, ctx: &Ctx) -> Html {
    let tabs = case
        .open
        .iter()
        .take(if case.responsive { 1 } else { case.visible })
        .map(|tab| {
            let id = format!("story-preview-{}-{}", case.name, tab.key());
            let mut choice = Tab::new(id, tab.title(ctx), "").render_enabled(
                tab.key(),
                *tab == WorkspaceTab::Notes,
                false,
            );
            choice
                .attributes
                .retain(|(key, _)| key.name() != Some("enabled"));
            choice
        })
        .collect::<Vec<_>>();
    let more = (case.open.len() > if case.responsive { 1 } else { case.visible }).then(|| {
        let label = foundation_i18n::text!(ctx, "More");
        foundation_ui_runtime::html! { <Text>{label}</Text> }
    });
    let active = WorkspaceTab::Notes.title(ctx);
    foundation_ui_runtime::html! {
        <Stack spacing="6"><Stack axis="horizontal" spacing="8">{tabs}{more}</Stack><Text>{active}</Text></Stack>
    }
}

/// All launchable workspace story cases.
pub const CASES: &[WorkspaceCase] = &[
    WorkspaceCase {
        name: "workspace-return",
        title: |ctx| foundation_i18n::text!(ctx, "Return to Notes"),
        open: STANDARD,
        visible: 2,
        responsive: false,
    },
    WorkspaceCase {
        name: "workspace-overflow",
        title: |ctx| foundation_i18n::text!(ctx, "Select Notes from the tab menu"),
        open: EXTENDED,
        visible: 2,
        responsive: false,
    },
    WorkspaceCase {
        name: "workspace-narrow",
        title: |ctx| foundation_i18n::text!(ctx, "Keep Notes selected in a narrow view"),
        open: STANDARD,
        visible: 2,
        responsive: true,
    },
];

#[derive(Debug)]
pub(super) struct Workspace {
    case: WorkspaceCase,
    tabs: TabState<WorkspaceTab>,
    menu_open: bool,
    changes: usize,
}

impl Workspace {
    fn new(case: WorkspaceCase) -> Self {
        Self {
            case,
            tabs: TabState::new(WorkspaceTab::Notes),
            menu_open: false,
            changes: 0,
        }
    }
}

fn choice_name(tab: WorkspaceTab, overflow: bool) -> String {
    let group = if overflow { "overflow" } else { "tab" };
    format!("workspace-{group}-{}", tab.key())
}

fn choice<const SERVER: bool>(
    state: &Document,
    workspace: &Workspace,
    tab: WorkspaceTab,
    overflow: bool,
    ctx: &Ctx,
) -> Html {
    let control = Tab::new(
        choice_name(tab, overflow),
        tab.title(ctx),
        typed_action_reference::<Select<SERVER>, String>(),
    );
    control.render(
        state.action_value(tab.key()),
        workspace.tabs.selected() == tab,
    )
}

fn responsive_desktop(workspace: &Workspace, ctx: &Context) -> bool {
    workspace.case.responsive
        && ctx.surface() == MountSurface::Native
        && ctx.platform() == Platform::Desktop
}

fn desktop_tabs<const SERVER: bool>(state: &Document, workspace: &Workspace, ctx: &Ctx) -> Html {
    let action = typed_action_reference::<Select<SERVER>, String>();
    let items = workspace
        .case
        .open
        .iter()
        .map(|tab| {
            let control = Tab::new(choice_name(*tab, false), tab.title(ctx), action.clone());
            NavigationTab::new(state.action_value(tab.key()), control)
        })
        .collect::<Vec<_>>();
    let more = Button::new(
        MORE,
        foundation_i18n::text!(ctx, "More tabs"),
        typed_action_reference::<More<SERVER>, String>(),
    )
    .with_value(state.action_value(""));
    Tabs::new(
        "workspace-tabs",
        state.action_value(workspace.tabs.selected().key()),
    )
    .render_responsive(&items, 1, (&more, workspace.menu_open))
}

fn compact_tabs<const SERVER: bool>(
    document: &Document,
    workspace: &Workspace,
    ctx: &Ctx,
    responsive_web: bool,
) -> (Html, Option<Html>) {
    let visible = if workspace.case.responsive && !responsive_web {
        1
    } else {
        workspace.case.visible
    };
    let (primary, overflow) = TabState::layout(workspace.case.open, visible);
    let primary = primary
        .iter()
        .map(|tab| choice::<SERVER>(document, workspace, *tab, false, ctx))
        .collect::<Vec<_>>();
    let mut tabs = SegmentedControl::new("workspace-tabs").render(primary);
    tabs.attributes.push((
        "a11y_label".into(),
        foundation_i18n::text!(ctx, "Workspace tabs").into(),
    ));
    let overflow = if responsive_web {
        &STANDARD[1..]
    } else {
        overflow
    };
    let hidden_menu = !workspace.menu_open;
    let menu = (!overflow.is_empty()).then(|| {
        let choices = overflow
            .iter()
            .map(|tab| choice::<SERVER>(document, workspace, *tab, true, ctx))
            .collect::<Vec<_>>();
        let more_label = foundation_i18n::text!(ctx, "More tabs");
        let more_button = Button::new(
            MORE,
            more_label.clone(),
            typed_action_reference::<More<SERVER>, String>(),
        )
        .with_value(document.action_value(""))
        .render(true);
        let mut overflow_control = SegmentedControl::new(MENU).render(choices);
        if let Some((_, axis)) = overflow_control
            .attributes
            .iter_mut()
            .find(|(key, _)| key.name() == Some("axis"))
        {
            *axis = "vertical".into();
        }
        overflow_control
            .attributes
            .push(("a11y_label".into(), more_label.into()));
        overflow_control.attributes.push((
            "hidden".into(),
            if hidden_menu { "true" } else { "false" }.into(),
        ));
        foundation_ui_runtime::html! {
            <Stack id="workspace-overflow">
                {more_button}
                {overflow_control}
            </Stack>
        }
    });
    (tabs, menu)
}

fn screen<const SERVER: bool>(
    document: &Document,
    workspace: &Workspace,
    render: &Context,
) -> Html {
    let ctx = render.inner();
    let adaptive = responsive_desktop(workspace, render);
    let responsive_web = workspace.case.responsive && render.surface() == MountSurface::Web;
    let active = workspace.tabs.selected();
    let hidden_notes = active != WorkspaceTab::Notes;
    let hidden_photos = active != WorkspaceTab::Photos;
    let hidden_other = !hidden_notes || !hidden_photos;
    let label = foundation_i18n::text!(ctx, "My notes");
    let mut notes = TextInput::new("workspace-notes-draft", label.clone()).render("");
    notes.attributes.extend([
        ("class".into(), "explorer-workspace-notes".into()),
        ("placeholder".into(), label.into()),
    ]);
    let count = foundation_i18n::text!(ctx, "Tab changes: {count}", count = workspace.changes);
    let title = workspace.case.title(ctx);
    let root_class = if responsive_web {
        "workspace-responsive explorer-story-screen"
    } else {
        "explorer-story-screen"
    };
    let (tabs, menu) = if adaptive {
        (desktop_tabs::<SERVER>(document, workspace, ctx), None)
    } else {
        compact_tabs::<SERVER>(document, workspace, ctx, responsive_web)
    };
    let navigation_title = NavigationTitle::new(
        "workspace-navigation",
        foundation_i18n::text!(ctx, "Workspace"),
    )
    .with_utility_classes("explorer-story-screen-title")
    .render();
    let show_catalog = Button::new(
        "show-catalog",
        foundation_i18n::text!(ctx, "Back to stories"),
        typed_action_reference::<Catalog<SERVER>, String>(),
    )
    .with_value(document.action_value(""))
    .render(true);
    let sheet_title = SheetTitle::new("workspace-heading", title).render();
    foundation_ui_runtime::html! {
        <Stack id="workspace-case" class={root_class} lang={document.locale().tag()} dir={document.locale().direction()}>
            {navigation_title}
            {crate::stories::explorer::catalog::live::story_control(document, workspace.case.name)}
            <Scroll>
                <Stack align="start" padding="20" spacing="18">
                    {show_catalog}
                    {sheet_title}
                    {tabs}{menu}
                    <Stack id={NOTES_PANEL} hidden={hidden_notes}><Text>My notes</Text>{notes}</Stack>
                    <Stack id={PHOTOS_PANEL} hidden={hidden_photos}><Text>My photos</Text></Stack>
                    <Stack id={OTHER_PANEL} hidden={hidden_other}><Text id="workspace-other-title">{active.title(ctx)}</Text></Stack>
                    <Text id={SELECTIONS}>{count}</Text>
                </Stack>
            </Scroll>
        </Stack>
    }
}

fn inactive() -> ErrorTrace<ActionError> {
    input_error("Open a workspace before selecting its tabs")
}

fn workspace(document: &Document) -> Result<&Workspace, ErrorTrace<ActionError>> {
    let CaseState::Workspace(workspace) = &document.case else {
        return Err(inactive());
    };
    Ok(workspace)
}

fn workspace_mut(document: &mut Document) -> Result<&mut Workspace, ErrorTrace<ActionError>> {
    let CaseState::Workspace(workspace) = &mut document.case else {
        return Err(inactive());
    };
    Ok(workspace)
}

pub(super) fn open<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
    case: WorkspaceCase,
) -> ActionResult {
    let guard = state.enter_route(document::NavRoute::Story(document::StoryRoute::Workspace(
        case.name,
    )));
    let previous = std::mem::replace(&mut state.case, CaseState::Workspace(Workspace::new(case)));
    let render = document::render_context(ctx, state);
    let current = match workspace(state) {
        Ok(current) => current,
        Err(error) => {
            state.case = previous;
            state.rollback_route(guard);
            return Err(error);
        }
    };
    let view = screen::<SERVER>(state, current, &render);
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

#[foundation_ui_runtime::view_defaults(name = "open_workspace")]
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
                .ok_or_else(|| input_error("Choose a registered workspace case"))?;
            if document::uses_mounted_updates::<SERVER>(ctx) {
                state.check_event(case.name, &event)?;
            }
            open::<SERVER>(ctx, state, case)
        })?
    }
}

fn refresh<const SERVER: bool>(ctx: &Context, state: &Document, names: &[&str]) -> ActionResult {
    let render = document::render_context(ctx, state);
    let view = screen::<SERVER>(state, workspace(state)?, &render);
    state
        .mounted_view()?
        .refresh(&render, ctx.receiver(), &view, names)
}

struct More<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "workspace_more_tabs")]
impl<const SERVER: bool> RenderPlatform for More<SERVER> {
    fn origin() -> Option<Origin> {
        Some(document::origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        document::with_state::<SERVER, _>(ctx, &event.input_value, |state, _| {
            state.check_event(MORE, &event)?;
            let workspace = workspace_mut(state)?;
            workspace.menu_open = !workspace.menu_open;
            let target = if responsive_desktop(workspace, ctx) {
                MORE
            } else {
                MENU
            };
            refresh::<SERVER>(ctx, state, &[target])
        })?
    }
}

struct Select<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "select_workspace_tab")]
impl<const SERVER: bool> RenderPlatform for Select<SERVER> {
    fn origin() -> Option<Origin> {
        Some(document::origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        document::with_state::<SERVER, _>(ctx, &event.input_value, |state, argument| {
            let workspace = workspace(state)?;
            let tab = workspace
                .case
                .open
                .iter()
                .copied()
                .find(|item| item.key() == argument)
                .ok_or_else(|| input_error("Choose an open workspace tab"))?;
            let selected = workspace.tabs.selected();
            let adaptive = responsive_desktop(workspace, ctx);
            let mount = state.mounted_view()?;
            let primary = choice_name(tab, false);
            let overflow = choice_name(tab, true);
            if !(mount.owns_event(&primary, &event)
                || (workspace.menu_open && mount.owns_event(&overflow, &event)))
            {
                return Err(input_error("The workspace control is no longer active"));
            }
            if selected == tab {
                if workspace.menu_open {
                    workspace_mut(state)?.menu_open = false;
                    return refresh::<SERVER>(ctx, state, &[if adaptive { MORE } else { MENU }]);
                }
                return Ok(());
            }
            let mut changed = vec![
                NOTES_PANEL.to_owned(),
                PHOTOS_PANEL.to_owned(),
                OTHER_PANEL.to_owned(),
                "workspace-other-title".to_owned(),
                SELECTIONS.to_owned(),
            ];
            changed.extend(
                [selected, tab]
                    .into_iter()
                    .flat_map(|tab| [choice_name(tab, false), choice_name(tab, true)])
                    .filter(|name| mount.contains(name)),
            );
            if adaptive {
                changed.push(MORE.to_owned());
            } else if mount.contains(MENU) {
                changed.push(MENU.to_owned());
            }
            let workspace = workspace_mut(state)?;
            if workspace.tabs.select(workspace.case.open, tab) {
                workspace.changes = workspace.changes.saturating_add(1);
            }
            workspace.menu_open = false;
            let names = changed.iter().map(String::as_str).collect::<Vec<_>>();
            refresh::<SERVER>(ctx, state, &names)
        })?
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    actions.register(Open::<SERVER>)?;
    actions.register(More::<SERVER>)?;
    actions.register(Select::<SERVER>)
}

/// Render the initial server frame for a workspace case.
///
/// # Errors
/// Return an error when the server document cannot be created or rendered.
#[cfg(not(target_family = "wasm"))]
pub fn initial_frame(ctx: &Context, case: WorkspaceCase) -> ActionResult {
    document::with_new_document(ctx, |state| open::<true>(ctx, state, case))?
}

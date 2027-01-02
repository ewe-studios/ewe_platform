//! Keep collection selection when its bounded visible page changes.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "The collection actions queue their frames immediately"
)]

use std::{borrow::Cow, num::NonZeroUsize};

use crate::{
    components::{Button, NavigationTitle, SheetTitle},
    shared::rows::Rows,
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

const VISIBLE: &str = "collection-visible";
const SELECTION: &str = "collection-selection";
const PAGE_SIZE: NonZeroUsize = NonZeroUsize::new(10).unwrap();

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Row {
    Number(u16),
    Inserted,
}

impl Row {
    fn key(self) -> String {
        match self {
            Self::Number(number) => format!("row-{number}"),
            Self::Inserted => "inserted".into(),
        }
    }

    fn name(self) -> String {
        format!("collection-{}", self.key())
    }

    fn title(self, ctx: &Ctx) -> Cow<'static, str> {
        match self {
            Self::Number(number) => foundation_i18n::text!(ctx, "Row {number}", number = number),
            Self::Inserted => foundation_i18n::text!(ctx, "Inserted row"),
        }
    }
}

/// A launchable collection case.
#[derive(Clone, Copy, Debug)]
pub struct CollectionCase {
    /// The stable case name used in routes and actions.
    pub name: &'static str,
    title: fn(&Ctx) -> Cow<'static, str>,
    empty: bool,
    insertion: bool,
}

impl CollectionCase {
    pub(super) fn title(self, ctx: &Ctx) -> Cow<'static, str> {
        (self.title)(ctx)
    }
}

/// All launchable collection story cases.
pub const CASES: &[CollectionCase] = &[
    CollectionCase {
        name: "collection-long",
        title: |ctx| foundation_i18n::text!(ctx, "Return to selected row 50"),
        empty: false,
        insertion: false,
    },
    CollectionCase {
        name: "collection-empty",
        title: |ctx| foundation_i18n::text!(ctx, "Read an empty collection"),
        empty: true,
        insertion: false,
    },
    CollectionCase {
        name: "collection-insert",
        title: |ctx| foundation_i18n::text!(ctx, "Find the same row after an insertion"),
        empty: false,
        insertion: true,
    },
];

#[derive(Clone, Debug)]
pub(super) struct Collection {
    case: CollectionCase,
    rows: Vec<Row>,
    page: Rows<Row>,
}

impl Collection {
    fn new(case: CollectionCase) -> Self {
        let rows = if case.empty {
            Vec::new()
        } else {
            (1..=100).map(Row::Number).collect()
        };
        let mut page = Rows::new(PAGE_SIZE);
        page.reveal(&rows, Row::Number(50));
        Self { case, rows, page }
    }
}

fn selection(collection: &Collection, ctx: &Ctx) -> Html {
    let label = match collection.page.selected() {
        Some(row) => foundation_i18n::text!(ctx, "Selected: {row}", row = row.title(ctx)),
        None => foundation_i18n::text!(ctx, "No row selected"),
    };
    foundation_ui_runtime::html! { <Text id={SELECTION}>{label}</Text> }
}

fn page<const SERVER: bool>(state: &Document, collection: &Collection, ctx: &Ctx) -> Html {
    let select_action = typed_action_reference::<Select<SERVER>, String>();
    let rows = collection
        .page
        .visible(&collection.rows)
        .iter()
        .map(|row| {
            let title = row.title(ctx);
            let name = row.name();
            let checked = collection.page.selected() == Some(*row);
            Button::new(name, title, select_action.clone())
                .with_selected(checked)
                .with_value(state.action_value(row.key()))
                .render(true)
        })
        .collect::<Vec<_>>();
    let empty = rows.is_empty().then(
        || foundation_ui_runtime::html! { <Text id="collection-empty-message">No rows</Text> },
    );
    foundation_ui_runtime::html! {
        <List id={VISIBLE} a11y_label="Collection rows" spacing="6">{rows}{empty}</List>
    }
}

fn screen<const SERVER: bool>(state: &Document, collection: &Collection, ctx: &Ctx) -> Html {
    let title = collection.case.title(ctx);
    let page = page::<SERVER>(state, collection, ctx);
    let selection = selection(collection, ctx);
    let navigate_action = typed_action_reference::<Navigate<SERVER>, String>();
    let nav_button = |id: &'static str, command: &'static str, label: Cow<'static, str>| {
        Button::new(id, label, navigate_action.clone())
            .with_value(state.action_value(command))
            .render(true)
    };
    let buttons = (!collection.case.empty).then(|| {
        let insertion = collection.case.insertion.then(|| {
            nav_button(
                "collection-insert-row",
                "insert-row",
                foundation_i18n::text!(ctx, "Insert an earlier row"),
            )
        });
        let first = nav_button(
            "collection-first",
            "first",
            foundation_i18n::text!(ctx, "First page"),
        );
        let back = nav_button(
            "collection-back",
            "back",
            foundation_i18n::text!(ctx, "Previous page"),
        );
        let next = nav_button(
            "collection-next",
            "next",
            foundation_i18n::text!(ctx, "Next page"),
        );
        let reveal = nav_button(
            "collection-reveal",
            "reveal",
            foundation_i18n::text!(ctx, "Show selected row"),
        );
        let move_next = nav_button(
            "collection-move",
            "move",
            foundation_i18n::text!(ctx, "Select next row"),
        );
        foundation_ui_runtime::html! {
            <Stack spacing="8">
                {first}{back}{next}{reveal}{move_next}{insertion}
            </Stack>
        }
    });
    let navigation_title = NavigationTitle::new(
        "collection-navigation",
        foundation_i18n::text!(ctx, "Collection"),
    )
    .with_utility_classes("explorer-story-screen-title")
    .render();
    let show_catalog = Button::new(
        "show-catalog",
        foundation_i18n::text!(ctx, "Back to stories"),
        typed_action_reference::<Catalog<SERVER>, String>(),
    )
    .with_utility_classes("explorer-detail-back")
    .with_value(state.action_value(""))
    .render(true);
    let sheet_title = SheetTitle::new("collection-heading", title)
        .with_utility_classes("explorer-detail-title")
        .render();
    foundation_ui_runtime::html! {
        <Stack id="collection-case" class="explorer-story-screen" lang={state.locale().tag()} dir={state.locale().direction()}>
            {navigation_title}
            {crate::stories::explorer::catalog::live::story_control(state, collection.case.name)}
            <Scroll>
                <Stack class="explorer-detail-flow" align="start" spacing="12">
                    {show_catalog}
                    {sheet_title}
                    {buttons}
                    {selection}
                    {page}
                </Stack>
            </Scroll>
        </Stack>
    }
}

fn inactive() -> ErrorTrace<ActionError> {
    input_error("Open a collection before using its rows")
}

fn collection(state: &Document) -> Result<&Collection, ErrorTrace<ActionError>> {
    let CaseState::Collection(collection) = &state.case else {
        return Err(inactive());
    };
    Ok(collection)
}

pub(super) fn open<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
    case: CollectionCase,
) -> ActionResult {
    let guard = state.enter_route(document::NavRoute::Story(document::StoryRoute::Collection(
        case.name,
    )));
    let previous = std::mem::replace(
        &mut state.case,
        CaseState::Collection(Collection::new(case)),
    );
    let render = document::render_context(ctx, state);
    let current = match collection(state) {
        Ok(current) => current,
        Err(error) => {
            state.case = previous;
            state.rollback_route(guard);
            return Err(error);
        }
    };
    let view = screen::<SERVER>(state, current, render.inner());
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

fn replace<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
    next: Collection,
) -> ActionResult {
    let render = document::render_context(ctx, state);
    let page = page::<SERVER>(state, &next, render.inner());
    let selection = selection(&next, render.inner());
    let mount = state.mount.as_mut().ok_or_else(inactive)?;
    mount.refresh(&render, ctx.receiver(), &selection, &[SELECTION])?;
    mount.replace_named(&render, ctx.receiver(), VISIBLE, &page, None::<&()>)?;
    state.case = CaseState::Collection(next);
    Ok(())
}

pub(super) struct Open<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "open_collection")]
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
                .ok_or_else(|| input_error("Choose a registered collection case"))?;
            if document::uses_mounted_updates::<SERVER>(ctx) {
                state.check_event(case.name, &event)?;
            }
            open::<SERVER>(ctx, state, case)
        })?
    }
}

struct Select<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "select_collection_row")]
impl<const SERVER: bool> RenderPlatform for Select<SERVER> {
    fn origin() -> Option<Origin> {
        Some(document::origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        document::with_state::<SERVER, _>(ctx, &event.input_value, |state, argument| {
            let current = collection(state)?;
            let row = current
                .page
                .visible(&current.rows)
                .iter()
                .copied()
                .find(|row| row.key() == argument)
                .ok_or_else(|| input_error("Choose a visible collection row"))?;
            let name = row.name();
            state.check_event(&name, &event)?;
            let mut next = current.clone();
            if !next.page.select(&next.rows, row) {
                return Ok(());
            }
            let render = document::render_context(ctx, state);
            let view = screen::<SERVER>(state, &next, render.inner());
            let previous = current.page.selected().map(Row::name);
            let mount = state.mounted_view()?;
            let names = [Some(SELECTION), Some(name.as_str()), previous.as_deref()]
                .into_iter()
                .flatten()
                .filter(|name| mount.contains(name))
                .collect::<Vec<_>>();
            mount.refresh(&render, ctx.receiver(), &view, &names)?;
            state.case = CaseState::Collection(next);
            Ok(())
        })?
    }
}

struct Navigate<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "navigate_collection")]
impl<const SERVER: bool> RenderPlatform for Navigate<SERVER> {
    fn origin() -> Option<Origin> {
        Some(document::origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        document::with_state::<SERVER, _>(ctx, &event.input_value, |state, command| {
            state.check_event(&format!("collection-{command}"), &event)?;
            let mut next = collection(state)?.clone();
            match command {
                "first" => next.page.first_page(),
                "back" => next.page.previous_page(),
                "next" => next.page.next_page(&next.rows),
                "reveal" => next.page.reveal_selection(&next.rows),
                "move" => next.page.select_next(&next.rows),
                "insert-row" if next.case.insertion => {
                    if !next.rows.contains(&Row::Inserted) {
                        next.rows.insert(0, Row::Inserted);
                    }
                }
                _ => return Err(input_error("Choose a registered collection action")),
            }
            replace::<SERVER>(ctx, state, next)
        })?
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    actions.register(Open::<SERVER>)?;
    actions.register(Select::<SERVER>)?;
    actions.register(Navigate::<SERVER>)
}

/// Render the initial server frame for a collection case.
///
/// # Errors
/// Return an error when the server document cannot be created or rendered.
#[cfg(not(target_family = "wasm"))]
pub fn initial_frame(ctx: &Context, case: CollectionCase) -> ActionResult {
    document::with_new_document(ctx, |state| open::<true>(ctx, state, case))?
}

pub(super) fn preview(case: CollectionCase, ctx: &Ctx) -> Html {
    let first = if case.insertion {
        foundation_i18n::text!(ctx, "Inserted row")
    } else {
        foundation_i18n::text!(ctx, "Row 49")
    };
    let selected = foundation_i18n::text!(ctx, "Selected: Row 50");
    let next = foundation_i18n::text!(ctx, "Row 51");
    if case.empty {
        return foundation_ui_runtime::html! {
            <Stack align="start" spacing="6">
                <Text>No rows</Text>
                <Text class="explorer-story-preview-hint">The collection is empty</Text>
            </Stack>
        };
    }
    foundation_ui_runtime::html! {
        <Stack align="start" spacing="4">
            <Text class="explorer-story-preview-hint">{first}</Text>
            <Text class="explorer-detail-primary">{selected}</Text>
            <Text class="explorer-story-preview-hint">{next}</Text>
        </Stack>
    }
}

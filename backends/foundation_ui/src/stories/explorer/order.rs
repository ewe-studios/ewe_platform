//! Preserve form drafts when the application validates and submits the quantity.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "The form actions queue their updates immediately"
)]

use std::{borrow::Cow, ops::RangeInclusive};

use crate::components::{Button, NavigationTitle, SheetTitle, TextInput};
use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_i18n::{NumberError, NumberFormat};
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{full_view_with_mount, template_types::Html, typed_action_reference, RenderPlatform},
};

use foundation_ui_wire::MountSurface;

use crate::stories::explorer::{
    catalog::Catalog,
    document::{self, input_error, CaseState, Document, Locale},
};

const CUSTOMER: &str = "customer-name";
const QUANTITY: &str = "order-quantity";
const FEEDBACK: &str = "quantity-feedback";
const RECEIPT: &str = "order-receipt";
const COUNT: &str = "accepted-order-count";

/// A launchable order form case.
#[derive(Clone, Copy, Debug)]
pub struct OrderCase {
    /// The stable case name used in routes and actions.
    pub name: &'static str,
    title: fn(&Ctx) -> Cow<'static, str>,
}

/// All launchable order form story cases.
pub const CASES: &[OrderCase] = &[
    OrderCase {
        name: "quantity-range",
        title: |ctx| foundation_i18n::text!(ctx, "Check a quantity range"),
    },
    OrderCase {
        name: "quantity-correction",
        title: |ctx| foundation_i18n::text!(ctx, "Submit a corrected quantity"),
    },
    OrderCase {
        name: "quantity-trailing-text",
        title: |ctx| foundation_i18n::text!(ctx, "Correct a quantity with extra text"),
    },
];

impl OrderCase {
    pub(super) fn title(self, ctx: &Ctx) -> Cow<'static, str> {
        (self.title)(ctx)
    }
}

#[derive(Debug)]
pub(super) struct Order {
    case: OrderCase,
    allowed: RangeInclusive<u64>,
    quantity: String,
    feedback: Option<NumberError>,
    accepted: Option<u64>,
}

impl Order {
    fn new(case: OrderCase) -> Self {
        Self {
            case,
            allowed: 1..=2_000,
            quantity: String::new(),
            feedback: None,
            accepted: None,
        }
    }

    fn quantity_hint(&self, ctx: &Ctx) -> Cow<'static, str> {
        let min = *self.allowed.start();
        let max = *self.allowed.end();
        foundation_i18n::text!(
            ctx,
            "Enter a quantity from {min} to {max}.",
            min = min,
            max = max
        )
    }

    fn set_quantity(&mut self, locale: Locale, draft: &str) {
        draft.clone_into(&mut self.quantity);
        let format = NumberFormat::for_locale(locale.tag());
        match format.parse_u64(draft, self.allowed.clone()) {
            Ok(quantity) => {
                self.feedback = None;
                self.accepted = Some(quantity);
            }
            Err(error) => self.feedback = Some(error),
        }
    }
}

fn feedback(order: &Order, ctx: &Ctx) -> Html {
    let min = *order.allowed.start();
    let max = *order.allowed.end();
    let help = match order.feedback {
        Some(NumberError::Empty | NumberError::Invalid) => {
            foundation_i18n::text!(ctx, "Quantity must contain a whole number.")
        }
        Some(NumberError::OutOfRange) => {
            foundation_i18n::text!(
                ctx,
                "Quantity must be between {min} and {max}.",
                min = min,
                max = max
            )
        }
        None => order.quantity_hint(ctx),
    };
    let receipt = order.accepted.map_or_else(
        || foundation_i18n::text!(ctx, "No order submitted"),
        |quantity| foundation_i18n::text!(ctx, "Order quantity: {quantity}", quantity = quantity),
    );
    let count = usize::from(order.accepted.is_some());
    let count = foundation_i18n::text!(ctx, "Accepted orders: {count}", count = count);
    foundation_ui_runtime::html! {
        <Stack id="order-feedback" spacing="6">
            <Text id={FEEDBACK}>{help}</Text>
            <Text id={RECEIPT}>{receipt}</Text>
            <Text id={COUNT}>{count}</Text>
        </Stack>
    }
}

fn screen<const SERVER: bool>(document: &Document, order: &Order, view: &Context) -> Html {
    let ctx = view.inner();
    let shell = if view.surface() == MountSurface::Native {
        "explorer-shell"
    } else {
        ""
    };
    let customer_label = foundation_i18n::text!(ctx, "Name");
    let quantity_label = foundation_i18n::text!(ctx, "Quantity");
    let mut customer = TextInput::new(CUSTOMER, customer_label.clone()).render("");
    let quantity = TextInput::new(QUANTITY, quantity_label.clone()).with_submit(if SERVER {
        typed_action_reference::<ServerSubmit, String>()
    } else {
        typed_action_reference::<LocalSubmit, String>()
    });
    let quantity = if SERVER {
        quantity.with_action_state()
    } else {
        quantity
    };
    let mut quantity = quantity.render(order.quantity.clone());
    crate::stories::explorer::catalog::sample_class(&mut customer, "explorer-detail-field");
    crate::stories::explorer::catalog::sample_class(&mut quantity, "explorer-detail-field");
    let title = order.case.title(ctx);
    let feedback = feedback(order, ctx);
    let navigation_title = NavigationTitle::new(
        "order-navigation",
        foundation_i18n::text!(ctx, "Order form"),
    )
    .with_utility_classes("explorer-case-heading")
    .render();
    let show_catalog = Button::new(
        "show-catalog",
        foundation_i18n::text!(ctx, "Back to stories"),
        typed_action_reference::<Catalog<SERVER>, String>(),
    )
    .with_utility_classes("explorer-detail-back")
    .with_value(document.action_value(""))
    .render(true);
    let sheet_title = SheetTitle::new("order-heading", title)
        .with_utility_classes("explorer-detail-title")
        .render();
    let submit_order = Button::passive("submit-order", foundation_i18n::text!(ctx, "Submit order"))
        .as_submit()
        .with_utility_classes("explorer-detail-primary")
        .render(true);
    foundation_ui_runtime::html! {
        <Stack id="order-case" class={shell} lang={document.locale().tag()} dir={document.locale().direction()}>
            {navigation_title}
            {crate::stories::explorer::catalog::live::story_control(document, order.case.name)}
            <Scroll class="explorer-results">
                <Stack id="quantity-form" class="explorer-detail" align="start">
                    {show_catalog}
                    {sheet_title}
                    <Stack class="explorer-detail-sample explorer-case-fields" align="start">
                        <Text class="explorer-detail-label">{customer_label}</Text>
                        {customer}
                        <Text class="explorer-detail-label">{quantity_label}</Text>
                        {quantity}
                        {feedback}
                        {submit_order}
                    </Stack>
                </Stack>
            </Scroll>
        </Stack>
    }
}

fn inactive() -> ErrorTrace<ActionError> {
    input_error("Open the order form before using its controls")
}

fn order(document: &mut Document) -> Result<&mut Order, ErrorTrace<ActionError>> {
    let CaseState::Order(order) = &mut document.case else {
        return Err(inactive());
    };
    Ok(order)
}

pub(super) fn open<const SERVER: bool>(
    context: &Context,
    document: &mut Document,
    case: OrderCase,
) -> ActionResult {
    let guard = document.enter_route(document::NavRoute::Story(document::StoryRoute::Order(
        case.name,
    )));
    let previous = std::mem::replace(&mut document.case, CaseState::Order(Order::new(case)));
    let render = document::render_context(context, document);
    let CaseState::Order(order) = &document.case else {
        document.case = previous;
        document.rollback_route(guard);
        return Err(inactive());
    };
    let view = screen::<SERVER>(document, order, &render);
    let signed = SERVER.then(|| document.action_value(case.name));
    match full_view_with_mount(&render, context.receiver(), &view, signed.as_ref()) {
        Ok(mount) => {
            document.mount = mount;
            Ok(())
        }
        Err(error) => {
            document.case = previous;
            document.rollback_route(guard);
            Err(error)
        }
    }
}

pub(super) struct Open<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "open_order")]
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
                .ok_or_else(|| input_error("Choose a registered form case"))?;
            if document::uses_mounted_updates::<SERVER>(ctx) {
                state.check_event(case.name, &event)?;
            }
            open::<SERVER>(ctx, state, case)
        })?
    }
}

fn submit<const SERVER: bool, T>(
    ctx: &Context,
    event: &Interaction<T>,
    token: &str,
) -> ActionResult {
    if event.event_name != "submit" {
        return Err(input_error("Use a submit event for the quantity"));
    }
    document::with_state::<SERVER, _>(ctx, token, |state, case| {
        state.check_event(QUANTITY, event)?;
        let render = document::render_context(ctx, state);
        let locale = state.locale();
        let order = order(state)?;
        if SERVER && order.case.name != case {
            return Err(inactive());
        }
        if order.accepted.is_some() {
            return Ok(());
        }
        order.set_quantity(locale, &event.input_value);
        let view = feedback(order, render.inner());
        state
            .mounted_view()?
            .refresh(&render, ctx.receiver(), &view, &[FEEDBACK, RECEIPT, COUNT])
    })?
}

struct LocalSubmit;
struct ServerSubmit;

#[foundation_ui_runtime::view_defaults(name = "submit_order")]
impl RenderPlatform for LocalSubmit {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        submit::<false, _>(ctx, &event, "")
    }
}

impl RenderPlatform for ServerSubmit {
    type State = String;
    type Input = String;
    const NAME: &'static str = "submit_order";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        submit::<true, _>(ctx, &event, &event.state)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    actions.register(Open::<SERVER>)?;
    if SERVER {
        actions.register(ServerSubmit)
    } else {
        actions.register(LocalSubmit)
    }
}

/// Render the initial server frame for an order case.
///
/// # Errors
/// Return an error when the server document cannot be created or rendered.
#[cfg(not(target_family = "wasm"))]
pub fn initial_frame(ctx: &Context, case: OrderCase) -> ActionResult {
    document::with_new_document(ctx, |state| open::<true>(ctx, state, case))?
}

pub(super) fn preview(case: OrderCase, ctx: &Ctx) -> Html {
    let value = match case.name {
        "quantity-range" => "12",
        "quantity-correction" => "4",
        _ => "4 units",
    };
    let label = foundation_i18n::text!(ctx, "Order quantity");
    let range = Order::new(case).quantity_hint(ctx);
    let mut draft =
        crate::components::TextInput::new(format!("story-quantity-{}", case.name), label.clone())
            .render_enabled(value, false);
    draft
        .attributes
        .push(("class".into(), "explorer-preview-field".into()));
    foundation_ui_runtime::html! {
        <Stack align="start" spacing="6">
            <Text>{label}</Text>
            {draft}
            <Text id={format!("story-quantity-hint-{}", case.name)} class="explorer-story-preview-hint">{range}</Text>
        </Stack>
    }
}

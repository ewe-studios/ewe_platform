//! Define the shared greeting form and its named updates.

use std::sync::{Mutex, PoisonError};

use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin},
    html,
    view::{full_view, place, template_types::Html, RenderPlatform, Target, ViewIds},
};
use foundation_ui_wire::PlacementKind;

#[path = "theme.rs"]
mod theme;
pub(crate) use theme::greeting_theme;

const FIELD: &str = "#name-input";
const LAYER: &str = "#greeting-layer";

#[derive(Default)]
struct FormState {
    invalid: bool,
    greeting: Option<String>,
}

pub(crate) struct GreetingView {
    state: Mutex<FormState>,
}

impl GreetingView {
    pub(crate) fn new() -> Self {
        Self {
            state: Mutex::new(FormState::default()),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, FormState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn render(&self, ctx: &Context) -> ActionResult {
        let state = self.lock();
        let field = self.field(state.invalid);
        let modal = state
            .greeting
            .as_deref()
            .map(|greeting| self.layer(greeting));
        full_view(ctx, ctx.receiver(), &self.page(field, modal), None::<&()>)
    }

    fn page(&self, field: Html, modal: Option<Html>) -> Html {
        html! {
            <Stack id="greeting-page" width="100%" height="100%" align="center"
                   class="bg-greeting-surface">
                <Stack id="greeting-form" width="300" align="stretch" spacing="12"
                       class="bg-greeting-shape p-greeting-gutter rounded-greeting-card">
                    <Text id="name-label" class="text-greeting-ink text-greeting-label">Name</Text>
                    {field}
                    <Stack id="form-gap" width="100%" height="12"></Stack>
                    <SubmitButton id="submit-button"
                                  class="text-greeting-surface bg-greeting-accent rounded-greeting-field">
                        Submit
                    </SubmitButton>
                </Stack>
                {modal}
            </Stack>
        }
    }

    fn field(&self, invalid: bool) -> Html {
        let border = if invalid {
            "border-greeting-error"
        } else {
            "border-greeting-neutral"
        };
        html! {
            <TextInput id="name-input" a11y_label="Name" class={border}
                       on:change={GreetingView} on:submit={GreetingView} />
        }
    }

    fn layer(&self, greeting: &str) -> Html {
        html! {
            <Overlay id="greeting-layer">
                <Modal id="greeting-modal" a11y_label="Greeting"
                       class="bg-greeting-surface p-greeting-gutter rounded-greeting-card">
                    <Stack id="greeting-content" align="stretch" spacing="12">
                        <Text id="greeting-text" class="text-greeting-ink text-greeting-body leading-greeting-body">
                            {greeting}
                        </Text>
                        <Button id="close-button" class="text-greeting-surface bg-greeting-accent rounded-greeting-field"
                                on:tap={GreetingView}>
                            Close
                        </Button>
                    </Stack>
                </Modal>
            </Overlay>
        }
    }

    fn update_field(&self, ctx: &Context, invalid: bool) -> ActionResult {
        place(
            ctx,
            ctx.receiver(),
            PlacementKind::Swap,
            Target::Named(FIELD.into()),
            None,
            Some(self.field(invalid)),
            None::<&()>,
        )
    }

    fn show_greeting(&self, ctx: &Context, greeting: &str) -> ActionResult {
        place(
            ctx,
            ctx.receiver(),
            PlacementKind::Append,
            Target::Named("#greeting-page".into()),
            None,
            Some(self.layer(greeting)),
            None::<&()>,
        )
    }

    fn close_greeting(&self, ctx: &Context) -> ActionResult {
        place(
            ctx,
            ctx.receiver(),
            PlacementKind::Remove,
            Target::Named(LAYER.into()),
            None,
            None,
            None::<&()>,
        )
    }
}

#[foundation_ui_runtime::view_defaults(name = "greeting_form")]
impl RenderPlatform for GreetingView {
    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    async fn web(&self, ctx: &Context, event: Interaction<(), String>) -> ActionResult {
        match event.event_name.as_str() {
            "" => self.render(ctx),
            "change" | "input" => {
                self.lock().invalid = false;
                // Keep the field mounted and return one named property update.
                self.update_field(ctx, false)
            }
            "submit" => {
                if event.input_value.is_empty() {
                    self.lock().invalid = true;
                    self.update_field(ctx, true)
                } else {
                    let greeting = format!("hello stranger, {}", event.input_value);
                    let was_open = {
                        let mut state = self.lock();
                        let was_open = state.greeting.is_some();
                        state.greeting = Some(greeting.clone());
                        was_open
                    };
                    if was_open {
                        place(
                            ctx,
                            ctx.receiver(),
                            PlacementKind::Swap,
                            Target::Named(LAYER.into()),
                            None,
                            Some(self.layer(&greeting)),
                            None::<&()>,
                        )
                    } else {
                        self.show_greeting(ctx, &greeting)
                    }
                }
            }
            "tap" | "click" => {
                if self.lock().greeting.take().is_some() {
                    self.close_greeting(ctx)
                } else {
                    Ok(())
                }
            }
            _ => Err(foundation_ui_runtime::view::LowerError::BadTarget.into()),
        }
    }
}

pub(crate) fn action_registry() -> (Ctx, ActionRegistry) {
    let ctx = Ctx::host();
    ctx.store(ViewIds::range(1, u32::MAX));
    let mut actions = ActionRegistry::new();
    actions
        .register(GreetingView::new())
        .expect("register the greeting form action");
    (ctx, actions)
}

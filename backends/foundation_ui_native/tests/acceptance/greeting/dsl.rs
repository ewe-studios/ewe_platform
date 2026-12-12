//! Define the steps for the greeting form.

use foundation_context::{ContextualAlias, Ctx};

use crate::protocol::{BorderState, FormObservation, GreetingProtocol};

pub(crate) struct GreetingDsl<'a, D> {
    driver: &'a mut D,
    name: ContextualAlias,
    observed: Option<FormObservation>,
}

impl<'a, D: GreetingProtocol> GreetingDsl<'a, D> {
    pub(crate) fn new(ctx: &Ctx, driver: &'a mut D) -> Self {
        Self {
            driver,
            name: ctx.alias("name"),
            observed: None,
        }
    }

    fn observe(&self) -> &FormObservation {
        self.observed.as_ref().expect("observe the greeting form")
    }

    pub(crate) async fn when_i_open_the_form(&mut self) {
        self.observed = Some(self.driver.open_and_observe().await);
    }

    pub(crate) fn then_i_see_an_empty_text_input_above_the_submit_button(&self) {
        let observed = self.observe();
        assert_eq!(observed.value, "", "The text input starts empty");
        assert!(
            observed.field_bottom < observed.button_top,
            "The text input is above the submit button: {observed:?}",
        );
    }

    pub(crate) async fn given_i_see_the_empty_text_input(&mut self) {
        self.when_i_open_the_form().await;
        let observed = self.observe();
        assert_eq!(observed.value, "", "The text input starts empty");
    }

    pub(crate) async fn when_i_click_the_submit_button(&mut self) {
        self.observed = Some(self.driver.submit_empty_and_observe().await);
    }

    pub(crate) fn then_i_see_a_red_border_around_the_input(&self) {
        assert_eq!(
            self.observe().border,
            BorderState::Error,
            "The empty input shows the red border",
        );
    }

    pub(crate) async fn given_i_see_a_red_border_around_the_empty_input(&mut self) {
        self.given_i_see_the_empty_text_input().await;
        self.when_i_click_the_submit_button().await;
        self.then_i_see_a_red_border_around_the_input();
    }

    pub(crate) async fn when_i_enter_a_nonempty_value_with_the_keyboard(&mut self) {
        self.observed = Some(self.driver.enter_and_observe(self.name.value()).await);
    }

    pub(crate) fn then_the_red_border_clears(&self) {
        assert_eq!(
            self.observe().border,
            BorderState::Neutral,
            "The keyboard text clears the red border",
        );
    }

    pub(crate) fn then_the_value_is_ready_to_submit(&self) {
        assert_eq!(
            self.observe().value,
            self.name.value(),
            "The typed value is present"
        );
    }

    pub(crate) async fn given_i_entered_a_nonempty_value_with_the_keyboard(&mut self) {
        self.when_i_open_the_form().await;
        self.when_i_enter_a_nonempty_value_with_the_keyboard().await;
    }

    pub(crate) async fn when_i_click_the_submit_button_for_the_value(&mut self) {
        self.observed = Some(self.driver.submit_and_observe().await);
    }

    pub(crate) fn then_i_see_the_greeting_in_a_modal(&self) {
        let expected = format!("hello stranger, {}", self.name.value());
        assert_eq!(
            self.observe().greeting.as_deref(),
            Some(expected.as_str()),
            "The modal shows the exact greeting",
        );
    }
}

//! Define the greeting fixture and its executable specification.

use crate::dsl::GreetingDsl;
use crate::protocol::GreetingProtocol;
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_context::Ctx;

pub(crate) mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

pub(crate) type PreparationError = Box<dyn std::error::Error + Send + Sync>;

pub(crate) trait PrepareGreeting {
    async fn prepare(&mut self) -> Result<(), PreparationError> {
        Ok(())
    }

    /// Release the host session after the last observation.
    async fn finish(&mut self) {}
}

pub(crate) struct HostFixture<D> {
    ctx: Ctx,
    driver: D,
}

impl<D: GreetingProtocol> HostFixture<D> {
    fn dsl(&mut self) -> GreetingDsl<'_, D> {
        GreetingDsl::new(&self.ctx, &mut self.driver)
    }
}

impl<D: Default + PrepareGreeting> AsyncFixture for HostFixture<D> {
    type ProtocolDriver = D;

    async fn setup() -> Self {
        Self {
            ctx: foundation_core::env::host(),
            driver: D::default(),
        }
    }

    async fn prepare(&mut self) -> Result<(), PreparationError> {
        self.driver.prepare().await
    }

    fn protocol_driver(&mut self) -> &mut D {
        &mut self.driver
    }

    async fn shutdown(mut self) {
        self.driver.finish().await;
    }
}

pub(crate) struct GreetingSpec<'a, D> {
    fixture: &'a mut HostFixture<D>,
}

#[specification(tests = greeting_cases, async_fixture)]
impl<'a, D> GreetingSpec<'a, D>
where
    D: GreetingProtocol,
{
    pub(crate) fn new(fixture: &'a mut HostFixture<D>) -> Self {
        Self { fixture }
    }

    #[scenario]
    #[valtron::test]
    pub async fn open_the_greeting_form(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.when_i_open_the_form().await;
        dsl.then_i_see_an_empty_text_input_above_the_submit_button();
    }

    #[scenario]
    #[valtron::test]
    pub async fn submit_an_empty_input(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_i_see_the_empty_text_input().await;
        dsl.when_i_click_the_submit_button().await;
        dsl.then_i_see_a_red_border_around_the_input();
    }

    #[scenario]
    #[valtron::test]
    pub async fn correct_the_empty_input(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_i_see_a_red_border_around_the_empty_input().await;
        dsl.when_i_enter_a_nonempty_value_with_the_keyboard().await;
        dsl.then_the_red_border_clears();
        dsl.then_the_value_is_ready_to_submit();
    }

    #[scenario]
    #[valtron::test]
    pub async fn submit_the_entered_value(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_i_entered_a_nonempty_value_with_the_keyboard()
            .await;
        dsl.when_i_click_the_submit_button_for_the_value().await;
        dsl.then_i_see_the_greeting_in_a_modal();
    }
}

pub(crate) use greeting_cases;

#[cfg(feature = "mobile-greeting-acceptance")]
#[path = "infra/drivers/android.rs"]
mod android_driver;
#[path = "infra/drivers/desktop.rs"]
mod desktop_driver;
#[cfg(feature = "mobile-greeting-acceptance")]
#[path = "infra/drivers/ios.rs"]
mod ios_driver;
#[cfg(feature = "mobile-greeting-acceptance")]
#[path = "infra/drivers/prepared_mobile.rs"]
mod prepared_mobile;
#[path = "infra/drivers/web.rs"]
mod web_driver;

use ewe_specs::{scenario, specification, AsyncFixture};

type PreparationError = Box<dyn std::error::Error + Send + Sync>;

trait PrepareGreeting {
    async fn prepare(&mut self) -> Result<(), PreparationError> {
        Ok(())
    }

    /// Release the host session after the last observation.
    async fn finish(&mut self) {}
}

pub(crate) struct HostFixture<D>(D);

impl<D: Default + PrepareGreeting> AsyncFixture for HostFixture<D> {
    type ProtocolDriver = D;

    async fn setup() -> Self {
        Self(D::default())
    }

    async fn prepare(&mut self) -> Result<(), PreparationError> {
        self.0.prepare().await
    }

    fn protocol_driver(&mut self) -> &mut D {
        &mut self.0
    }

    async fn shutdown(mut self) {
        self.0.finish().await;
        drop(self.0);
    }
}

struct GreetingSpec<'a, F: AsyncFixture> {
    fixture: &'a mut F,
}

#[specification(tests = greeting_cases, async_fixture)]
impl<'a, F> GreetingSpec<'a, F>
where
    F: AsyncFixture,
    F::ProtocolDriver: GreetingProtocol,
{
    fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    #[scenario]
    #[valtron::test]
    pub async fn open_the_greeting_form(&mut self) {
        let mut dsl = GreetingDsl::new(self.fixture.protocol_driver());
        dsl.when_i_open_the_form().await;
        dsl.then_i_see_an_empty_text_input_above_the_submit_button();
    }

    #[scenario]
    #[valtron::test]
    pub async fn submit_an_empty_input(&mut self) {
        let mut dsl = GreetingDsl::new(self.fixture.protocol_driver());
        dsl.given_i_see_the_empty_text_input().await;
        dsl.when_i_click_the_submit_button().await;
        dsl.then_i_see_a_red_border_around_the_input();
    }

    #[scenario]
    #[valtron::test]
    pub async fn correct_the_empty_input(&mut self) {
        let mut dsl = GreetingDsl::new(self.fixture.protocol_driver());
        dsl.given_i_see_a_red_border_around_the_empty_input().await;
        dsl.when_i_enter_a_nonempty_value_with_the_keyboard(ENTERED_VALUE)
            .await;
        dsl.then_the_red_border_clears();
        dsl.then_the_value_is_ready_to_submit(ENTERED_VALUE);
    }

    #[scenario]
    #[valtron::test]
    pub async fn submit_the_entered_value(&mut self) {
        let mut dsl = GreetingDsl::new(self.fixture.protocol_driver());
        dsl.given_i_entered_a_nonempty_value_with_the_keyboard(ENTERED_VALUE)
            .await;
        dsl.when_i_click_the_submit_button_for_the_value().await;
        dsl.then_i_see_the_greeting_in_a_modal(ENTERED_VALUE);
    }
}

type DesktopGreetingFixture = HostFixture<desktop_driver::DesktopGreetingDriver>;
#[cfg(not(feature = "greeting-desktop-only"))]
type BrowserGreetingFixture = HostFixture<web_driver::BrowserGreetingDriver>;

greeting_cases!(desktop, DesktopGreetingFixture);
#[cfg(not(feature = "greeting-desktop-only"))]
greeting_cases!(web, BrowserGreetingFixture);

#[cfg(feature = "mobile-greeting-acceptance")]
type IosGreetingFixture = HostFixture<ios_driver::IosGreetingDriver>;
#[cfg(feature = "mobile-greeting-acceptance")]
type AndroidGreetingFixture = HostFixture<android_driver::AndroidGreetingDriver>;

#[cfg(feature = "mobile-greeting-acceptance")]
greeting_cases!(ios, IosGreetingFixture);
#[cfg(feature = "mobile-greeting-acceptance")]
greeting_cases!(android, AndroidGreetingFixture);

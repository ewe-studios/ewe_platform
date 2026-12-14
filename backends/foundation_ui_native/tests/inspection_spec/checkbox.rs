//! Observe a real mixed checkbox through the host accessibility service.

use std::{process::Command, time::Duration};

use ewe_specs::{scenario, specification, Fixture};
use foundation_core::{env, valtron::timer::sleep_for};
use foundation_ui::gpui::inspection::{
    CheckboxState, DesktopApplication, DesktopError, ElementRole, ElementSelector,
    WindowObservation, WindowRequest, WindowStep,
};

mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

const CHECKBOX: &str = "all-files";
const OBSERVATION_TIMEOUT: Duration = Duration::from_secs(45);
const POLL_INTERVAL: Duration = Duration::from_millis(50);

struct CheckboxFixture {
    application: Option<DesktopApplication>,
}

impl CheckboxFixture {
    async fn open(&mut self) -> Result<(), DesktopError> {
        self.application = Some(
            DesktopApplication::launch(Command::new(env!(
                "CARGO_BIN_EXE_foundation-desktop-checkbox-fixture"
            )))
            .await?,
        );
        Ok(())
    }

    async fn observe(
        &mut self,
        window: Option<u64>,
        steps: Vec<WindowStep>,
        timeout: Duration,
    ) -> Result<WindowObservation, DesktopError> {
        let application = self
            .application
            .as_mut()
            .expect("Open the checkbox fixture before observing it");
        application
            .observe(WindowRequest {
                window,
                required: vec![ElementSelector {
                    id: CHECKBOX.into(),
                    role: ElementRole::Checkbox,
                    require_bounds: true,
                    border: None,
                }],
                steps,
                timeout_millis: u64::try_from(timeout.as_millis())
                    .expect("The fixture timeout fits in milliseconds")
                    .max(1),
                ..WindowRequest::default()
            })
            .await
    }

    async fn press_and_wait(&mut self, window: u64, expected: CheckboxState) {
        let ctx = env::host();
        let clock = ctx.clock();
        let deadline = clock.now() + OBSERVATION_TIMEOUT;
        let mut observation = self
            .observe(
                Some(window),
                vec![WindowStep::Press {
                    id: CHECKBOX.into(),
                }],
                OBSERVATION_TIMEOUT,
            )
            .await
            .expect("Press the checkbox once");

        loop {
            let actual = checkbox_state(&observation);
            if actual == expected {
                return;
            }
            let remaining = deadline.saturating_duration_since(clock.now());
            assert!(
                !remaining.is_zero(),
                "Expected checkbox state {expected:?}, last observed {actual:?}"
            );
            sleep_for(POLL_INTERVAL.min(remaining), &ctx).await;
            let remaining = deadline.saturating_duration_since(clock.now());
            assert!(
                !remaining.is_zero(),
                "Expected checkbox state {expected:?}, last observed {actual:?}"
            );
            observation = self
                .observe(Some(window), Vec::new(), remaining)
                .await
                .expect("Read the checkbox without pressing again");
        }
    }
}

fn checkbox_state(observation: &WindowObservation) -> CheckboxState {
    let checkbox = &observation.elements[CHECKBOX];
    assert_eq!(checkbox.text, "All files");
    checkbox
        .state
        .expect("The host observer returns the checkbox state")
}

impl Fixture for CheckboxFixture {
    type ProtocolDriver = Self;

    fn setup() -> Self {
        Self { application: None }
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        self
    }

    fn shutdown(self) {
        drop(self.application);
    }
}

struct CheckboxObservation<'a, F>(&'a mut F);

#[specification(tests = checkbox_state_tests, fixture)]
impl<'a, F: Fixture<ProtocolDriver = CheckboxFixture>> CheckboxObservation<'a, F> {
    fn new(fixture: &'a mut F) -> Self {
        Self(fixture)
    }

    #[scenario]
    #[valtron::test]
    async fn reports_mixed_checked_and_unchecked_values_from_the_host(&mut self) {
        let driver = self.0.protocol_driver();
        driver.open().await.expect("Launch the named checkbox");

        let initial = driver
            .observe(None, Vec::new(), OBSERVATION_TIMEOUT)
            .await
            .expect("Read the mixed checkbox state");
        assert_eq!(checkbox_state(&initial), CheckboxState::Indeterminate);

        driver
            .press_and_wait(initial.window, CheckboxState::Checked)
            .await;
        driver
            .press_and_wait(initial.window, CheckboxState::Unchecked)
            .await;
    }
}

checkbox_state_tests!(checkbox_observation, CheckboxFixture);

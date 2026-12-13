//! Observe the greeting form in a desktop window.

use std::{env, process::Command};

use foundation_mobile::inspection::classify_border_color;
use foundation_ui_native::infrastructure::testing::desktop::{
    DesktopForm, DesktopFormOptions, FormObservation as DesktopObservation,
};

use crate::{
    app,
    protocol::{BorderState, FormObservation, GreetingProtocol},
    spec::PrepareGreeting,
};

const FIELD: &str = "name-input";
const BUTTON: &str = "submit-button";
const GREETING: &str = "greeting-text";
const RED: [u8; 3] = [0xba, 0x1a, 0x1a];
const NEUTRAL: [u8; 3] = [0x77, 0x69, 0x85];

#[derive(Default)]
pub(crate) struct DesktopGreetingDriver {
    form: Option<DesktopForm<'static>>,
}

impl PrepareGreeting for DesktopGreetingDriver {}

impl GreetingProtocol for DesktopGreetingDriver {
    async fn open_and_observe(&mut self) -> FormObservation {
        assert!(self.form.is_none(), "start one desktop window per case");
        let (_, actions) = app::application::action_registry();
        let mut form = DesktopForm::launch(
            foundation_core::env::host(),
            FIELD,
            BUTTON,
            DesktopFormOptions {
                captures: env::var_os("EWE_GREETING_CAPTURES").map(Into::into),
                ..DesktopFormOptions::default()
            },
            actions,
            |endpoint| {
                let mut command = Command::new(env!("CARGO_BIN_EXE_foundation-desktop-greeting"));
                command.args(["--server", endpoint]);
                command
            },
        )
        .await
        .expect("Launch the greeting desktop process");
        let observed = form.open("open").await.expect("Observe the open form");
        self.form = Some(form);
        observe(observed)
    }

    async fn submit_empty_and_observe(&mut self) -> FormObservation {
        observe(
            self.form()
                .press("empty", Some(RED), None)
                .await
                .expect("Observe the empty submission"),
        )
    }

    async fn enter_and_observe(&mut self, value: &str) -> FormObservation {
        observe(
            self.form()
                .enter("value", value, Some(NEUTRAL))
                .await
                .expect("Observe the entered name"),
        )
    }

    async fn submit_and_observe(&mut self) -> FormObservation {
        observe(
            self.form()
                .press("greeting", None, Some(GREETING))
                .await
                .expect("Observe the submitted greeting"),
        )
    }
}

impl DesktopGreetingDriver {
    fn form(&mut self) -> &mut DesktopForm<'static> {
        self.form.as_mut().expect("Open the greeting form")
    }
}

fn observe(observed: DesktopObservation) -> FormObservation {
    let border = observed
        .border
        .and_then(|pixel| classify_border_color(pixel, &[(BorderState::Error, RED)]))
        .unwrap_or(BorderState::Neutral);
    FormObservation {
        value: observed.value,
        field_bottom: observed.field_bottom,
        button_top: observed.button_top,
        border,
        greeting: observed.result,
    }
}

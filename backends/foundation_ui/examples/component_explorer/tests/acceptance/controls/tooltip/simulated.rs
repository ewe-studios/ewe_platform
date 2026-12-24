//! Run the Tooltip acceptance suite through the simulated desktop host.

#[path = "dsl.rs"]
mod dsl;
#[path = "protocol.rs"]
mod protocol;
#[path = "spec.rs"]
mod spec;

mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

use std::future::{ready, Future};

use ewe_specs::AsyncFixture;
use foundation_ui_native::desktop::HeadlessDesktop;
use protocol::{ButtonObservation, TooltipProtocol};
use spec::{cases, TooltipSpec};

use super::{click_named, HeadlessSession};

const REMOVE: &str = "tooltip-remove";
const RESTORE: &str = "tooltip-restore";

struct Fixture<const SERVER: bool>(Option<HeadlessSession>);
type Local = Fixture<false>;
type Server = Fixture<true>;

cases!(desktop_local, Local);
cases!(desktop_in_process_server, Server);

impl<const SERVER: bool> AsyncFixture for Fixture<SERVER> {
    type ProtocolDriver = Self;

    fn setup() -> impl Future<Output = Self> {
        ready(Self(None))
    }

    async fn prepare(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.0 = Some(
            HeadlessSession::open(SERVER, 1141., 1399., false, |host| {
                assert!(host.enter_named("catalog-components"), "Open Components");
                assert!(host.enter_named("Tooltip"), "Open Tooltip");
                host.redraw();
            })
            .await,
        );
        Ok(())
    }

    fn protocol_driver(&mut self) -> &mut Self {
        self
    }

    fn shutdown(mut self) -> impl Future<Output = ()> {
        if let Some(session) = self.0.take() {
            session.close();
        }
        ready(())
    }
}

fn observe_button(app: &HeadlessDesktop, visible: &str, absent: &str) -> ButtonObservation {
    assert!(
        app.named_bounds(absent).is_none(),
        "Expected {absent} to stay absent"
    );
    let bounds = app
        .named_bounds(visible)
        .unwrap_or_else(|| panic!("Measure {visible}"));
    let label = app
        .hidden_text(visible)
        .unwrap_or_else(|| panic!("Read {visible}"));
    ButtonObservation {
        label,
        width: bounds.size.width.into(),
        height: bounds.size.height.into(),
    }
}

impl<const SERVER: bool> TooltipProtocol for Fixture<SERVER> {
    fn open_and_observe(&mut self) -> impl Future<Output = ButtonObservation> {
        let session = self.0.as_ref().expect("Open the Tooltip fixture");
        ready(session.run(|app| observe_button(app, REMOVE, RESTORE)))
    }

    fn remove_and_observe(&mut self) -> impl Future<Output = ButtonObservation> {
        let session = self.0.as_ref().expect("Open the Tooltip fixture");
        ready(session.run(|app| {
            click_named(app, REMOVE, Some("tooltip-button-heading"));
            observe_button(app, RESTORE, REMOVE)
        }))
    }

    fn restore_and_observe(&mut self) -> impl Future<Output = ButtonObservation> {
        let session = self.0.as_ref().expect("Open the Tooltip fixture");
        ready(session.run(|app| {
            click_named(app, RESTORE, Some("tooltip-button-heading"));
            observe_button(app, REMOVE, RESTORE)
        }))
    }
}

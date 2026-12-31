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

use std::{
    future::{ready, Future},
    sync::mpsc,
    thread,
};

use ewe_specs::AsyncFixture;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use protocol::{ButtonObservation, TooltipProtocol};
use spec::{cases, TooltipSpec};

use super::click_named;
use crate::simulated_owned_outcomes::FrameCatalog;

const REMOVE: &str = "tooltip-remove";
const RESTORE: &str = "tooltip-restore";

type SessionTask = Box<dyn FnOnce(&mut HeadlessDesktop) + Send>;

struct TooltipSession {
    tx: Option<mpsc::Sender<SessionTask>>,
    handle: Option<thread::JoinHandle<()>>,
}

impl TooltipSession {
    async fn open(server: bool) -> Self {
        let mut catalog = FrameCatalog::setup(server).await;
        catalog.tap("catalog-components").await;
        catalog.tap("Tooltip").await;
        let (view, core) = catalog.into_view();
        let (tx, rx) = mpsc::channel::<SessionTask>();
        let (ready_tx, ready_rx) = mpsc::channel::<()>();
        let handle = thread::Builder::new()
            .name("tooltip-headless".to_owned())
            .spawn(move || {
                let theme = crate::native_theme().expect("Load the Explorer theme");
                let assets = crate::launch_assets();
                let mut host = HeadlessDesktop::open_with_launch(
                    view,
                    Some(core),
                    size(px(1141.), px(1399.)),
                    theme,
                    &assets,
                    !server,
                );
                host.set_reduce_motion(true);
                host.redraw();
                let _ = ready_tx.send(());
                while let Ok(task) = rx.recv() {
                    task(&mut host);
                }
            })
            .expect("Start the Tooltip headless desktop thread");
        ready_rx.recv().expect("Wait for the Tooltip desktop setup");
        Self {
            tx: Some(tx),
            handle: Some(handle),
        }
    }

    fn run<R: Send + 'static>(
        &self,
        f: impl FnOnce(&mut HeadlessDesktop) -> R + Send + 'static,
    ) -> R {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .as_ref()
            .expect("Tooltip session is open")
            .send(Box::new(move |host| {
                let _ = reply_tx.send(f(host));
            }))
            .expect("Send task to Tooltip desktop thread");
        reply_rx
            .recv()
            .expect("Receive result from Tooltip desktop thread")
    }

    fn close(mut self) {
        self.tx.take();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for TooltipSession {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

struct Fixture<const SERVER: bool>(Option<TooltipSession>);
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
        self.0 = Some(TooltipSession::open(SERVER).await);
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

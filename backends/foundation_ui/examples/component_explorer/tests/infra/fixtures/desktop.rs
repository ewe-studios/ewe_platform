use ewe_specs::AsyncFixture;
use std::future::{ready, Future};

use crate::infra::DesktopDriver;

pub(crate) struct DesktopFixture<const SIGNED: bool>(DesktopDriver);

pub(crate) type LocalDesktopFixture = DesktopFixture<false>;
pub(crate) type SignedDesktopFixture = DesktopFixture<true>;

impl<const SIGNED: bool> AsyncFixture for DesktopFixture<SIGNED> {
    type ProtocolDriver = DesktopDriver;

    fn setup() -> impl Future<Output = Self> {
        ready(Self(DesktopDriver::new()))
    }

    async fn prepare(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.0.prepare::<SIGNED>().await
    }

    fn protocol_driver(&mut self) -> &mut DesktopDriver {
        &mut self.0
    }

    async fn shutdown(mut self) {
        self.0.finish().await.expect("Stop the desktop fixture");
    }
}

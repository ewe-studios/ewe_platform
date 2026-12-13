//! The fixtures that bind a Hello host to its driver.

use ewe_specs::AsyncFixture;
use foundation_ui_native::infrastructure::testing::RemoteApplication;

use crate::infra::drivers::server::RemoteHelloDriver;

pub(crate) type PreparationError = Box<dyn std::error::Error + Send + Sync>;

pub(crate) trait PrepareHello {
    async fn prepare(&mut self) -> Result<(), PreparationError> {
        Ok(())
    }
}

pub(crate) struct HostFixture<D>(D);

impl<D: Default + PrepareHello> AsyncFixture for HostFixture<D> {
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

    async fn shutdown(self) {
        drop(self.0);
    }
}

pub(crate) struct ServerHelloFixture<A: RemoteApplication>(pub(crate) RemoteHelloDriver<A>);

impl<A: RemoteApplication + PrepareHello> AsyncFixture for ServerHelloFixture<A> {
    type ProtocolDriver = RemoteHelloDriver<A>;

    async fn setup() -> Self {
        Self(RemoteHelloDriver::default())
    }

    async fn prepare(&mut self) -> Result<(), PreparationError> {
        self.0.prepare().await
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.0
    }

    async fn shutdown(self) {
        self.0.shutdown().await;
    }
}

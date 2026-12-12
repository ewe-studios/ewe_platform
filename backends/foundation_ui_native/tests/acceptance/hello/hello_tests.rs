#[path = "infra/drivers/desktop.rs"]
mod desktop_driver;
#[path = "shared.rs"]
mod shared;

mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

mod protocol;
#[path = "infra/drivers/server.rs"]
mod server_driver;
use foundation_ui_native::test_infrastructure::RemoteApplication;
use protocol::{HelloObservation, HelloProtocol, RemoteHelloProtocol, RemoteObservation};

use ewe_specs::{scenario, specification, AsyncFixture};
use server_driver::RemoteHelloDriver;

struct HelloDsl<'a, D> {
    driver: &'a mut D,
    observed: Option<HelloObservation>,
}

impl<'a, D: HelloProtocol> HelloDsl<'a, D> {
    fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            observed: None,
        }
    }

    async fn when_i_open_it(&mut self) {
        self.observed = Some(self.driver.open_and_observe().await);
    }

    fn then_i_see_in_the_view(&self, text: &str) {
        let observed = self.observed.as_ref().expect("observe the open view");
        assert_eq!(observed.text, text);
    }

    fn then_i_see_in_the_window(&self, text: &str) {
        self.then_i_see_in_the_view(text);
        let observed = self.observed.as_ref().expect("observe the open view");
        assert!(observed.native_window, "open a real desktop window");
    }
}

type PreparationError = Box<dyn std::error::Error + Send + Sync>;

trait PrepareHello {
    async fn prepare(&mut self) -> Result<(), PreparationError> {
        Ok(())
    }
}

struct HostFixture<D>(D);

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

struct DesktopHelloSpec<'a, F: AsyncFixture> {
    fixture: &'a mut F,
}

#[specification(tests = desktop_hello_tests, async_fixture)]
impl<'a, F> DesktopHelloSpec<'a, F>
where
    F: AsyncFixture,
    F::ProtocolDriver: HelloProtocol,
{
    fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    #[scenario]
    #[valtron::test]
    pub async fn open_the_shared_view_in_a_real_desktop_window(&mut self) {
        let mut dsl = HelloDsl::new(self.fixture.protocol_driver());
        dsl.when_i_open_it().await;
        dsl.then_i_see_in_the_window("hello");
    }
}

impl Default for desktop_driver::DesktopDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl PrepareHello for desktop_driver::DesktopDriver {}

type DesktopHelloFixture = HostFixture<desktop_driver::DesktopDriver>;

struct RemoteHelloDsl<'a, D> {
    driver: &'a mut D,
    next_greeting: Option<String>,
    initial: Option<RemoteObservation>,
    updated: Option<RemoteObservation>,
}

impl<'a, D: RemoteHelloProtocol> RemoteHelloDsl<'a, D> {
    fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            next_greeting: None,
            initial: None,
            updated: None,
        }
    }

    async fn given_the_server_greeting_starts_at_and_later_changes_to(
        &mut self,
        initial: &str,
        update: &str,
    ) {
        self.driver.configure_service(initial).await;
        self.next_greeting = Some(update.to_owned());
    }

    async fn when_i_open_the_combined_demo(&mut self) {
        self.initial = Some(self.driver.open_and_observe().await);
    }

    fn then_i_see_the_local_greeting_above_the_server_greeting(&self, local: &str, text: &str) {
        let observed = self.initial.as_ref().expect("open the server demo");
        assert_eq!(observed.server_text, text);
        assert_eq!(observed.local_text, local);
        assert!(observed.local_top < observed.server_top);
        assert!(!observed.session.is_empty(), "observe the open host");
    }

    async fn when_the_server_publishes_its_next_greeting(&mut self) {
        let greeting = self.next_greeting.take().expect("supply the next greeting");
        self.updated = Some(self.driver.publish_and_observe(&greeting).await);
    }

    fn then_i_see_the_updated_server_greeting_below_the_same_local_greeting(
        &self,
        local: &str,
        text: &str,
    ) {
        let initial = self.initial.as_ref().expect("open the server demo");
        let updated = self.updated.as_ref().expect("observe the server update");
        assert_eq!(updated.server_text, text);
        assert_eq!(updated.local_text, local);
        assert_eq!(updated.local_text, initial.local_text);
        assert!(updated.local_top < updated.server_top);
        assert_eq!(updated.session, initial.session);
    }
}

struct ServerHelloSpec<'a, F> {
    fixture: &'a mut F,
}

#[specification(tests = server_hello_tests, async_fixture)]
impl<'a, F> ServerHelloSpec<'a, F>
where
    F: AsyncFixture,
    F::ProtocolDriver: RemoteHelloProtocol,
{
    fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    #[scenario]
    #[valtron::test]
    pub async fn see_the_server_greeting_change_in_the_open_view(&mut self) {
        let mut dsl = RemoteHelloDsl::new(self.fixture.protocol_driver());
        dsl.given_the_server_greeting_starts_at_and_later_changes_to(
            "hello from the server",
            "hello from the live stream",
        )
        .await;
        dsl.when_i_open_the_combined_demo().await;
        dsl.then_i_see_the_local_greeting_above_the_server_greeting(
            "hello",
            "hello from the server",
        );
        dsl.when_the_server_publishes_its_next_greeting().await;
        dsl.then_i_see_the_updated_server_greeting_below_the_same_local_greeting(
            "hello",
            "hello from the live stream",
        );
    }
}

struct ServerHelloFixture<A: RemoteApplication>(RemoteHelloDriver<A>);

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

type CombinedDesktopFixture = ServerHelloFixture<desktop_driver::RemoteDesktopDriver>;

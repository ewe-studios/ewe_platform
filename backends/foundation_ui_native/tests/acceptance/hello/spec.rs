//! The Hello executable specification and its case macros.

pub(crate) mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

use crate::dsl::{HelloDsl, RemoteHelloDsl};
use crate::protocol::{HelloProtocol, RemoteHelloProtocol};
use ewe_specs::{scenario, specification, AsyncFixture};

pub(crate) struct DesktopHelloSpec<'a, F: AsyncFixture> {
    fixture: &'a mut F,
}

#[specification(tests = desktop_hello_cases, async_fixture)]
impl<'a, F> DesktopHelloSpec<'a, F>
where
    F: AsyncFixture,
    F::ProtocolDriver: HelloProtocol,
{
    pub(crate) fn new(fixture: &'a mut F) -> Self {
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

pub(crate) struct SharedHelloSpec<'a, F: AsyncFixture> {
    fixture: &'a mut F,
}

#[specification(tests = shared_hello_cases, async_fixture)]
impl<'a, F> SharedHelloSpec<'a, F>
where
    F: AsyncFixture,
    F::ProtocolDriver: HelloProtocol,
{
    pub(crate) fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    #[scenario]
    #[valtron::test]
    pub async fn open_the_same_view_on_web_ios_and_android(&mut self) {
        let mut dsl = HelloDsl::new(self.fixture.protocol_driver());
        dsl.when_i_open_it().await;
        dsl.then_i_see_in_the_view("hello");
    }
}

pub(crate) struct ServerHelloSpec<'a, F> {
    fixture: &'a mut F,
}

#[specification(tests = server_hello_cases, async_fixture)]
impl<'a, F> ServerHelloSpec<'a, F>
where
    F: AsyncFixture,
    F::ProtocolDriver: RemoteHelloProtocol,
{
    pub(crate) fn new(fixture: &'a mut F) -> Self {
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

pub(crate) use desktop_hello_cases;
pub(crate) use server_hello_cases;
pub(crate) use shared_hello_cases;

macro_rules! hello_cases {
    (desktop, $fixture:ty) => {
        $crate::spec::desktop_hello_cases!(desktop, $fixture);
    };
    (web, $fixture:ty) => {
        $crate::spec::shared_hello_cases!(web, $fixture);
    };
    (ios, $fixture:ty) => {
        $crate::spec::shared_hello_cases!(ios, $fixture);
    };
    (android, $fixture:ty) => {
        $crate::spec::shared_hello_cases!(android, $fixture);
    };
}

macro_rules! server_cases {
    ($module:ident, $fixture:ty) => {
        $crate::spec::server_hello_cases!($module, $fixture);
    };
}

pub(crate) use hello_cases;
pub(crate) use server_cases;

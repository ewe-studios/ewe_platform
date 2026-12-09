//! Open one Foundation view through each approved rendering host.

#[path = "infra/drivers/android.rs"]
mod android_driver;
#[path = "infra/drivers/desktop.rs"]
mod desktop_driver;
#[path = "ios.rs"]
mod ios_driver;
#[path = "shared.rs"]
mod shared;
#[path = "infra/drivers/web.rs"]
mod web_driver;

mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

mod protocol;
#[path = "infra/stubs/server_stub.rs"]
mod server_stub;
use protocol::{HelloObservation, HelloProtocol, RemoteHelloProtocol, RemoteObservation};
use shared::hello_theme;

use ewe_specs::{scenario, specification, Fixture};
use foundation_netio::shared::http::{RequestDescriptor, SimpleMethod};
use foundation_ui_native::NativePlatform;
use foundation_ui_wire::{read_frame, PlacementKind, WireLimits};
use shared::HelloSurface;

trait RendererHost {
    const SURFACE: HelloSurface;
}

impl RendererHost for web_driver::BrowserHelloDriver {
    const SURFACE: HelloSurface = HelloSurface::Browser;
}

impl RendererHost for ios_driver::IosDriver {
    const SURFACE: HelloSurface = HelloSurface::Native(NativePlatform::Ios);
}

impl RendererHost for android_driver::AndroidDriver {
    const SURFACE: HelloSurface = HelloSurface::Native(NativePlatform::Android);
}

impl RendererHost for desktop_driver::DesktopDriver {
    const SURFACE: HelloSurface = HelloSurface::Native(NativePlatform::Desktop);
}

struct HelloDsl<'a, D> {
    driver: &'a mut D,
    frames: Vec<u8>,
    observed: Option<HelloObservation>,
}

impl<'a, D: HelloProtocol + RendererHost> HelloDsl<'a, D> {
    fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            frames: Vec::new(),
            observed: None,
        }
    }

    async fn given_i_define_one_view_that_says(&mut self, text: &str) {
        self.prepare_shared_view().await;
        assert_eq!(self.shared_text(), text);
    }

    async fn given_i_use_the_same_view_as_my_desktop_application(&mut self) {
        self.prepare_shared_view().await;
        if !self.frames.is_empty() {
            assert_ne!(self.shared_text(), "");
        }
    }

    async fn prepare_shared_view(&mut self) {
        if let HelloSurface::Native(platform) = D::SURFACE {
            self.frames = shared::define(platform).await;
        }
    }

    fn shared_text(&self) -> &str {
        let frame = read_frame(&self.frames, &WireLimits::default())
            .expect("the shared view produces a valid Foundation frame");
        let placements = frame
            .kind_as_frame_message()
            .and_then(|message| message.messages())
            .expect("the shared view produces a frame message");
        let mut text = placements
            .iter()
            .filter_map(|message| message.operation()?.ui_as_place())
            .filter(|place| place.kind() == PlacementKind::FullView)
            .filter_map(|place| place.operations())
            .flat_map(|operations| operations.iter())
            .filter_map(|operation| operation.ui_as_set_text()?.text());
        let value = text.next().expect("the shared full view sets text");
        assert!(text.next().is_none(), "the shared view sets one text value");
        value
    }

    async fn when_i_open_it_on_desktop(&mut self) {
        self.when_i_open_it_on(HelloSurface::Native(NativePlatform::Desktop))
            .await;
    }

    async fn when_i_open_it_on(&mut self, target: HelloSurface) {
        assert_eq!(D::SURFACE, target);
        self.observed = Some(self.driver.open_and_observe(&self.frames).await);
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

trait HelloFixture: Fixture {
    fn target(&self) -> HelloSurface;
}

struct HostFixture<D>(D);

impl<D: Default + RendererHost> HelloFixture for HostFixture<D> {
    fn target(&self) -> HelloSurface {
        D::SURFACE
    }
}

impl<D: Default> Fixture for HostFixture<D> {
    type ProtocolDriver = D;

    fn setup() -> Self {
        Self(D::default())
    }

    fn protocol_driver(&mut self) -> &mut D {
        &mut self.0
    }

    fn shutdown(self) {
        drop(self.0);
    }
}

struct DesktopHelloSpec<'a, F: Fixture> {
    fixture: &'a mut F,
}

#[specification(tests = desktop_hello_tests, fixture)]
impl<'a, F> DesktopHelloSpec<'a, F>
where
    F: HelloFixture,
    F::ProtocolDriver: HelloProtocol + RendererHost,
{
    fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    #[scenario]
    #[valtron::test]
    pub async fn open_the_shared_view_in_a_real_desktop_window(&mut self) {
        let mut dsl = HelloDsl::new(self.fixture.protocol_driver());
        dsl.given_i_define_one_view_that_says("hello").await;
        dsl.when_i_open_it_on_desktop().await;
        dsl.then_i_see_in_the_window("hello");
    }
}

struct SharedHelloSpec<'a, F: Fixture> {
    fixture: &'a mut F,
}

#[specification(tests = shared_hello_tests, fixture)]
impl<'a, F> SharedHelloSpec<'a, F>
where
    F: HelloFixture,
    F::ProtocolDriver: HelloProtocol + RendererHost,
{
    fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    #[scenario]
    #[valtron::test]
    pub async fn open_the_same_view_on_web_ios_and_android(&mut self) {
        let target = self.fixture.target();
        let mut dsl = HelloDsl::new(self.fixture.protocol_driver());
        dsl.given_i_use_the_same_view_as_my_desktop_application()
            .await;
        dsl.when_i_open_it_on(target).await;
        dsl.then_i_see_in_the_view("hello");
    }
}

impl Default for ios_driver::IosDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for android_driver::AndroidDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for desktop_driver::DesktopDriver {
    fn default() -> Self {
        Self::new()
    }
}

type BrowserHelloFixture = HostFixture<web_driver::BrowserHelloDriver>;
type IosHelloFixture = HostFixture<ios_driver::IosDriver>;
type AndroidHelloFixture = HostFixture<android_driver::AndroidDriver>;
type DesktopHelloFixture = HostFixture<desktop_driver::DesktopDriver>;

shared_hello_tests!(web, BrowserHelloFixture);
shared_hello_tests!(ios, IosHelloFixture);
shared_hello_tests!(android, AndroidHelloFixture);
desktop_hello_tests!(desktop, DesktopHelloFixture);

trait RemoteHost: Default + RemoteHelloProtocol {
    const INITIAL_ENDPOINT: &'static str = "/initial";
    const HOLD_INITIAL: bool = false;

    fn driver(_server: &server_stub::Stub) -> Self {
        Self::default()
    }
}

impl RemoteHost for web_driver::RemoteBrowserDriver {
    const INITIAL_ENDPOINT: &'static str = "/";
}

impl RemoteHost for ios_driver::RemoteIosDriver {}
impl RemoteHost for android_driver::RemoteAndroidDriver {}

impl RemoteHost for desktop_driver::RemoteDesktopDriver {
    const HOLD_INITIAL: bool = true;

    #[cfg(target_os = "macos")]
    fn driver(server: &server_stub::Stub) -> Self {
        Self::with_release(server.release_after_splash())
    }
}

struct ServerFixture<D> {
    driver: D,
    server: Option<server_stub::Stub>,
}

impl<D: Default> Fixture for ServerFixture<D> {
    type ProtocolDriver = D;

    fn setup() -> Self {
        Self {
            driver: D::default(),
            server: None,
        }
    }

    fn protocol_driver(&mut self) -> &mut D {
        &mut self.driver
    }

    fn shutdown(self) {
        drop(self.driver);
        drop(self.server);
    }
}

trait RemoteFixture: Fixture {
    fn parts(&mut self) -> (&mut Self::ProtocolDriver, &mut Option<server_stub::Stub>);
}

impl<D: Default> RemoteFixture for ServerFixture<D> {
    fn parts(&mut self) -> (&mut D, &mut Option<server_stub::Stub>) {
        (&mut self.driver, &mut self.server)
    }
}

struct RemoteHelloDsl<'a, D> {
    driver: &'a mut D,
    server: &'a mut Option<server_stub::Stub>,
    initial: Option<RemoteObservation>,
    updated: Option<RemoteObservation>,
    requests_before_update: Vec<RequestDescriptor>,
    update: Option<(
        foundation_wasm_ui::server::LiveTx,
        Vec<foundation_ui_wire::MessageT>,
    )>,
}

impl<'a, D: RemoteHost> RemoteHelloDsl<'a, D> {
    fn new(driver: &'a mut D, server: &'a mut Option<server_stub::Stub>) -> Self {
        Self {
            driver,
            server,
            initial: None,
            updated: None,
            requests_before_update: Vec::new(),
            update: None,
        }
    }

    async fn given_the_server_greeting_starts_at_and_later_changes_to(
        &mut self,
        initial: &str,
        update: &str,
    ) {
        use shared::application::{document, greeting_update, OpenHello, LIVE_ROUTE, STREAM_ID};

        let ctx = foundation_context::Ctx::host();
        ctx.store(foundation_ui_runtime::view::ViewIds::range(1, u32::MAX));
        let initial_view = OpenHello {
            server: Some((initial, "alternate-greeting-card")),
        }
        .view();
        let document = document(initial_view.clone(), server_stub::APP_ASSET_PREFIX);
        let update = greeting_update(&ctx, update).expect("prepare the application update");
        let server =
            blocking::unblock(move || server_stub::Stub::start(ctx, Some((STREAM_ID, LIVE_ROUTE))))
                .await;
        server.register_view("/", false, move || {
            foundation_ui_http::Response::html(document.clone())
        });
        server.register_view("/initial", D::HOLD_INITIAL, move || {
            foundation_ui_http::Response::frame(initial_view.clone())
        });
        web_driver::register_assets(&server).await;
        self.update = Some((server.publisher(), update));
        *self.driver = D::driver(&server);
        *self.server = Some(server);
    }

    async fn when_i_open_the_combined_demo(&mut self) {
        let server = self.server.as_ref().expect("start the server");
        self.initial = Some(self.driver.open(server.endpoint()).await);
    }

    fn then_i_see_the_local_greeting_above_the_server_greeting(&self, local: &str, text: &str) {
        let observed = self.initial.as_ref().expect("open the server demo");
        assert_eq!(observed.server_text, text);
        assert_eq!(observed.local_text, local);
        assert!(observed.local_top < observed.server_top);
        assert!(!observed.session.is_empty(), "observe the open host");
    }

    async fn when_the_server_publishes_its_next_greeting(&mut self) {
        let server = self.server.as_ref().expect("start the server");
        server
            .wait_for_subscription(std::time::Duration::from_secs(10))
            .await;
        server.verify_live_preparation().await;
        self.requests_before_update = server.requests();
        let (publisher, messages) = self.update.take().expect("prepare the application update");
        publisher
            .push_messages(messages)
            .expect("publish the prepared view change");
        self.updated = Some(self.driver.observe_update().await);
        self.driver.finish().await;
    }

    async fn then_i_see_the_updated_server_greeting_below_the_same_local_greeting(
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

        let requests = self.server.as_ref().expect("start the server").requests();
        let before: Vec<_> = self
            .requests_before_update
            .iter()
            .map(|request| (&request.method, request.request_url.url.as_str()))
            .collect();
        let after: Vec<_> = requests
            .iter()
            .map(|request| (&request.method, request.request_url.url.as_str()))
            .collect();
        assert_eq!(after, before, "the update needs no additional request");
        let routes: Vec<_> = requests
            .iter()
            .map(|request| (&request.method, request.request_url.path()))
            .collect();
        assert_eq!(
            routes,
            [
                (&SimpleMethod::GET, D::INITIAL_ENDPOINT),
                (&SimpleMethod::GET, shared::application::LIVE_ROUTE),
            ],
            "request the initial view once and open one subscription",
        );
        if D::INITIAL_ENDPOINT == "/initial" {
            let query = requests[1].request_uri.query_params();
            let stream = shared::application::STREAM_ID.to_string();
            assert_eq!(query.get("stream_id"), Some(stream.as_str()));
            assert_eq!(query.get("resume_from"), Some("0"));
        }
        println!("Hello stream requests: {routes:?}");
    }
}

struct ServerHelloSpec<'a, F> {
    fixture: &'a mut F,
}

#[specification(tests = server_hello_tests, fixture)]
impl<'a, F> ServerHelloSpec<'a, F>
where
    F: RemoteFixture,
    F::ProtocolDriver: RemoteHost,
{
    fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    #[scenario]
    #[valtron::test]
    pub async fn see_the_server_greeting_change_in_the_open_view(&mut self) {
        let (driver, server) = self.fixture.parts();
        let mut dsl = RemoteHelloDsl::new(driver, server);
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
        )
        .await;
    }
}

type CombinedBrowserFixture = ServerFixture<web_driver::RemoteBrowserDriver>;
type CombinedIosFixture = ServerFixture<ios_driver::RemoteIosDriver>;
type CombinedAndroidFixture = ServerFixture<android_driver::RemoteAndroidDriver>;
type CombinedDesktopFixture = ServerFixture<desktop_driver::RemoteDesktopDriver>;

server_hello_tests!(web_example, CombinedBrowserFixture);
server_hello_tests!(ios_example, CombinedIosFixture);
server_hello_tests!(android_example, CombinedAndroidFixture);
server_hello_tests!(desktop_example, CombinedDesktopFixture);

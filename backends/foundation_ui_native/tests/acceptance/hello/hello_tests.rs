//! Open one Foundation view through each approved rendering host.
#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]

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
use foundation_ui_native::test_infrastructure::{Selection, ServerStub};
use protocol::{HelloObservation, HelloProtocol, RemoteHelloProtocol, RemoteObservation};
use shared::hello_theme;

use ewe_specs::{scenario, specification, Fixture};
use foundation_netio::shared::http::{RequestDescriptor, SimpleHeader, SimpleMethod};
use foundation_ui_native::NativePlatform;
use foundation_ui_wire::{read_frame, PlacementKind, Platform, PropId, WireLimits};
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
        assert_eq!(self.named_text("local-hello"), text);
        assert_eq!(self.named_text("shared-hello"), text);
    }

    async fn given_i_use_the_same_view_as_my_desktop_application(&mut self) {
        self.prepare_shared_view().await;
        if !self.frames.is_empty() {
            assert_eq!(
                self.named_text("local-hello"),
                self.named_text("shared-hello")
            );
        }
    }

    async fn prepare_shared_view(&mut self) {
        if let HelloSurface::Native(platform) = D::SURFACE {
            self.frames = shared::define(platform).await;
            let frame = read_frame(&self.frames, &WireLimits::default())
                .expect("the embedded shared view produces a valid frame");
            let mounts = frame
                .kind_as_frame_message()
                .and_then(|message| message.messages())
                .expect("the embedded shared view produces frame operations")
                .iter()
                .filter_map(|message| message.operation()?.ui_as_live_mount())
                .count();
            assert_eq!(mounts, 0, "embedded views do not mount remote channels");
        }
    }

    fn named_text(&self, name: &str) -> &str {
        let frame = read_frame(&self.frames, &WireLimits::default())
            .expect("the shared view produces a valid Foundation frame");
        let placements = frame
            .kind_as_frame_message()
            .and_then(|message| message.messages())
            .expect("the shared view produces a frame message");
        let operations = || {
            placements
                .iter()
                .filter_map(|message| message.operation()?.ui_as_place())
                .filter(|place| place.kind() == PlacementKind::FullView)
                .filter_map(|place| place.operations())
                .flat_map(|operations| operations.iter())
        };
        let mut matches = operations().filter_map(|operation| {
            let id = operation.ui_as_set_prop()?;
            (id.prop() == PropId::ID && id.value_as_text()?.v()? == name).then_some(id.node_id())
        });
        let node = matches
            .next()
            .expect("the shared view has the named element");
        assert!(
            matches.next().is_none(),
            "the shared view has one element named {name}"
        );
        operations()
            .filter_map(|operation| operation.ui_as_set_text())
            .find(|text| text.node_id() == node)
            .and_then(|text| text.text())
            .expect("the named element has text")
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
    const NATIVE_PLATFORM: Option<Platform>;
    const HOLD_INITIAL: bool = false;

    fn driver(_server: &ServerStub) -> Self {
        Self::default()
    }
}

impl RemoteHost for web_driver::RemoteBrowserDriver {
    const NATIVE_PLATFORM: Option<Platform> = None;
}

impl RemoteHost for ios_driver::RemoteIosDriver {
    const NATIVE_PLATFORM: Option<Platform> = Some(Platform::Ios);
}
impl RemoteHost for android_driver::RemoteAndroidDriver {
    const NATIVE_PLATFORM: Option<Platform> = Some(Platform::Android);
}

impl RemoteHost for desktop_driver::RemoteDesktopDriver {
    const NATIVE_PLATFORM: Option<Platform> = Some(Platform::Desktop);
    const HOLD_INITIAL: bool = true;

    fn driver(server: &ServerStub) -> Self {
        let release = server.initial_release_callback();
        Self::with_release(move || {
            release().expect("release the initial response after the splash")
        })
    }
}

struct ServerFixture<D> {
    driver: D,
    server: Option<ServerStub>,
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
    fn parts(&mut self) -> (&mut Self::ProtocolDriver, &mut Option<ServerStub>);
}

impl<D: Default> RemoteFixture for ServerFixture<D> {
    fn parts(&mut self) -> (&mut D, &mut Option<ServerStub>) {
        (&mut self.driver, &mut self.server)
    }
}

struct RemoteHelloDsl<'a, D> {
    driver: &'a mut D,
    server: &'a mut Option<ServerStub>,
    initial: Option<RemoteObservation>,
    updated: Option<RemoteObservation>,
    requests_before_update: Vec<RequestDescriptor>,
    update: Option<Vec<foundation_ui_wire::MessageT>>,
}

impl<'a, D: RemoteHost> RemoteHelloDsl<'a, D> {
    fn new(driver: &'a mut D, server: &'a mut Option<ServerStub>) -> Self {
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
        use shared::application::{greeting_update, IndexView, LIVE_ROUTE, STREAM_ID};

        let ctx = foundation_context::Ctx::host();
        foundation_core::env::install(&ctx, foundation_core::env::system)
            .expect("install the fixture effects");
        ctx.store(foundation_ui_runtime::view::ViewIds::range(1, u32::MAX));
        let index = IndexView::new(initial, shared::application::IndexSource::ServerBacked);
        let update = greeting_update(&ctx, update).expect("prepare the application update");
        let server =
            blocking::unblock(move || ServerStub::start(ctx, Some((STREAM_ID, LIVE_ROUTE))))
                .await
                .expect("start the fixture server");
        shared::register_index(&server, index, D::HOLD_INITIAL);
        web_driver::register_assets(&server).await;
        self.update = Some(update);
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
            .await
            .expect("observe the open subscription");
        self.requests_before_update = server.requests();
        let messages = self.update.take().expect("prepare the application update");
        server
            .publish(messages)
            .expect("publish the prepared view change");
        self.updated = Some(self.driver.observe_update().await);
        self.driver.finish().await;
    }

    async fn then_i_see_the_updated_server_greeting_below_the_same_local_greeting(
        &mut self,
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

        let server = self.server.as_ref().expect("start the server");
        let requests = server.requests();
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
        let view_requests: Vec<_> = requests
            .iter()
            .filter(|request| {
                matches!(
                    request.request_url.path(),
                    "/" | shared::application::LIVE_ROUTE
                )
            })
            .collect();
        let routes: Vec<_> = view_requests
            .iter()
            .map(|request| (&request.method, request.request_url.path()))
            .collect();
        let negotiation: Vec<_> = view_requests
            .iter()
            .map(|request| {
                (
                    request.headers.get(&SimpleHeader::ACCEPT),
                    request
                        .headers
                        .contains_key(&SimpleHeader::custom("x-ewe-hello")),
                )
            })
            .collect();
        assert_eq!(
            routes,
            [
                (&SimpleMethod::GET, "/"),
                (&SimpleMethod::GET, shared::application::LIVE_ROUTE),
            ],
            "request the initial view once and open one subscription: Accept and capability presence {negotiation:?}",
        );
        let exchanges = server.exchanges();
        let initial_exchange = exchanges
            .iter()
            .find(|entry| !entry.control && entry.request.request_url.path() == "/")
            .expect("record the actual initial exchange");
        let Selection::Response(response) = initial_exchange.selection() else {
            panic!("record the negotiated response before sending it");
        };
        assert_eq!(response.get_status().into_usize(), 200);
        let expected_type = if D::NATIVE_PLATFORM.is_some() {
            "application/vnd.ewe.frame"
        } else {
            "text/html; charset=utf-8"
        };
        assert_eq!(
            response.get_headers_ref().get(&SimpleHeader::CONTENT_TYPE),
            Some(&vec![expected_type.to_owned()]),
            "send the representation accepted by the host",
        );
        if D::NATIVE_PLATFORM.is_some() {
            assert_eq!(
                view_requests[0]
                    .headers
                    .get(&SimpleHeader::ACCEPT)
                    .map(Vec::as_slice),
                Some(&["application/vnd.ewe.frame".to_owned()][..]),
                "request the native representation explicitly",
            );
            assert!(view_requests[0]
                .headers
                .contains_key(&SimpleHeader::custom("x-ewe-hello")));
            assert!(view_requests[1]
                .headers
                .contains_key(&SimpleHeader::custom("x-ewe-hello")));
            let query = view_requests[1].request_uri.query_params();
            let stream = shared::application::STREAM_ID.to_string();
            assert_eq!(query.get("stream_id"), Some(stream.as_str()));
            assert_eq!(query.get("resume_from"), Some("0"));
        }
        assert_eq!(
            view_requests[1]
                .headers
                .get(&SimpleHeader::ACCEPT)
                .map(Vec::as_slice),
            Some(&["text/event-stream".to_owned()][..]),
            "request the live stream representation",
        );
        println!("Hello stream requests: {routes:?}");
        self.server
            .as_mut()
            .expect("start the server")
            .shutdown()
            .await
            .expect("stop the fixture server");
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

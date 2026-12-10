#[path = "infra/drivers/android.rs"]
mod android_driver;
#[path = "infra/drivers/ios.rs"]
mod ios_driver;
#[path = "infra/drivers/web.rs"]
mod web_driver;

impl RendererHost for web_driver::BrowserHelloDriver {
    const SURFACE: HelloSurface = HelloSurface::Browser;
}

impl RendererHost for ios_driver::IosDriver {
    const SURFACE: HelloSurface = HelloSurface::Native(NativePlatform::Ios);
}

impl RendererHost for android_driver::AndroidDriver {
    const SURFACE: HelloSurface = HelloSurface::Native(NativePlatform::Android);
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

type BrowserHelloFixture = HostFixture<web_driver::BrowserHelloDriver>;
type IosHelloFixture = HostFixture<ios_driver::IosDriver>;
type AndroidHelloFixture = HostFixture<android_driver::AndroidDriver>;
impl RemoteHost for web_driver::RemoteBrowserDriver {
    const NATIVE_PLATFORM: Option<Platform> = None;

    async fn register_assets(server: &ServerStub) {
        web_driver::register_assets(server).await;
    }
}

impl RemoteHost for ios_driver::RemoteIosDriver {
    const NATIVE_PLATFORM: Option<Platform> = Some(Platform::Ios);
}
impl RemoteHost for android_driver::RemoteAndroidDriver {
    const NATIVE_PLATFORM: Option<Platform> = Some(Platform::Android);
}

type CombinedBrowserFixture = ServerFixture<web_driver::RemoteBrowserDriver>;
type CombinedIosFixture = ServerFixture<ios_driver::RemoteIosDriver>;
type CombinedAndroidFixture = ServerFixture<android_driver::RemoteAndroidDriver>;

shared_hello_tests!(web, BrowserHelloFixture);
shared_hello_tests!(ios, IosHelloFixture);
shared_hello_tests!(android, AndroidHelloFixture);
server_hello_tests!(web_example, CombinedBrowserFixture);
server_hello_tests!(ios_example, CombinedIosFixture);
server_hello_tests!(android_example, CombinedAndroidFixture);

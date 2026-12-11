#[path = "infra/drivers/android.rs"]
mod android_driver;
#[path = "infra/drivers/ios.rs"]
mod ios_driver;
#[path = "infra/drivers/web.rs"]
mod web_driver;

#[path = "infra/drivers/prepared_mobile.rs"]
mod prepared_mobile;

struct SharedHelloSpec<'a, F: AsyncFixture> {
    fixture: &'a mut F,
}

#[specification(tests = shared_hello_tests, async_fixture)]
impl<'a, F> SharedHelloSpec<'a, F>
where
    F: AsyncFixture,
    F::ProtocolDriver: HelloProtocol,
{
    fn new(fixture: &'a mut F) -> Self {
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
type CombinedBrowserFixture = ServerHelloFixture<web_driver::RemoteBrowserDriver>;
type CombinedIosFixture = ServerHelloFixture<ios_driver::RemoteIosDriver>;
type CombinedAndroidFixture = ServerHelloFixture<android_driver::RemoteAndroidDriver>;

shared_hello_tests!(web, BrowserHelloFixture);
shared_hello_tests!(ios, IosHelloFixture);
shared_hello_tests!(android, AndroidHelloFixture);
server_hello_tests!(web_example, CombinedBrowserFixture);
server_hello_tests!(ios_example, CombinedIosFixture);
server_hello_tests!(android_example, CombinedAndroidFixture);

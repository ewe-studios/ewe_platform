//! Observe independent file updates in the window that receives a language reply.

use std::{
    io::{self, Read as _, Write as _},
    sync::Arc,
    time::Duration,
};

use foundation_context::{timer, Ctx};
use foundation_core::valtron::{block_on_future_scoped, Pipe};
use foundation_netio::{
    shared::{client::HttpClient, http::Status},
    PreparedRequestBuilder,
};
use foundation_ui_native::{
    desktop::{DesktopControl, DesktopError},
    infrastructure::testing::{
        desktop::{CurrentApplicationInspector, WindowObservation},
        ServerStub,
    },
    CoreError, EventInput, NativeCore,
};
use foundation_ui_wire::{ops, OperationT, OwnedFrame, Platform, WireLimits};

use super::{accessible_text, act, check, expect, failure, wait_for_reply, ActionTiming};

const TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Clone, Copy, Debug)]
pub(super) enum ReplyOrder {
    LanguageFirst,
    FilesFirst,
}

impl ReplyOrder {
    pub(super) fn setting(self) -> &'static str {
        match self {
            Self::LanguageFirst => "language-first",
            Self::FilesFirst => "files-first",
        }
    }
}

pub(super) fn server_receipt(order: ReplyOrder, language: &str) -> String {
    format!(
        "Server desktop overlap verified for {language}, {}",
        order.setting()
    )
}

pub(super) struct ServerRun {
    fixture: Option<Arc<ServerStub>>,
    pub(super) probe: ServerProbe,
}

impl ServerRun {
    pub(super) fn from_env(ctx: &Ctx) -> super::TestResult<Option<Self>> {
        let order = match std::env::var("EWE_EXPLORER_DESKTOP_SERVER_ORDER").as_deref() {
            Ok("language-first") => ReplyOrder::LanguageFirst,
            Ok("files-first") => ReplyOrder::FilesFirst,
            Err(std::env::VarError::NotPresent) => return Ok(None),
            _ => return Err("Set the server order to language-first or files-first".into()),
        };
        let locale = match std::env::var("EWE_EXPLORER_DESKTOP_SERVER_LANGUAGE").as_deref() {
            Ok("fr") | Err(std::env::VarError::NotPresent) => "fr",
            Ok("ar") => "ar",
            _ => return Err("Set the server language to fr or ar".into()),
        };
        let (fixture, endpoint) = match std::env::var("EWE_EXPLORER_DESKTOP_SERVER_ENDPOINT") {
            Ok(endpoint) => {
                super::runner::check_fixture_endpoint(&endpoint)?;
                (None, endpoint)
            }
            Err(std::env::VarError::NotPresent) => {
                let (fixture, _stop_control) =
                    super::native_server_overlap::start(ctx, Platform::Desktop);
                let endpoint = fixture.endpoint().to_owned();
                (Some(fixture), endpoint)
            }
            Err(error) => return Err(error.into()),
        };
        let probe = ServerProbe {
            supervised: fixture.is_none()
                && std::env::var("EWE_EXPLORER_DESKTOP_PROBE_PIPE").as_deref() == Ok("1"),
            client: foundation_netio::default_http_client(),
            endpoint,
            order,
            locale,
        };
        Ok(Some(Self { fixture, probe }))
    }

    pub(super) fn shutdown(self) -> super::TestResult {
        if let Some(fixture) = self.fixture {
            stop_fixture(fixture)?;
        }
        Ok(())
    }
}

pub(super) const FIXTURE_RECEIPT: &str = "Desktop server fixture ";

pub(super) fn serve_fixture() -> super::TestResult {
    let ctx = foundation_core::env::try_host()?;
    let (fixture, _stop_control) = super::native_server_overlap::start(&ctx, Platform::Desktop);
    println!("{FIXTURE_RECEIPT}{}", fixture.endpoint());
    io::stdout().flush()?;
    // The controller closes this pipe when the desktop process has stopped.
    let _closed = io::stdin().read(&mut [0])?;
    stop_fixture(fixture)
}

fn stop_fixture(fixture: Arc<ServerStub>) -> super::TestResult {
    let mut fixture = Arc::try_unwrap(fixture)
        .map_err(|_| "The native server overlap fixture still has active requests")?;
    block_on_future_scoped(fixture.shutdown())?;
    Ok(())
}

#[derive(Clone)]
pub(super) struct ServerProbe {
    supervised: bool,
    client: Arc<dyn HttpClient>,
    endpoint: String,
    order: ReplyOrder,
    locale: &'static str,
}

impl ServerProbe {
    pub(super) fn endpoint(&self) -> &str {
        &self.endpoint
    }

    pub(super) async fn run(
        &self,
        app: &mut DesktopControl,
        ctx: &Ctx,
        observer: &CurrentApplicationInspector,
    ) -> Result<(), DesktopError> {
        let (language, command) = locale_command(self.locale);
        println!(
            "Server overlap view ready for {}, {}",
            self.locale,
            self.order.setting()
        );
        expect(app, "next-file", "Notes")?;
        let english = accessible_text(observer, &[("file-command", "File")]).await?;
        app.focus("file-command")?;

        match self.order {
            ReplyOrder::LanguageFirst => {
                println!("Request the Server language change");
                act(app, ctx, language).await.map_err(|error| {
                    failure(format!("The Server language action failed: {error}"))
                })?;
                println!("Received the Server language reply");
                expect(app, "file-command", command)?;
                expect(app, "next-file", "Notes")?;
                self.request("publish-files").await?;
                wait_text(app, ctx, "next-file", "Archive").await?;
            }
            ReplyOrder::FilesFirst => {
                let timing =
                    ActionTiming::from_env().map_err(|error| failure(error.to_string()))?;
                self.request("hold-language").await?;
                println!("Request the held Server language change");
                timing.start(app, ctx, language).await?;
                self.wait_until_held(ctx, timing.poll_interval).await?;
                expect(app, "file-command", "File")?;
                check(app.pending()?, "The locale reply must remain in flight")?;
                self.request("publish-files").await?;
                wait_text(app, ctx, "next-file", "Archive").await?;
                expect(app, "file-command", "File")?;
                check(
                    app.pending()?,
                    "The file stream must not complete the locale action",
                )?;
                self.request("release-language").await?;
                wait_for_reply(app, ctx).await.map_err(|error| {
                    failure(format!(
                        "The released Server language action failed: {error}"
                    ))
                })?;
                println!("Received the released Server language reply");
            }
        }

        verify_window(app, observer, &english, self.locale, command).await?;
        println!("{}", server_receipt(self.order, self.locale));
        Ok(())
    }

    async fn wait_until_held(
        &self,
        ctx: &Ctx,
        poll_interval: Duration,
    ) -> Result<(), DesktopError> {
        let path = "language-held";
        let wait = async {
            loop {
                let status = self.probe_status(path).await?;
                match status {
                    Status::OK => return Ok(()),
                    Status::Accepted => {
                        ctx.timer()
                            .sleep_until(ctx.clone(), ctx.clock().now() + poll_interval)
                            .await;
                    }
                    error => return Err(unexpected_probe_status(path, &error)),
                }
            }
        };
        println!("Wait for the Server language reply hold");
        timer::with_timeout(wait, TIMEOUT, ctx)
            .await
            .map_err(|_| failure("The Server language reply did not reach the hold"))??;
        println!("The Server language reply reached the hold");
        Ok(())
    }

    async fn request(&self, path: &str) -> Result<(), DesktopError> {
        println!("Request the Server {path} probe");
        let status = self.probe_status(path).await?;
        if status != Status::OK {
            return Err(unexpected_probe_status(path, &status));
        }
        println!("Received the Server {path} probe reply");
        Ok(())
    }

    async fn probe_status(&self, path: &str) -> Result<Status, DesktopError> {
        if !self.supervised {
            return fetch_probe(self.client.as_ref(), self.endpoint(), path).await;
        }
        // Keep fixture traffic off the application transport while it waits for a reply.
        let (send, reply) = Pipe::with_depth(1);
        std::thread::Builder::new()
            .name("desktop-probe-acknowledgement".into())
            .spawn(move || {
                let mut line = String::new();
                let result = io::stdin().read_line(&mut line).map(|_| line);
                // The receiver closes when the window exits.
                let _ = send.try_send(result);
            })
            .map_err(|error| failure(error.to_string()))?;
        println!("{PROBE_REQUEST}{path}");
        io::stdout()
            .flush()
            .map_err(|error| failure(error.to_string()))?;
        let answer = reply
            .receive()
            .await
            .ok_or_else(|| failure("The desktop supervisor stopped"))?
            .map_err(|error| failure(error.to_string()))?;
        match answer.trim_end() {
            reply if reply == path => Ok(Status::OK),
            PROBE_PENDING if path == "language-held" => Ok(Status::Accepted),
            _ => Err(failure(format!(
                "The supervisor did not confirm {path}: {answer:?}"
            ))),
        }
    }
}

pub(super) const PROBE_REQUEST: &str = "Desktop fixture request ";
const PROBE_PENDING: &str = "language-held pending";

pub(super) async fn send_probe<'a>(endpoint: &str, path: &'a str) -> Result<&'a str, DesktopError> {
    let client = foundation_netio::default_http_client();
    match fetch_probe(client.as_ref(), endpoint, path).await? {
        Status::OK => Ok(path),
        Status::Accepted if path == "language-held" => Ok(PROBE_PENDING),
        error => Err(unexpected_probe_status(path, &error)),
    }
}

async fn fetch_probe(
    client: &dyn HttpClient,
    endpoint: &str,
    path: &str,
) -> Result<Status, DesktopError> {
    let post = match path {
        "hold-language" | "publish-files" | "release-language" => true,
        "language-held" => false,
        _ => return Err(failure(format!("Unknown desktop fixture request: {path}"))),
    };
    println!("Request the Server {path} probe");
    let url = format!("{endpoint}/probe/{path}");
    let builder = if post {
        PreparedRequestBuilder::post(url.as_str())
    } else {
        PreparedRequestBuilder::get(url.as_str())
    }
    .map_err(|error| failure(error.to_string()))?;
    client
        .send_async(builder.build())
        .await
        .map(|response| response.get_status())
        .map_err(|error| failure(format!("The Server {path} probe failed: {error}")))
}

fn unexpected_probe_status(path: &str, status: &Status) -> DesktopError {
    failure(format!(
        "The server overlap control {path} returned {status}"
    ))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PushFailure {
    Malformed,
    Overflow,
}

impl PushFailure {
    pub(super) fn from_env() -> super::TestResult<Option<Self>> {
        match std::env::var("EWE_EXPLORER_DESKTOP_PUSH_FAILURE").as_deref() {
            Ok("malformed") => Ok(Some(Self::Malformed)),
            Ok("overflow") => Ok(Some(Self::Overflow)),
            Err(std::env::VarError::NotPresent) => Ok(None),
            _ => Err("Set EWE_EXPLORER_DESKTOP_PUSH_FAILURE to malformed or overflow".into()),
        }
    }
}

pub(super) async fn verify_failure(
    app: &mut DesktopControl,
    ctx: &Ctx,
    core: &NativeCore,
    kind: PushFailure,
) -> Result<(), DesktopError> {
    act(app, ctx, "concurrent-list").await?;
    let target = app.action_input("refresh-file-list")?.node_id;
    let original = app.text("refresh-file-list")?;
    let expected = match kind {
        PushFailure::Malformed => {
            core.push_ops(vec![ops::remove_node(target)])
                .map_err(DesktopError::Action)?;
            "Expected a desktop placement, text update or property update"
        }
        PushFailure::Overflow => {
            for text in ["First queued frame", "Frame beyond capacity"] {
                core.push_ops(vec![ops::set_text(target, text)])
                    .map_err(DesktopError::Action)?;
            }
            "The local desktop update queue is full"
        }
    };
    let clock = ctx.clock();
    let timer = ctx
        .require_env()
        .map_err(|error| failure(error.to_string()))?
        .timer()
        .ok_or_else(|| failure("No host timer"))?;
    let deadline = clock.now() + TIMEOUT;
    loop {
        if let Err(error) = app.pending() {
            check(
                error.to_string().contains(expected),
                format!("Unexpected push failure: {error}"),
            )?;
            break;
        }
        let now = clock.now();
        if now >= deadline {
            return Err(failure("The window did not report the push failure"));
        }
        timer
            .sleep_until(ctx.clone(), now + Duration::from_millis(20))
            .await;
    }
    expect(app, "refresh-file-list", &original)?;
    check(
        matches!(core.push_ops(Vec::new()), Err(CoreError::NoListener)),
        "A failed desktop listener still accepts frames",
    )?;
    println!("Local desktop rejected the {kind:?} push and released its listener");
    Ok(())
}

pub(super) async fn local(
    app: &mut DesktopControl,
    ctx: &Ctx,
    observer: &CurrentApplicationInspector,
    core: &NativeCore,
) -> Result<(), DesktopError> {
    for locale in ["fr", "ar"] {
        let (language, command) = locale_command(locale);
        for order in [ReplyOrder::LanguageFirst, ReplyOrder::FilesFirst] {
            act(app, ctx, "updated-list").await?;
            act(app, ctx, "show-catalog").await?;
            act(app, ctx, "concurrent-list").await?;
            act(app, ctx, "language-en").await?;
            expect(app, "next-file", "Notes")?;
            app.focus("file-command")?;
            let english = accessible_text(observer, &[("file-command", "File")]).await?;
            let input = app.action_input("refresh-file-list")?;

            match order {
                ReplyOrder::LanguageFirst => {
                    // Keep the prepared file frame pending while the language action runs.
                    let operations = prepare_files(core, input).await?;
                    act(app, ctx, language).await?;
                    expect(app, "file-command", command)?;
                    expect(app, "next-file", "Notes")?;
                    publish_files(app, ctx, core, operations).await?;
                }
                ReplyOrder::FilesFirst => {
                    let timing =
                        ActionTiming::from_env().map_err(|error| failure(error.to_string()))?;
                    let held = timing.start_held(app, ctx, language).await?;
                    timer::with_timeout(held.wait_ready(), TIMEOUT, ctx)
                        .await
                        .map_err(|_| failure("The locale reply did not reach the hold"))??;
                    expect(app, "file-command", "File")?;
                    check(app.pending()?, "The locale reply must remain in flight")?;
                    check(
                        app.invoke("refresh-file-list").is_err(),
                        "A second button action must remain unavailable",
                    )?;
                    let operations = prepare_files(core, input).await?;
                    publish_files(app, ctx, core, operations).await?;
                    expect(app, "file-command", "File")?;
                    check(
                        app.pending()?,
                        "The file update must not complete the locale action",
                    )?;
                    held.release()?;
                    wait_for_reply(app, ctx).await?;
                }
            }

            verify_window(app, observer, &english, locale, command).await?;
            println!("Local desktop overlap passed for {command}, {order:?}");
            act(app, ctx, "show-catalog").await?;
        }
    }
    Ok(())
}

fn locale_command(locale: &str) -> (&'static str, &'static str) {
    if locale == "fr" {
        ("language-fr", "Fichier")
    } else {
        ("language-ar", "ملف")
    }
}

async fn verify_window(
    app: &mut DesktopControl,
    observer: &CurrentApplicationInspector,
    english: &WindowObservation,
    locale: &str,
    command: &str,
) -> Result<(), DesktopError> {
    let selected = if locale == "fr" {
        "Photo sélectionnée : 2"
    } else {
        "الصورة المحددة: 2"
    };
    let updated = accessible_text(
        observer,
        &[
            ("file-command", command),
            ("next-file", "Archive"),
            ("private-file-name", "File"),
            ("selected-photo", selected),
        ],
    )
    .await?;
    check(
        updated.window == english.window,
        "The update moved to a different window",
    )?;
    check(
        app.is_focused("file-command")?,
        "The command lost focus during the overlap",
    )?;
    if locale == "ar" {
        let before = english.elements["file-command"]
            .bounds
            .ok_or_else(|| failure("The original command has no bounds"))?;
        let after = updated.elements["file-command"]
            .bounds
            .ok_or_else(|| failure("The Arabic command has no bounds"))?;
        check(
            after.x > before.x + before.width,
            "The Arabic command did not move right",
        )?;
    }
    Ok(())
}

async fn prepare_files(
    core: &NativeCore,
    input: EventInput,
) -> Result<Vec<OperationT>, DesktopError> {
    // The producer calls the registry without sending another user input to the window.
    let bytes = core
        .trigger("host:refresh_language_files".into(), input)
        .await
        .map_err(DesktopError::Action)?
        .ok_or_else(|| failure("The file producer returned no frame"))?;
    let frame = OwnedFrame::new(bytes, &WireLimits::default())
        .map_err(|error| failure(error.to_string()))?;
    let body = frame
        .view()
        .kind_as_frame_message()
        .ok_or_else(|| failure("The file producer returned no view message"))?;
    let rows = body
        .unpack()
        .messages
        .ok_or_else(|| failure("The file producer returned no operations"))?;
    rows.into_iter()
        .map(|row| {
            row.operation
                .map(|operation| *operation)
                .ok_or_else(|| failure("The file producer returned a non-view message"))
        })
        .collect()
}

async fn publish_files(
    app: &mut DesktopControl,
    ctx: &Ctx,
    core: &NativeCore,
    operations: Vec<OperationT>,
) -> Result<(), DesktopError> {
    core.push_ops(operations).map_err(DesktopError::Action)?;
    wait_text(app, ctx, "next-file", "Archive").await
}

async fn wait_text(
    app: &mut DesktopControl,
    ctx: &Ctx,
    name: &str,
    expected: &str,
) -> Result<(), DesktopError> {
    let clock = ctx.clock();
    let timer = ctx
        .require_env()
        .map_err(|error| failure(error.to_string()))?
        .timer()
        .ok_or_else(|| failure("No host timer"))?;
    let deadline = clock.now() + TIMEOUT;
    while app.text(name)? != expected {
        app.pending()?;
        let now = clock.now();
        if now >= deadline {
            return expect(app, name, expected);
        }
        timer
            .sleep_until(ctx.clone(), now + Duration::from_millis(20))
            .await;
    }
    Ok(())
}

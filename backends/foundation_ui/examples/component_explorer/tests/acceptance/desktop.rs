//! Run the language cases in one owned native window per host.

use std::{net::TcpListener, num::NonZeroUsize, sync::Arc, thread, time::Duration};

use foundation_context::Ctx;
use foundation_resources::BundledLaunchAssets;
use foundation_ui_http::http::ShutdownSignal;
use foundation_ui_native::{
    CoreError, NativeCore, NativePlatform,
    desktop::{
        DesktopControl, DesktopError, DesktopReplyHold, DesktopStreams, GeneratedTheme,
        HttpActionTransport, LaunchAssets, TitlebarOptions, WindowOptions, run_action,
        run_remote_action, run_remote_action_with_streams,
    },
    infrastructure::testing::desktop::{
        CurrentApplicationInspector, ElementRole, ElementSelector, WindowObservation, WindowRequest,
    },
};
use foundation_ui_wire::WireLimits;

#[path = "desktop/components.rs"]
mod components;
#[path = "desktop/forms.rs"]
mod forms;
#[path = "desktop/live_restart.rs"]
mod live_restart;
#[path = "fixtures/native_server_overlap.rs"]
mod native_server_overlap;
#[path = "desktop/overlap.rs"]
mod overlap;
#[cfg(target_os = "macos")]
#[path = "desktop/review.rs"]
mod review;
#[path = "desktop/runner.rs"]
mod runner;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
const INITIAL_VIEW: &str = "component_catalog";

fn desktop_acceptance_threads() -> usize {
    if std::env::var_os("EWE_EXPLORER_DESKTOP_SERVER_ORDER").is_some() {
        native_server_overlap::overlap_executor_threads()
    } else {
        foundation_core::valtron::multi::get_allocatable_thread_count()
    }
}

#[foundation_core::valtron::valtron(seed = 0, threads = desktop_acceptance_threads())]
fn main() -> TestResult {
    match std::env::var("EWE_EXPLORER_DESKTOP_MODE").as_deref() {
        Ok("live-restart") => live_restart::run(),
        Ok("local") => run_window("local", false),
        Ok("stories-scroll") => run_window("local", true),
        #[cfg(target_os = "macos")]
        Ok("review") => review::run(),
        Ok("server") => run_window("server", false),
        Ok("all") => runner::run(),
        Ok("server-fixture") => overlap::serve_fixture(),
        Err(std::env::VarError::NotPresent) if runner::dedicated_runner() => runner::run(),
        _ => Err(
            "Set EWE_EXPLORER_DESKTOP_MODE to local, server, live-restart, stories-scroll, or all on an isolated display".into(),
        ),
    }
}

fn run_window(mode: &'static str, stories_scroll: bool) -> TestResult {
    if cfg!(target_os = "macos") && std::env::var("EWE_EXPLORER_MAC_PANEL").as_deref() != Ok("1") {
        return Err("Set EWE_EXPLORER_MAC_PANEL=1 only for an approved, guarded panel test".into());
    }
    let ctx = foundation_core::env::try_host()?;
    let local_core = if mode == "local" {
        component_explorer::install(&ctx);
        Some(
            NativeCore::builder(
                NativePlatform::Desktop,
                ctx.clone(),
                component_explorer::registry::<false>()?,
            )
            .build(),
        )
    } else {
        None
    };
    let scenario_core = local_core.clone();
    let server_run = overlap::ServerRun::from_env(&ctx)?;
    if server_run.is_some() && local_core.is_some() {
        return Err("A server overlap fixture requires Server mode".into());
    }
    let scenario_probe = server_run.as_ref().map(|run| run.probe.clone());
    let push_failure = overlap::PushFailure::from_env()?;
    if push_failure.is_some() && local_core.is_none() {
        return Err("A push failure check requires Local mode".into());
    }
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("Component explorer desktop acceptance".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let scenario_ctx = ctx.clone();
    let launch = LaunchAssets::new(
        BundledLaunchAssets {
            png: include_bytes!("../../public/splash.png"),
            light: 0x00FA_FAFC,
            dark: 0x0009_090B,
        },
        "Component explorer",
    )
    .with_test_scenario(move |control| async move {
        let result = if stories_scroll {
            stories_scroll_scenario(control, &scenario_ctx).await
        } else {
            scenario(
                control,
                scenario_ctx,
                scenario_core,
                scenario_probe,
                push_failure,
            )
            .await
        };
        match &result {
            Ok(()) if stories_scroll => println!("{}", runner::STORIES_SCROLL_RECEIPT),
            Ok(()) => println!("{}", runner::receipt(mode)),
            Err(error) => {
                eprintln!("Desktop acceptance failed in {mode} mode: {error}");
                // AppKit can terminate the process before the host returns the error.
                #[cfg(target_os = "macos")]
                std::process::exit(1);
            }
        }
        result
    });
    let launch = if push_failure == Some(overlap::PushFailure::Overflow) {
        launch.with_push_queue_capacity(NonZeroUsize::MIN)
    } else {
        launch
    };
    let theme = GeneratedTheme::from_static("", &[]);
    let theme = if stories_scroll {
        theme.with_compiled_native_theme(component_explorer::EXPLORER_NATIVE_THEME)
    } else {
        theme
    };

    if let Some(core) = local_core {
        run_action(
            Arc::clone(&core),
            format!("host:{INITIAL_VIEW}"),
            options,
            theme,
            launch,
        )?;
        if !matches!(core.push_ops(Vec::new()), Err(CoreError::NoListener)) {
            return Err("The closed desktop window still owns a frame listener".into());
        }
    } else if let Some(run) = server_run {
        let result = remote_overlap(&run.probe, options, theme, launch);
        let shutdown = run.shutdown();
        result?;
        shutdown?;
    } else {
        remote(ctx, options, theme, launch)?;
    }
    Ok(())
}

fn remote_overlap(
    probe: &overlap::ServerProbe,
    options: WindowOptions,
    theme: GeneratedTheme,
    launch: LaunchAssets,
) -> TestResult {
    let endpoint = probe.endpoint();
    let client = foundation_netio::default_http_client();
    let limits = WireLimits::default();
    let transport = Arc::new(HttpActionTransport::new(
        format!("{endpoint}/action"),
        Arc::clone(&client),
        limits,
    ));
    let streams = DesktopStreams::new(endpoint, client, limits)?;
    run_remote_action_with_streams(
        transport,
        "native_overlap_case".into(),
        streams,
        options,
        theme,
        launch,
    )?;
    Ok(())
}

struct StopServer(Arc<ShutdownSignal>);

impl Drop for StopServer {
    fn drop(&mut self) {
        self.0.turn_on();
    }
}

fn remote(
    ctx: Ctx,
    options: WindowOptions,
    theme: GeneratedTheme,
    launch: LaunchAssets,
) -> TestResult {
    let app = component_explorer::server::app(ctx)?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    let stop = Arc::new(ShutdownSignal::new());
    let signal = Arc::clone(&stop);
    let transport = Arc::new(HttpActionTransport::new(
        format!("http://{address}/action"),
        foundation_netio::default_http_client(),
        WireLimits::default(),
    ));
    thread::scope(|scope| {
        scope.spawn(move || {
            app.server(&address.to_string())
                .serve_with_listener(&listener, &signal);
        });
        let _stop_server = StopServer(stop);
        run_remote_action(transport, INITIAL_VIEW.into(), options, theme, launch)
    })?;
    Ok(())
}

async fn stories_scroll_scenario(mut app: DesktopControl, ctx: &Ctx) -> Result<(), DesktopError> {
    let scroll = "story-results-scroll";
    act(&mut app, ctx, "catalog-stories").await?;
    let (_, limit) = app.scroll_travel(scroll)?;
    check(limit > 0.0, "Stories must have a scrollable viewport")?;
    app.wheel(scroll, -limit)?;
    let (offset, _) = app.scroll_travel(scroll)?;
    check(
        (offset - limit).abs() < 1.0,
        format!("A wheel reaches the final story: scroll {offset}/{limit}"),
    )?;
    act(&mut app, ctx, "message-held-retry").await?;
    app.action_input("message-retry-attachment")?;
    act(&mut app, ctx, "show-catalog").await?;
    app.action_input("message-held-retry")?;
    let (_, returned_limit) = app.scroll_travel(scroll)?;
    check(
        returned_limit > 0.0,
        "Back returns to the scrollable Stories viewport",
    )?;
    Ok(())
}

async fn scenario(
    mut app: DesktopControl,
    ctx: Ctx,
    local_core: Option<Arc<NativeCore>>,
    server_probe: Option<overlap::ServerProbe>,
    push_failure: Option<overlap::PushFailure>,
) -> Result<(), DesktopError> {
    if let (Some(core), Some(failure)) = (&local_core, push_failure) {
        return overlap::verify_failure(&mut app, &ctx, core, failure).await;
    }
    let observer = CurrentApplicationInspector::prepare(
        #[cfg(target_os = "linux")]
        &ctx,
    )
    .await
    .map_err(|error| failure(error.to_string()))?;
    if let Some(probe) = server_probe {
        return probe.run(&mut app, &ctx, &observer).await;
    }
    act(&mut app, &ctx, "catalog-stories").await?;
    components::settings(&mut app, &ctx, &observer).await?;
    forms::forms(&mut app, &ctx, &observer).await?;
    check_focused_command(&mut app, &ctx, &observer).await?;
    check_other_cases(&mut app, &ctx, &observer).await?;
    if let Some(core) = local_core {
        overlap::local(&mut app, &ctx, &observer, &core).await?;
    }
    Ok(())
}

async fn check_focused_command(
    app: &mut DesktopControl,
    ctx: &Ctx,
    observer: &CurrentApplicationInspector,
) -> Result<(), DesktopError> {
    act(app, ctx, "focused-command").await?;
    expect(app, "file-command", "File")?;
    let english = accessible_text(observer, &[("file-command", "File")]).await?;
    app.focus("file-command")?;
    act(app, ctx, "refresh-file-list").await?;
    expect(app, "next-file", "Archive")?;
    check(
        app.is_focused("file-command")?,
        "File focus after list update",
    )?;
    act(app, ctx, "language-fr").await?;
    expect(app, "file-command", "Fichier")?;
    accessible_text(
        observer,
        &[
            ("file-command", "Fichier"),
            ("next-file", "Archive"),
            ("private-file-name", "File"),
        ],
    )
    .await?;
    check(
        app.is_focused("file-command")?,
        "File focus after language change",
    )?;
    expect(app, "private-file-name", "File")?;
    app.enter()?;
    wait_for_reply(app, ctx).await?;
    expect(app, "file-menu-count", "Ouvertures du menu Fichier : 1")?;
    act(app, ctx, "language-ar").await?;
    expect(app, "file-command", "ملف")?;
    let arabic = accessible_text(
        observer,
        &[("file-command", "ملف"), ("private-file-name", "File")],
    )
    .await?;
    let english_bounds = english.elements["file-command"]
        .bounds
        .ok_or_else(|| failure("The English command has no native bounds"))?;
    let arabic_bounds = arabic.elements["file-command"]
        .bounds
        .ok_or_else(|| failure("The Arabic command has no native bounds"))?;
    check(
        english.window == arabic.window
            && arabic_bounds.x > english_bounds.x + english_bounds.width,
        format!(
            "The same window moves File to the right for Arabic: English x={}, Arabic x={}",
            english_bounds.x, arabic_bounds.x,
        ),
    )?;
    expect(app, "private-file-name", "File")?;
    check(
        app.is_focused("file-command")?,
        "File focus survives the change to Arabic",
    )?;
    act(app, ctx, "language-en").await?;
    let restored = accessible_text(observer, &[("file-command", "File")]).await?;
    let restored_bounds = restored.elements["file-command"]
        .bounds
        .ok_or_else(|| failure("The restored English command has no native bounds"))?;
    check(
        restored.window == english.window && (restored_bounds.x - english_bounds.x).abs() < 2.0,
        "The command returns to its original left edge",
    )?;
    println!(
        "Native command x positions: English {:.1}, Arabic {:.1}, restored English {:.1}",
        english_bounds.x, arabic_bounds.x, restored_bounds.x,
    );
    act(app, ctx, "show-catalog").await?;

    Ok(())
}

async fn check_other_cases(
    app: &mut DesktopControl,
    ctx: &Ctx,
    observer: &CurrentApplicationInspector,
) -> Result<(), DesktopError> {
    for (case, language, observations) in [
        (
            "missing-command",
            Some("language-fr"),
            &[("file-command", "File")][..],
        ),
        ("updated-list", None, &[("file-command", "Fichier")][..]),
        ("concurrent-list", None, &[("file-command", "Fichier")][..]),
        (
            "photo-order",
            Some("language-ja"),
            &[
                ("photo-counter", "5枚中2枚目"),
                ("selected-photo", "選択中の写真：2枚目"),
            ][..],
        ),
        (
            "private-name",
            Some("language-fr"),
            &[("private-file-name", "File {draft}")][..],
        ),
        (
            "missing-counter",
            Some("language-fr"),
            &[
                ("photo-counter", "Photo 2 of 5"),
                ("file-command", "Fichier"),
            ][..],
        ),
    ] {
        act(app, ctx, case).await?;
        if case == "updated-list" {
            act(app, ctx, "language-fr").await?;
        }
        if case == "concurrent-list" {
            act(app, ctx, "language-en").await?;
        }
        if case == "updated-list" || case == "concurrent-list" {
            act(app, ctx, "refresh-file-list").await?;
            expect(app, "next-file", "Archive")?;
        }
        if let Some(language) = language.or((case == "concurrent-list").then_some("language-fr")) {
            act(app, ctx, language).await?;
        }
        accessible_text(observer, observations).await?;
        if case == "missing-command" {
            act(app, ctx, "file-command").await?;
            expect(app, "file-menu-count", "Ouvertures du menu Fichier : 1")?;
        }
        expect(
            app,
            "private-file-name",
            if case == "private-name" {
                "File {draft}"
            } else {
                "File"
            },
        )?;
        act(app, ctx, "show-catalog").await?;
    }
    Ok(())
}

struct ActionTiming {
    timeout: Duration,
    poll_interval: Duration,
}

impl ActionTiming {
    fn from_env() -> TestResult<Self> {
        let poll_ms = match std::env::var("EWE_EXPLORER_REVIEW_POLL_MS") {
            Ok(value) => value.parse::<std::num::NonZeroU64>()?.get(),
            Err(std::env::VarError::NotPresent) => 20,
            Err(error) => return Err(error.into()),
        };
        Ok(Self {
            timeout: runner::test_timeout()?,
            poll_interval: Duration::from_millis(poll_ms),
        })
    }

    async fn invoke(
        &self,
        app: &mut DesktopControl,
        ctx: &Ctx,
        name: &str,
    ) -> Result<(), DesktopError> {
        self.start(app, ctx, name).await?;
        wait_for_reply(app, ctx)
            .await
            .map_err(|error| failure(format!("{name}: {error}")))
    }

    async fn start(
        &self,
        app: &mut DesktopControl,
        ctx: &Ctx,
        name: &str,
    ) -> Result<(), DesktopError> {
        self.when_ready(ctx, name, || {
            app.try_invoke(name).map(|accepted| accepted.then_some(()))
        })
        .await
    }

    async fn start_held(
        &self,
        app: &mut DesktopControl,
        ctx: &Ctx,
        name: &str,
    ) -> Result<DesktopReplyHold, DesktopError> {
        self.when_ready(ctx, name, || app.try_invoke_held(name))
            .await
    }

    async fn when_ready<T>(
        &self,
        ctx: &Ctx,
        name: &str,
        mut attempt: impl FnMut() -> Result<Option<T>, DesktopError>,
    ) -> Result<T, DesktopError> {
        let clock = ctx.clock();
        let timer = ctx
            .require_env()
            .map_err(|error| failure(error.to_string()))?
            .timer()
            .ok_or_else(|| failure("No host timer"))?;
        let deadline = clock.now() + self.timeout;
        loop {
            if let Some(accepted) =
                attempt().map_err(|error| failure(format!("{name}: {error}")))?
            {
                return Ok(accepted);
            }
            let now = clock.now();
            if now >= deadline {
                return Err(failure(format!("{name}: the surface stayed busy")));
            }
            timer
                .sleep_until(ctx.clone(), (now + self.poll_interval).min(deadline))
                .await;
        }
    }
}

async fn act(app: &mut DesktopControl, ctx: &Ctx, name: &str) -> Result<(), DesktopError> {
    ActionTiming::from_env()
        .map_err(|error| failure(error.to_string()))?
        .invoke(app, ctx, name)
        .await
}

async fn accessible_text(
    observer: &CurrentApplicationInspector,
    expected: &[(&str, &str)],
) -> Result<WindowObservation, DesktopError> {
    let observation = observer
        .observe(WindowRequest {
            required: expected
                .iter()
                .map(|(name, _)| ElementSelector {
                    id: (*name).into(),
                    role: if *name == "file-command" {
                        ElementRole::Button
                    } else {
                        ElementRole::Text
                    },
                    require_bounds: true,
                    border: None,
                })
                .collect(),
            ..WindowRequest::default()
        })
        .await
        .map_err(|error| failure(error.to_string()))?;
    for (name, text) in expected {
        let actual = &observation.elements[*name].text;
        check(
            actual == text,
            format!("{name}: accessibility exposed {actual:?}, expected {text:?}"),
        )?;
    }
    Ok(observation)
}

async fn wait_for_reply(app: &mut DesktopControl, ctx: &Ctx) -> Result<(), DesktopError> {
    let clock = ctx.clock();
    let timer = ctx
        .require_env()
        .map_err(|error| failure(error.to_string()))?
        .timer()
        .ok_or_else(|| failure("No host timer"))?;
    let deadline = clock.now() + Duration::from_secs(8);
    loop {
        let now = clock.now();
        if !app.pending()? {
            // Give the owning window one frame to consume the updated view.
            timer
                .sleep_until(ctx.clone(), now + Duration::from_millis(75))
                .await;
            return Ok(());
        }
        if now >= deadline {
            return Err(failure("The window did not apply the action reply"));
        }
        timer
            .sleep_until(ctx.clone(), now + Duration::from_millis(20))
            .await;
    }
}

fn expect(app: &mut DesktopControl, name: &str, expected: &str) -> Result<(), DesktopError> {
    let observed = app.text(name)?;
    check(
        observed == expected,
        format!("{name}: expected {expected:?}, read {observed:?}"),
    )
}

fn check(condition: bool, detail: impl Into<String>) -> Result<(), DesktopError> {
    if condition {
        Ok(())
    } else {
        Err(failure(detail))
    }
}

fn failure(detail: impl Into<String>) -> DesktopError {
    DesktopError::Window {
        detail: detail.into(),
    }
}

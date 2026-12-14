//! Run the language cases in one owned native window per host.

use std::{net::TcpListener, sync::Arc, thread, time::Duration};

use foundation_context::Ctx;
use foundation_resources::BundledLaunchAssets;
use foundation_ui_http::http::ShutdownSignal;
use foundation_ui_native::{
    desktop::{
        run_action, run_remote_action, DesktopControl, DesktopError, GeneratedTheme,
        HttpActionTransport, LaunchAssets, TitlebarOptions, WindowOptions,
    },
    infrastructure::testing::desktop::{
        CurrentApplicationInspector, ElementRole, ElementSelector, WindowObservation, WindowRequest,
    },
    NativeCore, NativePlatform,
};
use foundation_ui_wire::WireLimits;

#[path = "desktop/runner.rs"]
mod runner;

type TestResult = Result<(), Box<dyn std::error::Error + Send + Sync>>;
const INITIAL_VIEW: &str = "component_catalog";

#[foundation_core::valtron::valtron(seed = 0)]
fn main() -> TestResult {
    match std::env::var("EWE_EXPLORER_DESKTOP_MODE").as_deref() {
        Ok("local") => run_window("local"),
        Ok("server") => run_window("server"),
        Ok("all") => runner::run(),
        Err(std::env::VarError::NotPresent) if runner::dedicated_runner() => runner::run(),
        _ => Err(
            "Set EWE_EXPLORER_DESKTOP_MODE to local, server, or all on an isolated display".into(),
        ),
    }
}

fn run_window(mode: &'static str) -> TestResult {
    if cfg!(target_os = "macos") && std::env::var("EWE_EXPLORER_MAC_PANEL").as_deref() != Ok("1") {
        return Err("Set EWE_EXPLORER_MAC_PANEL=1 only for an approved, guarded panel test".into());
    }
    let ctx = foundation_core::env::try_host()?;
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
            dark: 0x001D_1E22,
        },
        "Component explorer",
    )
    .with_test_scenario(move |control| async move {
        let result = scenario(control, scenario_ctx).await;
        match &result {
            Ok(()) => println!("{}", runner::receipt(mode)),
            Err(error) => {
                eprintln!("Desktop language cases failed in {mode} mode: {error}");
                // AppKit can terminate the process before the host returns the error.
                #[cfg(target_os = "macos")]
                std::process::exit(1);
            }
        }
        result
    });
    let theme = GeneratedTheme::from_static("", &[]);

    match mode {
        "local" => {
            component_explorer::install(&ctx);
            let core = NativeCore::builder(
                NativePlatform::Desktop,
                ctx,
                component_explorer::registry::<false>()?,
            )
            .build();
            run_action(core, format!("host:{INITIAL_VIEW}"), options, theme, launch)?;
        }
        "server" => remote(ctx, options, theme, launch)?,
        _ => return Err("Set EWE_EXPLORER_DESKTOP_MODE to local or server".into()),
    }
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

async fn scenario(mut app: DesktopControl, ctx: Ctx) -> Result<(), DesktopError> {
    let observer = CurrentApplicationInspector::prepare(
        #[cfg(target_os = "linux")]
        &ctx,
    )
    .await
    .map_err(|error| failure(error.to_string()))?;
    check_focused_command(&mut app, &ctx, &observer).await?;
    check_other_cases(&mut app, &ctx, &observer).await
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

async fn act(app: &mut DesktopControl, ctx: &Ctx, name: &str) -> Result<(), DesktopError> {
    app.invoke(name)?;
    wait_for_reply(app, ctx).await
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

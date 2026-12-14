//! Capture all named Explorer routes inside one approved macOS review window.

use std::{
    collections::BTreeSet,
    env,
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    process::{self, Command},
    sync::Arc,
    time::Duration,
};

use component_explorer::{desktop_assets, REFERENCE_PANELS};
use foundation_context::Ctx;
use foundation_ui_native::{
    desktop::{
        point, px, run_action, run_remote_action, size, Bounds, DesktopControl, DesktopError,
        HttpActionTransport, TitlebarOptions, WindowBounds, WindowOptions,
    },
    NativeCore, NativePlatform,
};
use foundation_ui_wire::WireLimits;

use super::{failure, runner::test_timeout, wait_for_reply, TestResult};

pub(super) fn run() -> TestResult {
    if env::var("EWE_EXPLORER_MAC_PANEL").as_deref() != Ok("1") {
        return Err("The approved review requires the guarded desktop panel".into());
    }
    let destination = PathBuf::from(
        env::var_os("EWE_EXPLORER_REVIEW_DIR")
            .ok_or("Set EWE_EXPLORER_REVIEW_DIR to the directory for this capture run")?,
    );
    let helper =
        PathBuf::from(env::var_os("EWE_EXPLORER_REVIEW_WINDOW_HELPER").ok_or(
            "Set EWE_EXPLORER_REVIEW_WINDOW_HELPER to the compiled window inspection helper",
        )?);
    let revision = env::var("EWE_EXPLORER_REVIEW_REVISION")?;
    let driver = env::var("EWE_EXPLORER_REVIEW_DRIVER_HASH").unwrap_or_else(|_| "signed".into());
    let server = env::var("EWE_EXPLORER_REVIEW_SERVER").ok();
    let mode = if server.is_some() { "server" } else { "local" };
    let size_setting = env::var("EWE_EXPLORER_REVIEW_SIZE").unwrap_or_else(|_| "1320x1000".into());
    let (width, height) = size_setting
        .split_once('x')
        .ok_or("Set EWE_EXPLORER_REVIEW_SIZE to widthxheight in points")?;
    let (width, height) = (
        width.parse::<std::num::NonZeroU16>()?,
        height.parse::<std::num::NonZeroU16>()?,
    );
    let ctx = foundation_core::env::try_host()?;
    let theme = desktop_assets::native_theme()?;
    let scenario_context = ctx.clone();
    let timing = ActionTiming::from_env()?;
    let launch = desktop_assets::launch_assets().with_test_scenario(move |desktop| async move {
        let result = sweep(
            desktop,
            &scenario_context,
            ReviewSettings {
                directory: &destination,
                helper: &helper,
                mode,
                revision: &revision,
                driver: &driver,
                timing,
            },
        )
        .await;
        if let Err(error) = &result {
            eprintln!("{error}");
            process::exit(1);
        }
        result
    });
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: point(px(80.), px(80.)),
            size: size(px(f32::from(width.get())), px(f32::from(height.get()))),
        })),
        titlebar: Some(TitlebarOptions {
            title: Some("Component explorer review".into()),
            ..TitlebarOptions::default()
        }),
        ..WindowOptions::default()
    };
    if let Some(endpoint) = server {
        let transport = Arc::new(HttpActionTransport::new(
            format!("{}/action", endpoint.trim_end_matches('/')),
            foundation_netio::default_http_client(),
            WireLimits::default(),
        ));
        run_remote_action(
            transport,
            "component_catalog".into(),
            options,
            theme,
            launch,
        )?;
    } else {
        component_explorer::install(&ctx);
        let core = NativeCore::builder(
            NativePlatform::Desktop,
            ctx,
            component_explorer::registry::<false>()?,
        )
        .build();
        run_action(
            core,
            "host:component_catalog".into(),
            options,
            theme,
            launch,
        )?;
    }
    Ok(())
}

struct ReviewSettings<'a> {
    directory: &'a Path,
    helper: &'a Path,
    mode: &'a str,
    revision: &'a str,
    driver: &'a str,
    timing: ActionTiming,
}

async fn sweep(
    mut desktop: DesktopControl,
    ctx: &Ctx,
    settings: ReviewSettings<'_>,
) -> Result<(), DesktopError> {
    let ReviewSettings {
        directory,
        helper,
        mode,
        revision,
        driver,
        timing,
    } = settings;
    wait_for_reply(&mut desktop, ctx).await?;
    let appearance = if desktop.is_dark()? { "dark" } else { "light" };
    let mut capture = Capture::open(directory, helper, mode, revision, driver, appearance)?;
    let components = desktop.named_actions("catalog-content")?;
    let actual: BTreeSet<_> = components.iter().map(String::as_str).collect();
    if !REFERENCE_PANELS
        .into_iter()
        .all(|target| actual.contains(target))
    {
        return Err(failure(
            "The review could not find all component card actions",
        ));
    }
    gallery(
        &mut desktop,
        ctx,
        &mut capture,
        "components",
        "component-results-scroll",
    )
    .await?;

    timing.invoke(&mut desktop, ctx, "Dialog").await?;
    desktop.action_input("panel-back")?;
    capture.image("components", "Dialog", "components/Dialog.png", "")?;
    timing
        .invoke(&mut desktop, ctx, "dialog-share-open")
        .await?;
    desktop.action_input("dialog-share-cancel")?;
    capture.image(
        "components",
        "Dialog/share",
        "components/Dialog-share.png",
        "",
    )?;
    timing
        .invoke(&mut desktop, ctx, "dialog-share-access")
        .await?;
    desktop.action_input("dialog-share-edit")?;
    capture.image(
        "components",
        "Dialog/share-access",
        "components/Dialog-share-access.png",
        "",
    )?;
    timing
        .invoke(&mut desktop, ctx, "dialog-share-cancel")
        .await?;
    timing.invoke(&mut desktop, ctx, "panel-back").await?;

    timing.invoke(&mut desktop, ctx, "catalog-stories").await?;
    let stories = desktop.named_actions("story-catalog-content")?;
    if stories.len() != 28 || stories.iter().collect::<BTreeSet<_>>().len() != stories.len() {
        return Err(failure(format!(
            "Expected 28 unique Story actions, received {}",
            stories.len()
        )));
    }
    gallery(
        &mut desktop,
        ctx,
        &mut capture,
        "stories",
        "story-results-scroll",
    )
    .await?;
    timing
        .invoke(&mut desktop, ctx, "catalog-components")
        .await?;

    for target in REFERENCE_PANELS
        .into_iter()
        .filter(|target| *target != "Dialog")
    {
        timing.invoke(&mut desktop, ctx, target).await?;
        desktop.action_input("panel-back")?;
        capture.image(
            "components",
            target,
            &format!("components/{target}.png"),
            "",
        )?;
        timing.invoke(&mut desktop, ctx, "panel-back").await?;
    }
    timing.invoke(&mut desktop, ctx, "catalog-stories").await?;
    for target in &stories {
        timing.invoke(&mut desktop, ctx, target).await?;
        desktop.action_input("show-catalog")?;
        capture.image("stories", target, &format!("stories/{target}.png"), "")?;
        timing.invoke(&mut desktop, ctx, "show-catalog").await?;
    }
    println!(
        "Captured {} component details and {} story details in window {}",
        REFERENCE_PANELS.len(),
        stories.len(),
        capture.window
    );
    Ok(())
}

struct ActionTiming {
    timeout: Duration,
    poll_interval: Duration,
}

impl ActionTiming {
    fn from_env() -> TestResult<Self> {
        let poll_ms = match env::var("EWE_EXPLORER_REVIEW_POLL_MS") {
            Ok(value) => value.parse::<std::num::NonZeroU64>()?.get(),
            Err(env::VarError::NotPresent) => 20,
            Err(error) => return Err(error.into()),
        };
        Ok(Self {
            timeout: test_timeout()?,
            poll_interval: Duration::from_millis(poll_ms),
        })
    }

    async fn invoke(
        &self,
        desktop: &mut DesktopControl,
        ctx: &Ctx,
        name: &str,
    ) -> Result<(), DesktopError> {
        let clock = ctx.clock();
        let timer = ctx
            .require_env()
            .map_err(|error| failure(error.to_string()))?
            .timer()
            .ok_or_else(|| failure("No host timer"))?;
        let deadline = clock.now() + self.timeout;
        loop {
            if desktop
                .try_invoke(name)
                .map_err(|error| failure(format!("{name}: {error}")))?
            {
                break;
            }
            let now = clock.now();
            if now >= deadline {
                return Err(failure(format!("{name}: the surface stayed busy")));
            }
            timer
                .sleep_until(ctx.clone(), now + self.poll_interval)
                .await;
        }
        wait_for_reply(desktop, ctx)
            .await
            .map_err(|error| failure(format!("{name}: {error}")))
    }
}

async fn gallery(
    desktop: &mut DesktopControl,
    ctx: &Ctx,
    capture: &mut Capture<'_>,
    section: &str,
    viewport: &str,
) -> Result<(), DesktopError> {
    let (start, maximum) = desktop.scroll_travel(viewport)?;
    let step = desktop.scroll_height(viewport)? * 0.75;
    if step <= 0.0 {
        return Err(failure(format!(
            "The viewport {viewport} has no painted height"
        )));
    }
    if start > 0.0 {
        desktop.wheel(viewport, start)?;
        wait_for_reply(desktop, ctx).await?;
    }
    let mut page = 0;
    loop {
        let (offset, _) = desktop.scroll_travel(viewport)?;
        let path = format!("{section}/gallery-{page}.png");
        capture.image(section, viewport, &path, &offset.to_string())?;
        if maximum - offset < 1.0 {
            desktop.wheel(viewport, offset)?;
            wait_for_reply(desktop, ctx).await?;
            return Ok(());
        }
        desktop.wheel(viewport, -(maximum - offset).min(step))?;
        wait_for_reply(desktop, ctx).await?;
        if desktop.scroll_travel(viewport)?.0 <= offset {
            return Err(failure(format!("{viewport} did not scroll from {offset}")));
        }
        page += 1;
    }
}

struct Capture<'a> {
    directory: &'a Path,
    window: u64,
    report: BufWriter<File>,
}

impl<'a> Capture<'a> {
    fn open(
        directory: &'a Path,
        helper: &Path,
        mode: &str,
        revision: &str,
        driver: &str,
        appearance: &str,
    ) -> Result<Self, DesktopError> {
        let output = Command::new(helper)
            .arg(process::id().to_string())
            .output()
            .map_err(|error| failure(format!("Inspect the review window: {error}")))?;
        if !output.status.success() {
            return Err(failure(format!(
                "Inspect the single review window: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
        let window = serde_json::from_slice::<serde_json::Value>(&output.stdout)
            .map_err(|error| failure(format!("Read the review window data: {error}")))?
            .get("window")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| failure("The reader returned no window identifier"))?;
        fs::create_dir(directory)
            .map_err(|error| failure(format!("Create the review directory: {error}")))?;
        for section in ["components", "stories"] {
            fs::create_dir(directory.join(section)).map_err(|error| failure(error.to_string()))?;
        }
        fs::write(directory.join("window.json"), &output.stdout)
            .map_err(|error| failure(error.to_string()))?;
        let report = File::create(directory.join("paths.tsv"))
            .map_err(|error| failure(error.to_string()))?;
        let mut report = BufWriter::new(report);
        writeln!(report, "host\trevision\tmode\twindow\ttheme\ttext_size\tdriver_hash\nmacOS\t{revision}\t{mode}\t{window}\t{appearance}\tdefault\t{driver}\nsection\tname\tpath\toffset")
            .map_err(|error| failure(error.to_string()))?;
        Ok(Self {
            directory,
            window,
            report,
        })
    }

    fn image(
        &mut self,
        section: &str,
        name: &str,
        path: &str,
        offset: &str,
    ) -> Result<(), DesktopError> {
        let output = self.directory.join(path);
        let status = Command::new("/usr/sbin/screencapture")
            .args(["-x", "-l", &self.window.to_string()])
            .arg(&output)
            .status()
            .map_err(|error| failure(format!("Capture {path}: {error}")))?;
        if !status.success() || !fs::metadata(&output).is_ok_and(|file| file.len() > 0) {
            return Err(failure(format!(
                "The capture for {name} did not produce {path}"
            )));
        }
        writeln!(self.report, "{section}\t{name}\t{path}\t{offset}")
            .and_then(|()| self.report.flush())
            .map_err(|error| failure(format!("Record {path}: {error}")))
    }
}

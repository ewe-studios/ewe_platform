//! Verify that a single desktop window follows server replacements.

use std::{
    env,
    io::{self, Write},
};

use component_explorer::desktop_assets::{launch_assets, native_theme};
use foundation_ui_native::desktop::{
    point, px, run_live_remote_action, size, Bounds, LiveDesktopConfig, LiveDesktopReload,
    WindowBounds,
};

use super::{
    act, expect, wait_for_reply, ActionTiming, Ctx, DesktopControl, DesktopError, DesktopStreams,
    TestResult, TitlebarOptions, WindowOptions, WireLimits, INITIAL_VIEW,
};

pub(super) fn run() -> TestResult {
    if cfg!(target_os = "macos") && env::var("EWE_EXPLORER_MAC_PANEL").as_deref() != Ok("1") {
        return Err("Use the guarded desktop panel on the Mac".into());
    }
    let endpoint = env::var("EWE_EXPLORER_LIVE_ENDPOINT")?;
    let streams = DesktopStreams::new(
        &endpoint,
        foundation_netio::default_http_client(),
        WireLimits::default(),
    )?;
    let width = env::var("EWE_EXPLORER_LIVE_WIDTH")
        .ok()
        .map(|width| width.parse::<std::num::NonZeroU16>())
        .transpose()?;
    let options = WindowOptions {
        window_bounds: width.map(|width| {
            WindowBounds::Windowed(Bounds {
                origin: point(px(80.), px(80.)),
                size: size(px(f32::from(width.get())), px(760.)),
            })
        }),
        titlebar: Some(TitlebarOptions {
            title: Some("Explorer restart check".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let ctx = foundation_core::env::try_host()?;
    let timing = ActionTiming::from_env()?;
    let config = LiveDesktopConfig::new("/action", "/live", "reload-catalog");
    let reload = config.reload_handle();
    let launch = launch_assets().with_test_scenario(move |mut app| async move {
        let result = check_restarts(&mut app, &ctx, &timing, &reload).await;
        if let Err(error) = &result {
            eprintln!("Live desktop failed. {error}");
            #[cfg(target_os = "macos")]
            std::process::exit(1);
        }
        result
    });
    run_live_remote_action(
        streams,
        INITIAL_VIEW.into(),
        config,
        options,
        native_theme()?,
        launch,
    )?;
    Ok(())
}

async fn refreshed(
    app: &mut DesktopControl,
    ctx: &Ctx,
    timing: &ActionTiming,
    previous: u64,
) -> Result<(), DesktopError> {
    timing
        .when_ready(ctx, "Fresh desktop session", || {
            Ok((app.live_generation()? > previous).then_some(()))
        })
        .await?;
    wait_for_reply(app, ctx).await?;
    println!("LIVE generation {}", app.live_generation()?);
    Ok(())
}

fn route(app: &mut DesktopControl, expected: &str) -> Result<(), DesktopError> {
    let actual = app.live_route()?;
    super::check(
        actual == expected,
        format!("Expected {expected}, read {actual}"),
    )?;
    expect(app, "reload-catalog", "Reload catalog")?;
    println!("LIVE displayed {actual}");
    Ok(())
}

fn request_restart(page: &str) -> Result<(), DesktopError> {
    println!("LIVE restart {page}");
    io::stdout()
        .flush()
        .map_err(|error| super::failure(error.to_string()))
}

async fn check_restarts(
    app: &mut DesktopControl,
    ctx: &Ctx,
    timing: &ActionTiming,
    reload: &LiveDesktopReload,
) -> Result<(), DesktopError> {
    wait_for_reply(app, ctx).await?;
    expect(app, "gallery-heading", "Components")?;
    route(app, "catalog")?;
    act(app, ctx, "Accordion").await?;
    expect(app, "panel-title", "Accordion")?;
    route(app, "component/Accordion")?;
    let initial = app.live_generation()?;
    let held = timing.start_held(app, ctx, "panel-back").await?;
    held.wait_ready().await?;
    super::check(app.pending()?, "Expected a pending reply")?;
    request_restart("component")?;
    // The fixture waits for this observation before it starts the replacement.
    wait_for_reply(app, ctx).await?;
    super::check(
        app.live_generation()? == initial,
        "The server is still offline",
    )?;
    expect(app, "panel-title", "Accordion")?;
    route(app, "component/Accordion")?;
    println!("LIVE offline component visible");
    io::stdout()
        .flush()
        .map_err(|error| super::failure(error.to_string()))?;
    refreshed(app, ctx, timing, initial).await?;
    expect(app, "panel-title", "Accordion revised")?;
    route(app, "component/Accordion")?;
    held.release()?;
    wait_for_reply(app, ctx).await?;
    expect(app, "panel-title", "Accordion revised")?;
    route(app, "component/Accordion")?;
    println!("LIVE previous reply cannot replace the new component");

    let generation = app.live_generation()?;
    act(app, ctx, "reload-catalog").await?;
    refreshed(app, ctx, timing, generation).await?;
    expect(app, "gallery-heading", "Components")?;
    route(app, "catalog")?;
    act(app, ctx, "catalog-stories").await?;
    expect(app, "gallery-heading", "Stories")?;
    route(app, "stories")?;
    act(app, ctx, "product-updates").await?;
    expect(app, "show-catalog", "Back to revised stories")?;
    route(app, "story/product-updates")?;
    let story = app.live_generation()?;
    request_restart("story")?;
    refreshed(app, ctx, timing, story).await?;
    expect(app, "show-catalog", "Back to stories")?;
    route(app, "story/product-updates")?;
    let generation = app.live_generation()?;
    reload.reload_catalog()?;
    refreshed(app, ctx, timing, generation).await?;
    expect(app, "gallery-heading", "Components")?;
    route(app, "catalog")?;
    act(app, ctx, "catalog-stories").await?;
    expect(app, "gallery-heading", "Stories")?;
    route(app, "stories")?;
    println!("LIVE verified");
    Ok(())
}

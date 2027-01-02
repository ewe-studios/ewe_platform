//! Check browser startup, storage, private files, and animation captures.

use std::{
    fmt::Write,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};

use foundation_browser::{web, BrowserDriver, LaunchConfig, Page, TestBrowserProfile};
use foundation_netio::{
    http::{ClientRequestBuilder, NativeHttpClient},
    shared::{
        client::{body_reader::AsyncSendSafeBody, SystemDnsResolver},
        http::{SimpleHeader, SimpleHeaders, SimpleMethod, Status},
    },
};
use futures_util::StreamExt;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use ui_gallery::{surface::GalleryCommand, ServerReference};

use super::{
    choose_thumbnail, click_thumbnail_overlay, gallery_url, open_gallery, publish_images,
    select_files, wait_for_named_image, wait_for_sync, with_gallery_page, DriverError,
    GalleryFiles, GallerySource, NamedImage, DESKTOP_HEIGHT, DESKTOP_WIDTH,
};

const ACTIVE_IMAGE: &str = "#current-photo";
const LOCAL_THUMBNAILS: &str = "#thumbnails .thumbnail.local";
const SELECTED_THUMBNAIL: &str = "#thumbnails .thumbnail.is-current .thumbnail-select";
const SLIDE: &str = "#stage .slide";
const RED_PIXEL: &str = concat!(
    "data:image/png;base64,",
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP4z8AAAAMBAQDJ/pLvAAAAAElFTkSuQmCC",
);
const GREEN_PIXEL: &str = concat!(
    "data:image/png;base64,",
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGNg+M8AAAICAQB7CYF4AAAAAElFTkSuQmCC",
);
const BLUE_PIXEL: &str = concat!(
    "data:image/png;base64,",
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGNgYPgPAAEDAQAIicLsAAAAAElFTkSuQmCC",
);

fn mode<const REMOTE: bool>() -> &'static str {
    if REMOTE {
        "remote"
    } else {
        "local"
    }
}

fn capture_directory() -> PathBuf {
    let workspace = Path::new(env!("EWE_GALLERY_WORKSPACE_DIR"));
    std::env::var_os("EWE_GALLERY_CAPTURES").map_or_else(
        || workspace.join(".gallery-acceptance.local/framework/browser"),
        PathBuf::from,
    )
}

pub(super) fn capture<const REMOTE: bool>(page: &Page<'_>, phase: &str) -> Result<(), DriverError> {
    let file = format!("{phase}-{}.png", mode::<REMOTE>());
    page.screenshot(capture_directory().join(file))?;
    Ok(())
}

fn tools(page: &Page<'_>) -> Result<(), DriverError> {
    assert!(
        foundation_browser::web::has_observation_tools(page)?,
        "load browser inspection tools"
    );
    Ok(())
}

fn startup<const REMOTE: bool>() -> Result<(), DriverError> {
    with_gallery_page::<REMOTE, _>("startup", &[], None, |page, url, _| {
        open_gallery(page, url)?;
        page.locator("#application")
            .expect()
            .to_have_attribute("data-gallery-mode", mode::<REMOTE>())?;
        page.locator("#stage").expect().to_have_count(1)?;
        tools(page)?;
        page.decode_images("img")?;
        capture::<REMOTE>(page, "startup")
    })
}

fn production_runtime_starts_and_handles_input<const REMOTE: bool>() -> Result<(), DriverError> {
    let ctx = foundation_core::env::host();
    let source = GallerySource::start(ctx.clone())?;
    publish_images(
        &source,
        &["Coast".into(), "Forest".into()],
        "\"production\"",
    )?;
    let snapshot = format!(
        "{}/api/gallery/production/snapshot",
        source.server().endpoint()
    );
    let (_host, endpoint) = GalleryProcess::start(Some(&snapshot))?;
    let browser = foundation_browser::web::launch(ctx)?;
    let page = browser.new_page()?;
    let recording = page.record_requests()?;
    open_gallery(&page, &gallery_url::<REMOTE>(&endpoint, "production"))?;
    wait_for_sync(&page)?;
    assert!(page.is_cross_origin_isolated()?);
    page.locator("#application")
        .expect()
        .to_have_attribute("data-gallery-mode", mode::<REMOTE>())?;
    page.locator("#gallery.gallery-light")
        .expect()
        .to_be_visible()?;
    page.locator("#photo-title")
        .expect()
        .to_have_text("Coast")?;
    page.locator("#next").click()?;
    page.locator("#photo-title")
        .expect()
        .to_have_text("Forest")?;
    page.locator("#current-photo[src^='blob:']")
        .expect()
        .to_be_visible()?;
    page.locator("#theme").click()?;
    page.locator("#gallery.gallery-dark")
        .expect()
        .to_be_visible()?;

    let requests = recording.finish()?;
    assert!(requests
        .iter()
        .any(|request| { request.url.ends_with("/app/bundle.js") && request.method == "GET" }));
    assert!(requests.iter().all(|request| {
        !request.url.ends_with("/app/bundle.tools.js") && !request.url.contains("/turso/")
    }));
    capture::<REMOTE>(&page, "standalone")
}

fn standalone_applies_large_snapshot<const REMOTE: bool>() -> Result<(), DriverError> {
    let ctx = foundation_core::env::host();
    let source = GallerySource::start(ctx.clone())?;
    let default_limit = foundation_db::RusqliteConfig::memory().max_batch_len();
    let images: Vec<_> = (0..=default_limit)
        .map(|index| ServerReference {
            id: format!("image-{index}"),
            name: format!("Image {index}"),
            version: "first".into(),
            location: "/images/large-snapshot.jpg".into(),
        })
        .collect();
    source.provide_image("/images/large-snapshot.jpg", super::ARTWORK[0]);
    source.publish("\"large-snapshot\"", &images)?;
    let snapshot = format!(
        "{}/api/gallery/large-snapshot/snapshot",
        source.server().endpoint()
    );
    let (_host, endpoint) = GalleryProcess::start(Some(&snapshot))?;
    let browser = web::launch(ctx)?;
    let page = browser.new_page()?;
    let url = gallery_url::<REMOTE>(&endpoint, "large-snapshot");
    let deadline = std::env::var("EWE_GALLERY_LARGE_SYNC_TIMEOUT_MS")
        .map_or(Ok(Duration::from_secs(30)), |value| {
            value.parse::<u64>().map(Duration::from_millis)
        })?;
    let started = Instant::now();
    open_gallery(&page, &url)?;
    let ready = Instant::now();
    page.locator("#sync.synced")
        .expect()
        .timeout(deadline)
        .to_be_visible()?;
    tracing::info!(
        delivery = mode::<REMOTE>(),
        entries = images.len(),
        navigation_to_synced_ms = started.elapsed().as_millis(),
        ready_to_synced_ms = ready.elapsed().as_millis(),
        "The large Server snapshot completes synchronization"
    );
    page.locator("#photo-title")
        .expect()
        .to_have_text("Image 0")?;
    source.set_offline(true);
    source.remove_image("/images/large-snapshot.jpg");
    open_gallery(&page, &url)?;
    page.locator("#photo-title")
        .expect()
        .to_have_text("Image 0")?;
    page.locator("#current-photo[src^='blob:']")
        .expect()
        .to_be_visible()?;
    Ok(())
}

fn standalone_file_menu<const REMOTE: bool>() -> Result<(), DriverError> {
    let (_host, endpoint) = standalone_endpoint()?;
    let browser = foundation_browser::web::launch(foundation_core::env::host())?;
    let page = browser.new_page()?;
    page.set_viewport(DESKTOP_WIDTH, DESKTOP_HEIGHT)?;
    open_gallery(&page, &standalone_url::<REMOTE>(&endpoint))?;
    wait_for_sync(&page)?;
    page.locator("#empty-message").expect().to_be_visible()?;
    page.locator("#file").click()?;
    page.locator("#file-menu").expect().to_be_visible()?;
    page.locator("#add-images").expect().to_be_visible()?;
    page.locator("#add-folder").expect().to_be_visible()?;
    capture::<REMOTE>(&page, "standalone-file-menu")?;

    let files = page.origin_storage();
    files.write_file_from_url("Images", "First.png", RED_PIXEL)?;
    files.provide_picker_files("Images", &["First.png"])?;
    page.locator("#add-images").click()?;
    if let Err(error) = page.locator("#photo-title").expect().to_have_text("First") {
        let startup = page.locator("#application").attribute("data-error")?;
        let message = page.locator("#toast").text()?;
        let menu = page.locator("#file-menu").is_visible()?;
        capture::<REMOTE>(&page, "standalone-file-picker-error")?;
        return Err(format!(
            "{error}. Menu visible {menu}. Runtime {startup:?}. Message {message:?}"
        )
        .into());
    }
    page.locator("#current-slide.local #current-photo[src^='blob:']")
        .expect()
        .to_be_visible()?;

    files.write_file_from_url("Folder", "Second.png", GREEN_PIXEL)?;
    files.provide_picker_directory("Folder")?;
    page.locator("#file").click()?;
    page.locator("#file-menu").expect().to_be_visible()?;
    page.locator("#add-folder").click()?;
    page.locator("#thumbnails .thumbnail.local .thumbnail-select[aria-label='Show Second']")
        .expect()
        .to_be_visible()?;
    capture::<REMOTE>(&page, "standalone-imports")
}

fn standalone_url<const REMOTE: bool>(endpoint: &str) -> String {
    format!(
        "{}/?mode={}",
        endpoint.trim_end_matches('/'),
        mode::<REMOTE>()
    )
}

fn standalone_thumbnail_controls<const REMOTE: bool>() -> Result<(), DriverError> {
    let ctx = foundation_core::env::host();
    let source = GallerySource::start(ctx.clone())?;
    publish_images(
        &source,
        &["Coast".into(), "Forest".into(), "Dunes".into()],
        "\"thumbnails\"",
    )?;
    let snapshot = format!(
        "{}/api/gallery/gallery/snapshot",
        source.server().endpoint()
    );
    let (_host, endpoint) = GalleryProcess::start(Some(&snapshot))?;
    let browser = foundation_browser::web::launch(ctx)?;
    let page = browser.new_page()?;
    page.set_viewport(DESKTOP_WIDTH, DESKTOP_HEIGHT)?;
    let url = standalone_url::<REMOTE>(&endpoint);
    open_gallery(&page, &url)?;
    wait_for_sync(&page)?;
    page.locator("#thumbnails .thumbnail.server")
        .expect()
        .to_have_count(3)?;

    let files = page.origin_storage();
    let colors = [
        ("Red.png", RED_PIXEL),
        ("Green.png", GREEN_PIXEL),
        ("Blue.png", BLUE_PIXEL),
    ];
    for (name, pixel) in colors {
        files.write_file_from_url("Colors", name, pixel)?;
    }
    files.provide_picker_files("Colors", &colors.map(|(name, _)| name))?;
    page.locator("#file").click()?;
    page.locator("#add-images").expect().to_be_visible()?;
    page.locator("#add-images").click()?;
    page.locator(LOCAL_THUMBNAILS).expect().to_have_count(3)?;

    let started = Instant::now();
    page.locator("#next").click()?;
    assert_thumbnail(&page, "Forest")?;
    eprintln!(
        "{} arrow to rendered Forest: {:?}",
        mode::<REMOTE>(),
        started.elapsed()
    );

    for (name, part) in [
        ("Dunes", "img"),
        ("Coast", ".source-tag"),
        ("Green", "img"),
        ("Blue", ".source-tag"),
        ("Red", ".thumbnail-select"),
    ] {
        let thumbnail = thumbnail_named(name);
        let button = page.locator(&format!("{thumbnail} .thumbnail-select"));
        let hit = page.locator(&format!("{thumbnail} {part}"));
        button.scroll_into_view()?;
        let started = Instant::now();
        click_thumbnail_overlay(&button, &hit, (0.5, 0.5))?;
        assert_thumbnail(&page, name)?;
        eprintln!(
            "{} thumbnail {part} to rendered {name}: {:?}",
            mode::<REMOTE>(),
            started.elapsed()
        );
    }
    page.locator(&format!("{} .thumbnail-select", thumbnail_named("Green")))
        .press(" ")?;
    assert_thumbnail(&page, "Green")?;

    let blue = thumbnail_named("Blue");
    let blue_button = page.locator(&format!("{blue} .thumbnail-select"));
    click_thumbnail_overlay(&blue_button, &page.locator(&format!("{blue} img")), (0.5, 0.5))?;
    click_thumbnail_overlay(
        &blue_button,
        &page.locator(&format!("{blue} .source-tag")),
        (0.5, 0.5),
    )?;
    assert_thumbnail(&page, "Blue")?;
    open_gallery(&page, &url)?;
    wait_for_sync(&page)?;
    assert_thumbnail(&page, "Blue")?;
    capture::<REMOTE>(&page, "standalone-thumbnail-selection")
}

fn thumbnail_named(name: &str) -> String {
    format!("#thumbnails .thumbnail:has(.thumbnail-select[aria-label='Show {name}'])")
}

fn assert_thumbnail(page: &Page<'_>, name: &str) -> Result<(), DriverError> {
    page.locator("#photo-title").expect().to_have_text(name)?;
    let thumbnail = thumbnail_named(name);
    page.locator(&format!("{thumbnail}.is-current"))
        .expect()
        .to_be_visible()?;
    let source = page
        .locator(&format!("{thumbnail} img"))
        .attribute("src")?
        .ok_or("The selected thumbnail has no image source")?;
    page.locator(ACTIVE_IMAGE)
        .expect()
        .to_have_attribute("src", &source)?;
    Ok(())
}

fn standalone_endpoint() -> Result<(Option<GalleryProcess>, String), DriverError> {
    match std::env::var("EWE_GALLERY_MANUAL_URL") {
        Ok(endpoint) => Ok((None, endpoint)),
        Err(std::env::VarError::NotPresent) => {
            let (host, endpoint) = GalleryProcess::start(None)?;
            Ok((Some(host), endpoint))
        }
        Err(error) => Err(error.into()),
    }
}

fn file_keeps_focus_when_startup_sync_fails<const REMOTE: bool>() -> Result<(), DriverError> {
    with_gallery_page::<REMOTE, _>("file-focus", &[], None, |page, url, source| {
        source.set_offline(true);
        let release = source.pause_snapshot();
        open_gallery(page, url)?;
        page.locator("#sync.syncing").expect().to_be_visible()?;

        // A replacement button would lose focus and interrupt a click in progress.
        page.locator("#file").press("Escape")?;
        page.locator("#file:focus").expect().to_be_visible()?;
        release
            .try_send(())
            .map_err(|_| "Release the failed startup snapshot")?;
        page.locator("#sync.offline").expect().to_be_visible()?;
        page.locator("#file:focus").expect().to_be_visible()?;
        page.locator("#file").click()?;
        page.locator("#file-menu").expect().to_be_visible()?;
        Ok(())
    })
}

fn failed_startup_is_not_ready<const REMOTE: bool>() -> Result<(), DriverError> {
    let ctx = foundation_core::env::host();
    let source = GallerySource::start(ctx.clone())?;
    super::register_browser_application(
        source.server(),
        foundation_browser::web::Runtime::Production,
    )?;
    let browser = foundation_browser::web::launch(ctx)?;
    let page = browser.new_page()?;
    let url = standalone_url::<REMOTE>(source.server().endpoint());
    page.goto(&url)?;
    page.locator("#application[data-error]")
        .expect()
        .to_have_count(1)?;
    assert_eq!(page.locator("#application").attribute("data-ready")?, None);
    page.locator("#application").expect().to_be_hidden()?;
    page.locator("[data-foundation-failure][role='alert']")
        .expect()
        .to_be_visible()?;
    page.locator("[data-foundation-loading]")
        .expect()
        .to_be_hidden()?;
    capture::<REMOTE>(&page, "standalone-startup-error")?;

    // Restore the dependency, then retry through the document control.
    super::register_sqlite_worker(source.server())?;
    page.locator("[data-foundation-failure] a").click()?;
    let app = page.locator("#application[data-ready=true]");
    app.expect().to_be_visible()?;
    page.locator("#file").click()?;
    if let Err(failure) = page.locator("#file-menu").expect().to_be_visible() {
        let error = app.attribute("data-error")?;
        let sync = page.locator("#sync").attribute("class")?;
        capture::<REMOTE>(&page, "standalone-startup-retry-input-failed")?;
        return Err(format!(
            "First File click after Ready failed. Error {error:?}. Sync class {sync:?}. {failure}"
        )
        .into());
    }
    app.expect()
        .to_have_attribute("data-gallery-mode", mode::<REMOTE>())?;
    page.locator("[data-foundation-startup]")
        .expect()
        .to_be_hidden()?;
    Ok(())
}

fn restores_after_a_server_cache_file_retires<const REMOTE: bool>() -> Result<(), DriverError> {
    const GALLERY: &str = "retired-cache";
    with_gallery_page::<REMOTE, _>(
        GALLERY,
        &["Coast".into(), "Forest".into()],
        None,
        |page, url, source| {
            open_gallery(page, url)?;
            wait_for_sync(page)?;
            page.locator("#photo-title")
                .expect()
                .to_have_text("Coast")?;

            publish_images(source, &["Forest".into()], "\"retired-cache\"")?;
            let release = source.pause_snapshot();
            // The saved view still refers to Coast while the replacement snapshot waits.
            let digest = Sha256::digest(serde_json::to_vec(&[GALLERY, "Coast", "1"])?);
            let mut file = String::with_capacity(digest.len() * 2);
            for byte in digest {
                write!(file, "{byte:02x}")?;
            }
            page.origin_storage()
                .remove_file("ewe-gallery-media", &file)?;
            let reopened = open_gallery(page, url);
            release
                .try_send(())
                .map_err(|_| "Release the replacement snapshot")?;
            reopened?;

            wait_for_sync(page)?;
            page.locator("#photo-title")
                .expect()
                .to_have_text("Forest")?;
            page.locator("#current-photo[src^='blob:']")
                .expect()
                .to_be_visible()?;
            assert_eq!(page.locator("#application").attribute("data-error")?, None);
            capture::<REMOTE>(page, "reopen-after-cached-image-retires")
        },
    )
}

fn standalone_two_tabs<const REMOTE: bool>() -> Result<(), DriverError> {
    let (_host, endpoint) = standalone_endpoint()?;
    let directory = capture_directory().join("profiles");
    std::fs::create_dir_all(&directory)?;
    let ctx = foundation_core::env::host();
    let profile = TestBrowserProfile::create(directory, &ctx)?;
    let headless = !web::is_headful();
    let launch = || {
        BrowserDriver::launch(
            LaunchConfig::chromium()
                .headless(headless)
                .test_profile(profile.clone())
                .ctx(ctx.clone()),
        )
    };
    let clock = ctx.clock();
    let open = |page: &Page<'_>, url: &str, phase: &str| -> Result<(), DriverError> {
        let started = clock.now();
        let result = open_gallery(page, url);
        let elapsed = clock.now().saturating_duration_since(started);
        if let Err(error) = result {
            let app = page.locator("#application");
            return Err(format!(
                "{phase} at {url} after {elapsed:?}: {error}. Visible {:?}, focused {:?}, \
                 ready {:?}, startup error {:?}, held and pending Web Locks {:?}",
                page.is_document_visible(),
                page.has_document_focus(),
                app.attribute("data-ready"),
                app.attribute("data-error"),
                page.origin_storage().lock_counts(),
            )
            .into());
        }
        tracing::info!(phase, url, ?elapsed, "Gallery tab ready");
        wait_for_sync(page).map_err(|error| format!("{phase} failed to sync: {error}").into())
    };
    let browser = launch()?;
    let first = browser.new_page()?;
    first.set_viewport(DESKTOP_WIDTH, DESKTOP_HEIGHT)?;
    let first_url = standalone_url::<REMOTE>(&endpoint);
    open(&first, &first_url, "Open first tab")?;

    let second = browser.new_page()?;
    let second_url = if REMOTE {
        standalone_url::<false>(&endpoint)
    } else {
        standalone_url::<true>(&endpoint)
    };
    open(&second, &second_url, "Open second tab")?;

    // Drive the selected tab. The other tab keeps its database connection.
    let select_tab = |page: &Page<'_>, background: &Page<'_>| -> Result<(), DriverError> {
        if headless {
            page.activate()?;
            assert!(page.is_document_visible()?, "Show the selected tab");
            assert!(
                !background.is_document_visible()?,
                "Keep the other tab hidden"
            );
        }
        Ok(())
    };
    for (page, background, name, pixel) in [
        (&first, &second, "Red.png", RED_PIXEL),
        (&second, &first, "Green.png", GREEN_PIXEL),
    ] {
        select_tab(page, background)?;
        assert_eq!(page.locator("#application").attribute("data-error")?, None);
        page.locator("#file").click()?;
        page.locator("#file-menu").expect().to_be_visible()?;
        let files = page.origin_storage();
        files.write_file_from_url("Images", name, pixel)?;
        files.provide_picker_files("Images", &[name])?;
        page.locator("#add-images").click()?;
        let stem = name.trim_end_matches(".png");
        let selector =
            format!("#thumbnails .thumbnail.local .thumbnail-select[aria-label='Show {stem}']");
        page.locator(&selector).expect().to_be_visible()?;
    }

    select_tab(&first, &second)?;
    open(&first, &first_url, "Reload first tab")?;
    expect_shared_local_images(&first)?;
    select_tab(&second, &first)?;
    second.locator("#file").click()?;
    second.locator("#file-menu").expect().to_be_visible()?;
    select_tab(&first, &second)?;
    capture::<REMOTE>(&first, "standalone-two-tabs")?;

    drop(second);
    drop(first);
    browser.close()?;
    let browser = launch()?;
    let reopened = browser.new_page()?;
    reopened.set_viewport(DESKTOP_WIDTH, DESKTOP_HEIGHT)?;
    open(&reopened, &first_url, "Restart browser")?;
    expect_shared_local_images(&reopened)?;
    capture::<REMOTE>(&reopened, "standalone-after-browser-restart")?;
    drop(reopened);
    browser.close()?;
    Ok(())
}

fn expect_shared_local_images(page: &Page<'_>) -> Result<(), DriverError> {
    for name in ["Red", "Green"] {
        let selector =
            format!("#thumbnails .thumbnail.local .thumbnail-select[aria-label='Show {name}']");
        page.locator(&selector).expect().to_be_visible()?;
    }
    assert_eq!(page.locator("#application").attribute("data-error")?, None);
    Ok(())
}

pub(super) struct GalleryProcess(Child);

impl GalleryProcess {
    pub(super) fn start(snapshot: Option<&str>) -> Result<(Self, String), DriverError> {
        let mut command = Command::new(env!("CARGO_BIN_EXE_gallery"));
        command.args(["--port", "0"]);
        if let Some(snapshot) = snapshot {
            command.args(["--snapshot-endpoint", snapshot]);
        }
        let child = command.stdout(Stdio::piped()).spawn()?;
        let mut process = Self(child);
        let stdout = process
            .0
            .stdout
            .take()
            .ok_or("Gallery stdout was not piped")?;
        let (send, receive) = mpsc::sync_channel(1);
        let reader = std::thread::spawn(move || {
            let mut endpoint = String::new();
            let result = BufReader::new(stdout)
                .read_line(&mut endpoint)
                .map(|_| endpoint);
            let _ = send.send(result);
        });
        let address = receive.recv_timeout(Duration::from_secs(15));
        if address.is_err() {
            drop(process);
            reader
                .join()
                .map_err(|_| "Gallery address reader panicked")?;
            return Err("Gallery did not report its bound address".into());
        }
        reader
            .join()
            .map_err(|_| "Gallery address reader panicked")?;
        let address = address??;
        let endpoint = address.trim();
        if !endpoint.starts_with("http://127.0.0.1:") {
            return Err(format!("Gallery reported an invalid address: {address:?}").into());
        }
        Ok((process, endpoint.into()))
    }
}

impl Drop for GalleryProcess {
    fn drop(&mut self) {
        if let Err(error) = self.0.kill() {
            tracing::debug!(%error, "Could not signal the Gallery process");
        }
        if let Err(error) = self.0.wait() {
            tracing::warn!(%error, "Could not reap the Gallery process");
        }
    }
}

#[crate::spec::valtron::test]
async fn standalone_serves_sqlite_worker() {
    let (_host, endpoint) = GalleryProcess::start(None).expect("start the Gallery host");
    let client = NativeHttpClient::new(SystemDnsResolver);
    let worker_policy = SimpleHeader::custom("Cross-Origin-Embedder-Policy");
    for (path, expected_status, content_type) in [
        ("/app/rusqlite.js", Status::OK, Some("text/javascript")),
        (
            "/app/rusqlite_bg.wasm",
            Status::OK,
            Some("application/wasm"),
        ),
        ("/turso/main.es.js", Status::NotFound, None),
    ] {
        let (response, _, _) = client
            .request(
                ClientRequestBuilder::new(SimpleMethod::GET, &format!("{endpoint}{path}"))
                    .expect("build the Gallery asset request"),
            )
            .expect("prepare the Gallery asset request")
            .send_detached_async()
            .await
            .expect("read the Gallery asset response");
        let (status, headers, _) = response.into_parts();
        assert_eq!(status, expected_status, "{path}");
        if let Some(content_type) = content_type {
            assert!(
                headers
                    .get(&SimpleHeader::CONTENT_TYPE)
                    .is_some_and(|values| {
                        values
                            .iter()
                            .any(|value| value.split(';').next() == Some(content_type))
                    }),
                "{path} has unexpected content type"
            );
        }
        if path == "/app/rusqlite.js" {
            assert_eq!(
                headers.get(&worker_policy),
                Some(&vec!["require-corp".into()])
            );
        }
    }
}

#[crate::spec::valtron::test]
async fn standalone_relays_server_responses() {
    let ctx = foundation_core::env::host();
    let source = GallerySource::start(ctx.clone()).expect("start the Server fixture");
    publish_images(&source, &["Coast".into()], "\"receipt\"").expect("publish Coast");
    let snapshot = format!(
        "{}/api/gallery/production/snapshot",
        source.server().endpoint()
    );
    let (_host, endpoint) = GalleryProcess::start(Some(&snapshot)).expect("start the Gallery host");
    let client = NativeHttpClient::new(SystemDnsResolver);
    let request = |path: &str, headers| {
        client
            .request(
                ClientRequestBuilder::new(SimpleMethod::GET, &format!("{endpoint}{path}"))
                    .expect("build the Gallery request")
                    .headers(headers),
            )
            .expect("prepare the Gallery request")
    };

    let (response, _, _) = request("/api/gallery/production/snapshot", SimpleHeaders::new())
        .send_detached_async()
        .await
        .expect("read the snapshot response");
    let (status, headers, body) = response.into_parts();
    assert_eq!(status, Status::OK);
    assert_eq!(
        headers.get(&SimpleHeader::ETAG),
        Some(&vec!["\"receipt\"".into()])
    );
    let mut body = AsyncSendSafeBody::from(body);
    let mut bytes = Vec::new();
    while let Some(chunk) = body.next().await {
        bytes.extend(chunk.expect("read snapshot bytes"));
    }
    let snapshot: Value = serde_json::from_slice(&bytes).expect("decode the snapshot");
    assert_eq!(snapshot["images"][0]["location"], "/images/Coast.jpg");

    let matching = SimpleHeaders::from([(SimpleHeader::IF_NONE_MATCH, vec!["\"receipt\"".into()])]);
    let (response, _, _) = request("/api/gallery/production/snapshot", matching)
        .send_detached_async()
        .await
        .expect("read the unchanged response");
    assert_eq!(response.into_parts().0, Status::NotModified);

    let (response, conn, _) = request("/images/Coast.jpg", SimpleHeaders::new())
        .send_detached_async()
        .await
        .expect("read the Server image response");
    let (status, headers, body) = response.into_parts();
    assert_eq!(status, Status::OK);
    assert_eq!(
        headers.get(&SimpleHeader::CONTENT_TYPE),
        Some(&vec!["image/jpeg".into()])
    );
    conn.set_nonblocking(true)
        .expect("make the test socket nonblocking");
    let mut body = AsyncSendSafeBody::from(body);
    if let Some(wake) = conn.read_wake_source() {
        body = body.with_read_wake(wake);
    }
    let mut image = Vec::new();
    while let Some(chunk) = body.next().await {
        image.extend(chunk.expect("read image bytes"));
    }
    assert_eq!(image.as_slice(), super::ARTWORK[0]);

    let (response, _, _) = request("/images/Missing.jpg", SimpleHeaders::new())
        .send_detached_async()
        .await
        .expect("read the missing image response");
    assert_eq!(response.into_parts().0, Status::NotFound);
}

fn restores_gallery_state_after_reopen<const REMOTE: bool>() -> Result<(), DriverError> {
    with_gallery_page::<REMOTE, _>(
        "restore-state",
        &["Coast".into()],
        None,
        |page, url, source| {
            open_gallery(page, url)?;
            assert!(page.is_cross_origin_isolated()?);
            wait_for_sync(page)?;

            let endpoint = source.server().endpoint();
            let files = GalleryFiles::create(endpoint, &["Forest".into()])?;
            select_files(page, &files.paths)?;
            let forest = NamedImage::local("Forest");
            page.locator(LOCAL_THUMBNAILS).expect().to_have_count(1)?;
            choose_thumbnail(page, &forest)
                .map_err(|error| format!("Select the local image before reopening. {error}"))?;
            let selected = selected_image(page)?;
            page.locator("#theme").click()?;
            page.locator("#gallery.gallery-dark")
                .expect()
                .to_be_visible()?;

            page.goto(&format!("{endpoint}/app/theme.css"))?;
            open_gallery(page, url)?;
            wait_for_sync(page)?;
            page.locator(LOCAL_THUMBNAILS).expect().to_have_count(1)?;
            wait_for_named_image(page, &forest)
                .map_err(|error| format!("Restore the local image after reopening. {error}"))?;
            page.locator("#gallery.gallery-dark")
                .expect()
                .to_be_visible()?;
            page.locator("#current-slide.local #current-photo[src^='blob:']")
                .expect()
                .to_be_visible()?;
            assert_eq!(selected_image(page)?, selected);
            Ok(())
        },
    )
}

fn captures_slide<const REMOTE: bool>() -> Result<(), DriverError> {
    let pictures = ["Coast".into(), "Forest".into()];
    with_gallery_page::<REMOTE, _>("slide", &pictures, None, |page, url, _| {
        open_gallery(page, url)?;
        tools(page)?;
        page.locator("#next:not([disabled])")
            .expect()
            .to_be_visible()?;
        page.decode_images(ACTIVE_IMAGE)?;
        capture::<REMOTE>(page, "slide-before")?;

        page.locator("#next").click()?;
        assert!(
            page.pause_animations(SLIDE, 2, Duration::from_millis(85), Duration::from_secs(2))?,
            "show both images during the slide",
        );
        page.locator(SLIDE).expect().to_have_count(2)?;
        let observation = page.observe_elements(&["#current-slide", "#outgoing-slide"])?;
        assert!(observation.elements.iter().all(Option::is_some));
        let during = (|| {
            let images = "#current-photo, #outgoing-slide .photo";
            page.decode_images(images)?;
            let frames = page.observe_images(images, true)?;
            assert_eq!(frames.len(), 2);
            assert!(frames
                .iter()
                .all(|image| image.decoded && image.bounds.width > 0.0));
            assert_ne!(frames[0].pixels, frames[1].pixels);
            capture::<REMOTE>(page, "slide-during")
        })();
        page.resume_animations()?;
        during?;

        page.locator("#outgoing-slide").expect().to_be_hidden()?;
        page.decode_images(ACTIVE_IMAGE)?;
        capture::<REMOTE>(page, "slide-after")
    })
}

fn image_key(command: &str) -> Result<String, DriverError> {
    match serde_json::from_str(command)? {
        GalleryCommand::Select(image) => Ok(image.key),
        _ => Err("the thumbnail does not select an image".into()),
    }
}

fn selected_image(page: &Page<'_>) -> Result<String, DriverError> {
    let command = page
        .locator(SELECTED_THUMBNAIL)
        .attribute("value")?
        .ok_or("the Gallery has no selected image")?;
    image_key(&command)
}

fn forget_local_image(page: &Page<'_>, image: &str) -> Result<(), DriverError> {
    assert!(page.origin_storage().delete_indexed_db_record(
        "ewe-gallery-handles",
        1,
        "files",
        image,
    )?);
    Ok(())
}

fn recovers_missing_distant_image<const REMOTE: bool>() -> Result<(), DriverError> {
    with_gallery_page::<REMOTE, _>("missing-local", &[], None, |page, url, source| {
        open_gallery(page, url)?;
        tools(page)?;
        wait_for_sync(page)?;
        let names = (0..6)
            .map(|index| format!("forest-{index}"))
            .collect::<Vec<_>>();
        let files = GalleryFiles::create(source.server().endpoint(), &names)?;
        select_files(page, &files.paths)?;
        page.locator(LOCAL_THUMBNAILS).expect().to_have_count(6)?;
        let collection = page.observe_collection(LOCAL_THUMBNAILS, ".is-current")?;
        assert_eq!(collection.elements.len(), 6);
        assert_eq!(collection.selected, Some(0));

        let selected = selected_image(page)?;
        let missing_command = page
            .locator(&format!("{LOCAL_THUMBNAILS}:last-child .thumbnail-select"))
            .attribute("value")?
            .expect("read the last thumbnail command");
        let missing = image_key(&missing_command)?;
        assert_ne!(selected, missing);
        forget_local_image(page, &missing)?;

        open_gallery(page, url)?;
        page.locator("#photo-count")
            .expect()
            .to_have_text("1 of 5")?;
        page.locator(LOCAL_THUMBNAILS).expect().to_have_count(5)?;
        page.locator(&format!(
            "{LOCAL_THUMBNAILS} .thumbnail-select[value={}]",
            json!(missing_command)
        ))
        .expect()
        .to_have_count(0)?;
        assert_eq!(selected_image(page)?, selected);
        Ok(())
    })
}

fn reopens_private_file_without_upload<const REMOTE: bool>() -> Result<(), DriverError> {
    with_gallery_page::<REMOTE, _>("privacy", &[], None, |page, url, _| {
        let recording = page.record_requests()?;
        open_gallery(page, url)?;
        wait_for_sync(page)?;
        let image = Path::new(env!("EWE_GALLERY_DESIGN_DIR"))
            .join("forest.jpg")
            .canonicalize()?;
        select_files(page, &[image])?;
        page.locator("#file-picker[type=file][multiple]")
            .expect()
            .to_have_count(1)?;
        let private = "#current-slide.local #current-photo[src^='blob:']";
        page.locator(private).expect().to_be_visible()?;

        open_gallery(page, url)?;
        page.locator(private).expect().to_be_visible()?;
        tools(page)?;
        page.decode_images("img")?;
        capture::<REMOTE>(page, "private-file")?;

        let requests = recording.finish()?;
        assert!(requests
            .iter()
            .any(|request| request.url.ends_with("/snapshot")));
        for request in requests.iter().filter(|request| {
            request.url.starts_with("http://") || request.url.starts_with("https://")
        }) {
            assert_eq!(request.method, "GET", "{request:?}");
            assert!(!request.has_post_data, "{request:?}");
            assert!(!request.url.contains("forest.jpg"), "{request:?}");
        }
        Ok(())
    })
}

macro_rules! modes {
    ($($name:ident),+ $(,)?) => {
        mod local {
            use crate::spec::valtron;

            $(
                #[valtron::test]
                async fn $name() {
                    blocking::unblock(super::$name::<false>).await.unwrap();
                }
            )+
        }
        mod remote {
            use crate::spec::valtron;

            $(
                #[valtron::test]
                async fn $name() {
                    blocking::unblock(super::$name::<true>).await.unwrap();
                }
            )+
        }
    };
}

modes!(
    startup,
    file_keeps_focus_when_startup_sync_fails,
    failed_startup_is_not_ready,
    production_runtime_starts_and_handles_input,
    standalone_applies_large_snapshot,
    standalone_file_menu,
    standalone_thumbnail_controls,
    standalone_two_tabs,
    restores_gallery_state_after_reopen,
    restores_after_a_server_cache_file_retires,
    captures_slide,
    recovers_missing_distant_image,
    reopens_private_file_without_upload,
);

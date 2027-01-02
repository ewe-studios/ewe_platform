//! Drive the Gallery application in headless Chromium.

mod arrow_scroll;
mod local_files;
mod notification;
mod rapid_selection;
mod recovery;
mod refresh;
mod startup;
mod upstream;

use std::{
    fs,
    future::Future,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use ewe_specs::AsyncFixture;
use foundation_browser::{web, Page, Rect};
use foundation_ui_http::{DocumentIsolation, MediaHtmlRoute, ViewError};
use foundation_ui_native::infrastructure::testing::{
    ServerStub, SimpleHeader, SimpleHeaders, SimpleMethod, SimpleResponse, Status,
};
use foundation_wasm_jsruntime::{DirectoryData, Embedded};
use serde_json::json;
use ui_gallery::{server, ImageOrigin, ServerReference};

use crate::{
    infra::shared::source::GallerySource,
    protocol::{
        BrowseObservation, BrowseRequest, Control, EmptyGallery, FolderBrowse, FolderObservation,
        GalleryProtocol, ImportBrowse, ImportObservation, Layout, LocalChangeObservation,
        MissingServerObservation, MotionFrame, NamedImage, NoticeAction, NoticeObservation,
        NoticeSource, OutageObservation, RefreshBrowse, RefreshObservation, RestoreBrowse,
        SeparateGalleries, ServerUpdate, SourceAction, SourceBadge, SourceBrowse, SourceFrame,
        UpdateObservation,
    },
};

type DriverError = Box<dyn std::error::Error + Send + Sync>;
const DESKTOP_WIDTH: u32 = 1440;
const DESKTOP_HEIGHT: u32 = 960;

pub(crate) struct BrowserFixture<const REMOTE: bool> {
    driver: BrowserGallery<REMOTE>,
}

impl<const REMOTE: bool> AsyncFixture for BrowserFixture<REMOTE> {
    type ProtocolDriver = BrowserGallery<REMOTE>;

    fn setup() -> impl Future<Output = Self> {
        std::future::ready(Self {
            driver: BrowserGallery,
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.driver
    }

    async fn shutdown(self) {}
}

pub(crate) struct BrowserGallery<const REMOTE: bool>;

impl<const REMOTE: bool> GalleryProtocol for BrowserGallery<REMOTE> {
    async fn open_without_images(&mut self, gallery: &str) -> EmptyGallery {
        let gallery = gallery.to_owned();
        blocking::unblock(move || {
            with_gallery::<REMOTE, _>(&gallery, &[], |page, _, _| read_empty_gallery(page))
        })
        .await
        .expect("open the production Gallery and observe its empty state")
    }

    async fn browse(&mut self, request: BrowseRequest) -> BrowseObservation {
        blocking::unblock(move || observe_browsing::<REMOTE>(request))
            .await
            .expect("browse the production Gallery and observe the selected image")
    }

    async fn follow_selection_with_arrows(&mut self, width: u32, height: u32) {
        blocking::unblock(move || arrow_scroll::observe::<REMOTE>(width, height))
            .await
            .expect("keep the arrow selection visible within the thumbnail row");
    }

    async fn browse_sources(&mut self, request: SourceBrowse) -> Vec<SourceFrame> {
        blocking::unblock(move || observe_sources::<REMOTE>(&request))
            .await
            .expect("browse Server and Local images through the production Gallery")
    }

    async fn reopen(&mut self, request: RestoreBrowse) -> [SourceFrame; 2] {
        blocking::unblock(move || observe_restoration::<REMOTE>(&request))
            .await
            .expect("restore the Gallery from browser storage after the Server order changes")
    }

    async fn reopen_each(&mut self, request: SeparateGalleries) -> [SourceFrame; 2] {
        blocking::unblock(move || observe_two_galleries::<REMOTE>(&request))
            .await
            .expect("restore two Galleries from browser storage")
    }

    async fn import_files(&mut self, request: ImportBrowse) -> ImportObservation {
        blocking::unblock(move || observe_import::<REMOTE>(&request))
            .await
            .expect("import private images through the actual Gallery File menu")
    }

    async fn scan_folder(&mut self, request: FolderBrowse) -> FolderObservation {
        blocking::unblock(move || observe_folder_scan::<REMOTE>(&request))
            .await
            .expect("scan the selected folder through the actual Gallery File menu")
    }

    async fn refresh(&mut self, request: RefreshBrowse) -> RefreshObservation {
        blocking::unblock(move || refresh::observe::<REMOTE>(&request))
            .await
            .expect("observe the Gallery and its ring during a Server snapshot check")
    }

    async fn server_update(&mut self, request: ServerUpdate) -> UpdateObservation {
        blocking::unblock(move || refresh::update::<REMOTE>(&request))
            .await
            .expect("observe the Gallery while the Server replaces its references or image")
    }

    async fn server_outage(&mut self, gallery: &str, recover: bool) -> OutageObservation {
        let gallery = gallery.to_owned();
        blocking::unblock(move || recovery::outage::<REMOTE>(&gallery, recover))
            .await
            .expect("browse available images after a Server outage")
    }

    async fn missing_server_image(
        &mut self,
        gallery: &str,
        reopen: bool,
    ) -> MissingServerObservation {
        let gallery = gallery.to_owned();
        blocking::unblock(move || recovery::missing_image::<REMOTE>(&gallery, reopen))
            .await
            .expect("observe the Gallery after a Server image exhausts its retries")
    }

    async fn message(
        &mut self,
        gallery: &str,
        source: NoticeSource,
        action: NoticeAction,
    ) -> NoticeObservation {
        let gallery = gallery.to_owned();
        blocking::unblock(move || recovery::message::<REMOTE>(&gallery, source, action))
            .await
            .expect("observe the message lifetime and selected image")
    }

    async fn changed_local_picture(&mut self, gallery: &str) -> LocalChangeObservation {
        let gallery = gallery.to_owned();
        blocking::unblock(move || local_files::changed::<REMOTE>(&gallery))
            .await
            .expect("reopen a changed private file through its retained handle")
    }

    async fn select_rapidly_and_reopen(&mut self) {
        blocking::unblock(rapid_selection::observe::<REMOTE>)
            .await
            .expect("select the final thumbnail and retain it after reload");
    }

    async fn deleted_local_picture(&mut self, gallery: &str) -> [SourceFrame; 2] {
        let gallery = gallery.to_owned();
        blocking::unblock(move || local_files::deleted::<REMOTE>(&gallery))
            .await
            .expect("restore selection after a private file is deleted")
    }
}

const ARTWORK: [&[u8]; 3] = [
    include_bytes!(concat!(env!("EWE_GALLERY_DESIGN_DIR"), "/coast.jpg")),
    include_bytes!(concat!(env!("EWE_GALLERY_DESIGN_DIR"), "/forest.jpg")),
    include_bytes!(concat!(env!("EWE_GALLERY_DESIGN_DIR"), "/dunes.jpg")),
];

fn publish_images(
    source: &GallerySource,
    pictures: &[String],
    validator: &str,
) -> Result<(), DriverError> {
    let mut images = Vec::with_capacity(pictures.len());
    for name in pictures {
        let url = format!("/images/{name}.jpg");
        let artwork = match name.to_ascii_lowercase().as_str() {
            "coast" => ARTWORK[0],
            "forest" => ARTWORK[1],
            "dunes" => ARTWORK[2],
            _ => ARTWORK[name.bytes().map(usize::from).sum::<usize>() % ARTWORK.len()],
        };
        source.provide_image(&url, artwork);
        images.push(ServerReference {
            id: name.clone(),
            name: name.clone(),
            version: "1".into(),
            location: url,
        });
    }

    source.publish(validator, &images)?;
    Ok(())
}

fn with_gallery<const REMOTE: bool, T>(
    gallery: &str,
    images: &[String],
    observe: impl FnOnce(&Page<'_>, &str, &GallerySource) -> Result<T, DriverError>,
) -> Result<T, DriverError> {
    with_gallery_depth::<REMOTE, _>(gallery, images, None, observe)
}

fn with_gallery_depth<const REMOTE: bool, T>(
    gallery: &str,
    images: &[String],
    depth: Option<u32>,
    observe: impl FnOnce(&Page<'_>, &str, &GallerySource) -> Result<T, DriverError>,
) -> Result<T, DriverError> {
    with_gallery_page::<REMOTE, _>(gallery, images, depth, |page, url, source| {
        open_gallery(page, url)?;
        observe(page, url, source)
    })
}

fn with_gallery_page<const REMOTE: bool, T>(
    gallery: &str,
    images: &[String],
    depth: Option<u32>,
    observe: impl FnOnce(&Page<'_>, &str, &GallerySource) -> Result<T, DriverError>,
) -> Result<T, DriverError> {
    with_gallery_runtime_page::<REMOTE, _>(gallery, images, depth, web::Runtime::Tools, observe)
}

fn with_gallery_runtime_page<const REMOTE: bool, T>(
    gallery: &str,
    images: &[String],
    depth: Option<u32>,
    runtime: web::Runtime,
    observe: impl FnOnce(&Page<'_>, &str, &GallerySource) -> Result<T, DriverError>,
) -> Result<T, DriverError> {
    let ctx = foundation_core::env::host();
    let source = GallerySource::start(ctx.clone())?;
    publish_images(&source, images, "\"gallery-first\"")?;
    register_browser_application(source.server(), runtime)?;
    register_sqlite_worker(source.server())?;

    let browser = web::launch(ctx)?;
    let page = browser.new_page()?;
    page.set_viewport(DESKTOP_WIDTH, DESKTOP_HEIGHT)?;
    let mut url = gallery_url::<REMOTE>(source.server().endpoint(), gallery);
    if let Some(depth) = depth {
        use std::fmt::Write as _;
        write!(url, "&folder-depth={depth}")?;
    }
    observe(&page, &url, &source)
}

fn register_browser_application(
    server: &ServerStub,
    runtime: web::Runtime,
) -> Result<(), DriverError> {
    let document = match runtime {
        web::Runtime::Production => server::document,
        web::Runtime::Tools => server::inspection_document,
    };
    let route = Arc::new(
        MediaHtmlRoute::new(server::render)
            .with_request_document(document)
            .with_document_isolation(DocumentIsolation::RequireCorp),
    );
    server.register_view(
        SimpleMethod::GET,
        "/",
        move |ctx, request| {
            let route = Arc::clone(&route);
            async move {
                let (status, headers, body) = route.respond(&ctx, request).await?.into_parts();
                let mut bytes = Vec::new();
                if let Some(body) = body {
                    body.write_body(&mut bytes)?;
                }
                Ok::<_, ViewError>(SimpleResponse::new(status, headers, Arc::from(bytes)))
            }
        },
        false,
    )?;
    let module = Embedded
        .read_utf8_for(runtime.file())
        .ok_or("The Foundation runtime is missing")?;
    server.register_asset(runtime.file(), "text/javascript", module)?;
    server.register_asset("theme.css", "text/css", server::stylesheet().into_bytes())?;
    let artifacts = server::wasm_dir();
    server.register_asset(
        "gallery.wasm",
        "application/wasm",
        fs::read(artifacts.join("gallery.wasm"))?,
    )?;
    server.register_asset(
        "bindings.js",
        "text/javascript",
        fs::read(artifacts.join("bindings.js"))?,
    )?;
    Ok(())
}

fn register_sqlite_worker(stub: &ServerStub) -> Result<(), DriverError> {
    let artifacts = server::wasm_dir();
    let module = fs::read(artifacts.join(server::SQLITE_WORKER_MODULE))?;
    stub.register_response(
        SimpleMethod::GET,
        &format!("{}{}", server::ASSETS, server::SQLITE_WORKER_MODULE),
        SimpleResponse::new(
            Status::OK,
            SimpleHeaders::from([
                (SimpleHeader::CONTENT_TYPE, vec!["text/javascript".into()]),
                (
                    SimpleHeader::custom("Cross-Origin-Embedder-Policy"),
                    vec!["require-corp".into()],
                ),
            ]),
            Arc::from(module),
        ),
        false,
    )?;
    stub.register_asset(
        server::SQLITE_WORKER_WASM,
        "application/wasm",
        fs::read(artifacts.join(server::SQLITE_WORKER_WASM))?,
    )?;
    Ok(())
}

fn gallery_url<const REMOTE: bool>(endpoint: &str, gallery: &str) -> String {
    let mode = if REMOTE { "remote" } else { "local" };
    format!("{endpoint}/?mode={mode}&gallery={gallery}&picker=input")
}

fn open_gallery(page: &Page<'_>, url: &str) -> Result<(), DriverError> {
    page.goto(url)?;
    // Keep motion active in browser checks even when the host system sets reduced motion.
    page.eval("document.documentElement.dataset.motion = 'full'")?;
    let completed = page
        .locator("#application:is([data-ready=true],[data-error])")
        .expect()
        .timeout(Duration::from_secs(15))
        .to_have_count(1);
    if let Some(error) = page.locator("#application").attribute("data-error")? {
        return Err(format!("Gallery startup failed. {error}").into());
    }
    completed?;
    Ok(())
}

fn observe_browsing<const REMOTE: bool>(
    request: BrowseRequest,
) -> Result<BrowseObservation, DriverError> {
    with_gallery::<REMOTE, _>(&request.gallery, &request.images, |page, _, _| {
        wait_for_sync(page)?;
        wait_for_thumbnails(page, ImageOrigin::Server, request.images.len())?;
        let first = NamedImage::server(&request.images[0]);
        wait_for_named_image(page, &first)?;
        if request.start != 0 {
            choose_thumbnail(page, &NamedImage::server(&request.images[request.start]))?;
            page.locator("#outgoing-slide").expect().to_be_hidden()?;
        }

        let mut motion = Vec::new();
        let mut scrolled_to_thumbnail = false;
        let mut thumbnail_clicked = None;
        if let Some(action) = request.action {
            let before = current_image_identity(page)?;
            match action.control {
                Control::Next => page.locator("#next").click()?,
                Control::Previous => page.locator("#previous").click()?,
                Control::Thumbnail(index) => {
                    let image = NamedImage::server(&request.images[index]);
                    scrolled_to_thumbnail = activate_thumbnail(page, &named_thumbnail(&image))?;
                    let repeated = action.destination == request.images[request.start];
                    thumbnail_clicked = Some((image, repeated));
                }
            }
            if action.destination != request.images[request.start] {
                page.locator("#photo-title")
                    .expect()
                    .to_have_text(&action.destination)?;
                motion.push(read_motion(page)?);
            }
            wait_for_named_image(page, &NamedImage::server(&action.destination))?;
            page.locator("#outgoing-slide").expect().to_be_hidden()?;
            if action.destination == request.images[request.start] {
                assert_eq!(current_image_identity(page)?, before);
            }
        }
        let layout = read_layout(page)?;
        if let Some((image, repeated)) = thumbnail_clicked {
            exercise_thumbnail_positions(page, &image, repeated)?;
        }
        Ok(BrowseObservation {
            layout,
            motion,
            scrolled_to_thumbnail,
        })
    })
}

fn activate_thumbnail(page: &Page<'_>, selector: &str) -> Result<bool, DriverError> {
    let control = page.locator(selector);
    let strip = page.locator("#thumbnails");
    let was_in_bounds = within_horizontal_bounds(control.bounding_box()?, strip.bounding_box()?);
    control.scroll_into_view()?;
    let is_in_bounds = within_horizontal_bounds(control.bounding_box()?, strip.bounding_box()?);
    control.click()?;
    Ok(!was_in_bounds && is_in_bounds)
}

fn within_horizontal_bounds(inner: Rect, outer: Rect) -> bool {
    inner.x >= outer.x && inner.x + inner.width <= outer.x + outer.width
}

fn current_image_identity(page: &Page<'_>) -> Result<u64, DriverError> {
    page.observe_images("#current-photo", false)?
        .first()
        .map(|image| image.identity)
        .ok_or_else(|| "The Gallery has no current image".into())
}

fn sample_current_image(page: &Page<'_>) -> Result<Vec<u8>, DriverError> {
    page.decode_images("#current-photo")?;
    page.observe_images("#current-photo", true)?
        .into_iter()
        .next()
        .and_then(|image| image.pixels)
        .ok_or_else(|| "The current Gallery image has no visible pixel sample".into())
}

fn read_motion(page: &Page<'_>) -> Result<MotionFrame, DriverError> {
    if !page.pause_animations(
        "#stage .slide",
        2,
        Duration::from_millis(120),
        Duration::from_secs(2),
    )? {
        return Err("Neither Gallery slide was captured during navigation".into());
    }
    let frame = (|| -> Result<MotionFrame, DriverError> {
        let stage = page.locator("#stage").bounding_box()?;
        let incoming = page.locator("#current-slide").bounding_box()?;
        let outgoing = page.locator("#outgoing-slide").bounding_box()?;
        Ok(MotionFrame {
            incoming_x: incoming.x - stage.x,
            outgoing_x: outgoing.x - stage.x,
        })
    })();
    page.resume_animations()?;
    frame
}

fn observe_sources<const REMOTE: bool>(
    request: &SourceBrowse,
) -> Result<Vec<SourceFrame>, DriverError> {
    with_gallery::<REMOTE, _>(&request.gallery, &request.server, |page, url, source| {
        wait_for_sync(page)?;
        wait_for_thumbnails(page, ImageOrigin::Server, request.server.len())?;
        let _files = pick_images(page, source, &request.local)?;
        wait_for_thumbnails(page, ImageOrigin::Local, request.local.len())?;
        if request.reopen {
            let previous = source_requests(source).len();
            open_gallery(page, url)?;
            wait_for_sync(page)?;
            wait_for_thumbnails(page, ImageOrigin::Local, request.local.len())?;
            let requests = source_requests(source);
            assert_eq!(requests.len(), previous + 1, "{requests:?}");
            assert!(requests[previous].ends_with("/snapshot"));
        }

        let mut frames = vec![read_sources(page)?];
        for step in &request.steps {
            match &step.action {
                SourceAction::Next => page.locator("#next").click()?,
                SourceAction::Previous => page.locator("#previous").click()?,
                SourceAction::Select(image) => choose_thumbnail(page, image)?,
                SourceAction::ChangeTheme => use_dark_theme(page)?,
            }
            wait_for_named_image(page, &step.destination)?;
            page.locator("#outgoing-slide").expect().to_be_hidden()?;
            frames.push(read_sources(page)?);
        }
        Ok(frames)
    })
}

fn source_requests(source: &GallerySource) -> Vec<String> {
    source
        .server()
        .requests()
        .into_iter()
        .map(|request| request.request_url.path().to_owned())
        .filter(|path| path.starts_with("/api/gallery/") || path.starts_with("/images/"))
        .collect()
}

fn wait_for_sync(page: &Page<'_>) -> Result<(), DriverError> {
    page.locator("#sync.synced").expect().to_be_visible()?;
    Ok(())
}

fn use_dark_theme(page: &Page<'_>) -> Result<(), DriverError> {
    page.locator("#theme").click()?;
    page.locator("#gallery.gallery-dark")
        .expect()
        .to_be_visible()?;
    Ok(())
}

fn pick_images(
    page: &Page<'_>,
    source: &GallerySource,
    names: &[String],
) -> Result<Option<GalleryFiles>, DriverError> {
    if names.is_empty() {
        return Ok(None);
    }
    let files = GalleryFiles::create(source.server().endpoint(), names)?;
    select_files(page, &files.paths)?;
    Ok(Some(files))
}

fn select_files(page: &Page<'_>, paths: &[PathBuf]) -> Result<(), DriverError> {
    choose_paths(page, paths, "#add-images")?;
    wait_for_import(page)
}

fn choose_paths(page: &Page<'_>, paths: &[PathBuf], command: &str) -> Result<(), DriverError> {
    page.choose_files(paths, Duration::from_secs(5), || {
        page.locator("#file").click()?;
        let choice = page.locator(command);
        choice.expect().to_be_visible()?;
        choice.click()
    })?;
    Ok(())
}

fn wait_for_import(page: &Page<'_>) -> Result<(), DriverError> {
    page.locator("#file-menu").expect().to_be_hidden()?;
    page.locator("#file.importing").expect().to_be_hidden()?;
    if !page.wait_for_reactive(100, 5000)? {
        return Err("The Gallery did not finish rendering the import".into());
    }
    Ok(())
}

fn read_empty_gallery(page: &Page<'_>) -> Result<EmptyGallery, DriverError> {
    page.locator("#empty-message").expect().to_be_visible()?;
    page.locator("#load").expect().to_be_visible()?;
    Ok(EmptyGallery {
        message: format!(
            "{} {}",
            page.locator("#empty-message").text()?.trim(),
            page.locator("#load").text()?.trim(),
        ),
        images: page.locator("#current-photo").count()?,
    })
}

fn observe_import<const REMOTE: bool>(
    request: &ImportBrowse,
) -> Result<ImportObservation, DriverError> {
    with_gallery::<REMOTE, _>(&request.gallery, &[], |page, _, source| {
        wait_for_sync(page)?;
        let names: Vec<_> = request
            .existing
            .iter()
            .chain(&request.offered)
            .cloned()
            .collect();
        let files = GalleryFiles::create(source.server().endpoint(), &names)?;
        for name in &request.invalid {
            fs::write(files.path(name), b"Invalid image data")?;
        }

        let (before, empty) = if request.existing.is_empty() {
            (None, Some(read_empty_gallery(page)?))
        } else {
            let paths: Vec<_> = request
                .existing
                .iter()
                .map(|name| files.path(name))
                .collect();
            select_files(page, &paths)?;
            (Some(read_sources(page)?), None)
        };
        for batch in &request.batches {
            let paths: Vec<_> = batch.iter().map(|name| files.path(name)).collect();
            select_files(page, &paths)?;
        }
        let message = web::visible_text(page, "#toast")?;
        Ok(ImportObservation {
            before,
            empty,
            after: read_sources(page)?,
            message,
        })
    })
}

fn observe_folder_scan<const REMOTE: bool>(
    request: &FolderBrowse,
) -> Result<FolderObservation, DriverError> {
    with_gallery_depth::<REMOTE, _>(&request.gallery, &[], request.depth, |page, _, source| {
        wait_for_sync(page)?;
        let files = GalleryFiles::create(source.server().endpoint(), &[])?;
        let folder = files.directory.join("selected");
        fs::create_dir(&folder)?;
        for (name, artwork) in request.files.iter().zip(ARTWORK.into_iter().cycle()) {
            let path = folder.join(name);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, artwork)?;
        }
        for link in &request.links {
            create_symlink(&folder.join(link.target), &folder.join(link.name))?;
        }
        if !request.existing.is_empty() {
            let paths: Vec<_> = request
                .existing
                .iter()
                .map(|name| folder.join(format!("{name}.jpg")))
                .collect();
            select_files(page, &paths)?;
        }

        let held_read = request
            .during
            .as_ref()
            .map(|during| page.defer_file_read(&during.delayed_file))
            .transpose()?;
        choose_paths(page, &[folder], "#add-folder")?;
        let during = if let (Some(during), Some(held_read)) = (&request.during, held_read) {
            held_read.wait_until_started()?;
            page.locator("#file.importing").expect().to_be_visible()?;
            page.locator("#next").click()?;
            wait_for_named_image(page, &during.selection)?;
            page.locator("#outgoing-slide").expect().to_be_hidden()?;
            let frame = read_sources(page)?;
            held_read.release()?;
            Some(frame)
        } else {
            None
        };
        wait_for_import(page)?;
        Ok(FolderObservation {
            after: read_sources(page)?,
            during,
        })
    })
}

#[cfg(unix)]
fn create_symlink(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(windows)]
fn create_symlink(target: &Path, link: &Path) -> std::io::Result<()> {
    if target.is_dir() {
        std::os::windows::fs::symlink_dir(target, link)
    } else {
        std::os::windows::fs::symlink_file(target, link)
    }
}

fn choose_thumbnail(page: &Page<'_>, image: &NamedImage) -> Result<(), DriverError> {
    let control = named_thumbnail(image);
    activate_thumbnail(page, &control)?;
    wait_for_named_image(page, image)?;
    exercise_thumbnail_positions(page, image, false)
}

fn exercise_thumbnail_positions(
    page: &Page<'_>,
    image: &NamedImage,
    repeat_current: bool,
) -> Result<(), DriverError> {
    const POINTS: [(f64, f64); 9] = [
        (0.5, 0.5),
        (0.10, 0.15),
        (0.90, 0.15),
        (0.10, 0.85),
        (0.90, 0.85),
        (0.5, 0.15),
        (0.90, 0.5),
        (0.5, 0.85),
        (0.10, 0.5),
    ];
    let control = named_thumbnail(image);
    let thumbnail = format!(
        "#thumbnails .thumbnail{}:has(> .thumbnail-select[aria-label={}])",
        origin_selector(image.origin),
        json!(format!("Show {}", image.name))
    );
    let picture = page.locator(&format!("{thumbnail} img"));
    let badge = page.locator(&format!("{thumbnail} .source-tag"));
    let alternate = page.locator("#thumbnails .thumbnail:not(.is-current) .thumbnail-select");
    let reset = if alternate.count()? == 0 {
        None
    } else {
        let value = json!(alternate
            .attribute("value")?
            .ok_or("The alternate thumbnail has no action value")?);
        Some((
            format!("#thumbnails .thumbnail-select[value={value}]"),
            format!("#thumbnails .thumbnail.is-current .thumbnail-select[value={value}]"),
        ))
    };
    if reset.is_none() && page.locator(THUMBNAILS).count()? != 1 {
        return Err(format!("No alternate selection for thumbnail {}", image.name).into());
    }

    for point in POINTS.into_iter().map(Some).chain([None]) {
        assert!(page.wait_for_reactive(100, 5000)?);
        if let Some((alternate, selected)) = &reset {
            activate_thumbnail(page, alternate)?;
            if let Err(error) = page.locator(selected).expect().to_be_visible() {
                let title = page.locator("#photo-title").text()?;
                let runtime = page.locator("#application").attribute("data-error")?;
                return Err(format!(
                    "Reset before {} at {point:?}. {error}. Current {title:?}. Runtime {runtime:?}",
                    image.name
                )
                .into());
            }
            assert!(page.wait_for_reactive(100, 5000)?);
        }
        activate_thumbnail_area(page, &control, &picture, &badge, point)?;
        wait_for_named_image(page, image)
            .map_err(|error| format!("Thumbnail {} at {point:?}. {error}", image.name))?;
        if repeat_current {
            page.locator("#outgoing-slide").expect().to_be_hidden()?;
            let identity = current_image_identity(page)?;
            activate_thumbnail_area(page, &control, &picture, &badge, point)?;
            assert!(page.wait_for_reactive(100, 5000)?);
            assert_eq!(
                current_image_identity(page)?,
                identity,
                "Thumbnail at {point:?}"
            );
            page.locator("#outgoing-slide").expect().to_be_hidden()?;
        }
    }
    eprintln!(
        "Thumbnail {}: center, four corners, four edges and badge",
        image.name
    );
    Ok(())
}

/// Click the thumbnail selection button at a relative point inside a child area.
///
/// The button covers the thumbnail image and source badge, so hit-testing verifies
/// that the button receives pointer input at the target coordinates.
pub(super) fn click_thumbnail_overlay(
    button: &foundation_browser::Locator<'_>,
    target: &foundation_browser::Locator<'_>,
    point: (f64, f64),
) -> Result<(), DriverError> {
    let button_bounds = button.bounding_box()?;
    let target_bounds = target.bounding_box()?;
    let offset_x = target_bounds.x + target_bounds.width * point.0 - button_bounds.x;
    let offset_y = target_bounds.y + target_bounds.height * point.1 - button_bounds.y;
    button.click_at_offset(offset_x, offset_y)?;
    Ok(())
}

fn activate_thumbnail_area(
    page: &Page<'_>,
    control: &str,
    picture: &foundation_browser::Locator<'_>,
    badge: &foundation_browser::Locator<'_>,
    point: Option<(f64, f64)>,
) -> Result<(), DriverError> {
    let button = page.locator(control);
    button.scroll_into_view()?;
    if let Some((x, y)) = point {
        let bounds = picture.bounding_box()?;
        let strip = page.locator("#thumbnails").bounding_box()?;
        if !within_horizontal_bounds(bounds, strip) {
            return Err("The thumbnail image is clipped after scrolling".into());
        }
        click_thumbnail_overlay(&button, picture, (x, y))
    } else {
        click_thumbnail_overlay(&button, badge, (0.5, 0.5))
    }
}

fn wait_for_server_order(page: &Page<'_>, names: &[String]) -> Result<(), DriverError> {
    wait_for_thumbnails(page, ImageOrigin::Server, names.len())?;
    for (index, name) in names.iter().enumerate() {
        let label = json!(format!("Show {name}"));
        page.locator(&format!(
            "#thumbnails .thumbnail.server:nth-child({}) .thumbnail-select[aria-label={label}]",
            index + 1,
        ))
        .expect()
        .to_be_visible()?;
    }
    Ok(())
}

fn observe_restoration<const REMOTE: bool>(
    request: &RestoreBrowse,
) -> Result<[SourceFrame; 2], DriverError> {
    with_gallery::<REMOTE, _>(&request.gallery, &request.before, |page, url, source| {
        wait_for_sync(page)?;
        wait_for_server_order(page, &request.before)?;
        choose_thumbnail(page, &request.selection)?;
        if request.dark {
            use_dark_theme(page)?;
        }
        let before = read_sources(page)?;
        publish_images(source, &request.after, "\"gallery-restored\"")?;
        open_gallery(page, url)?;
        wait_for_sync(page)?;
        wait_for_server_order(page, &request.after)?;
        Ok([before, read_sources(page)?])
    })
}

fn observe_two_galleries<const REMOTE: bool>(
    request: &SeparateGalleries,
) -> Result<[SourceFrame; 2], DriverError> {
    with_gallery::<REMOTE, _>(&request.first, &request.server, |page, first, source| {
        wait_for_sync(page)?;
        wait_for_server_order(page, &request.server)?;
        choose_thumbnail(page, &request.first_selection)?;

        let (endpoint, _) = first.split_once('?').expect("gallery address and query");
        let second = gallery_url::<REMOTE>(endpoint.trim_end_matches('/'), &request.second);
        open_gallery(page, &second)?;
        wait_for_sync(page)?;
        let _files = pick_images(
            page,
            source,
            std::slice::from_ref(&request.second_selection.name),
        )?;
        wait_for_thumbnails(page, ImageOrigin::Local, 1)?;
        choose_thumbnail(page, &request.second_selection)?;

        open_gallery(page, first)?;
        wait_for_sync(page)?;
        wait_for_server_order(page, &request.server)?;
        let first_frame = read_sources(page)?;
        open_gallery(page, &second)?;
        wait_for_sync(page)?;
        wait_for_thumbnails(page, ImageOrigin::Local, 1)?;
        Ok([first_frame, read_sources(page)?])
    })
}

fn origin_selector(origin: ImageOrigin) -> &'static str {
    match origin {
        ImageOrigin::Server => ".server",
        ImageOrigin::Local => ".local",
    }
}

const THUMBNAILS: &str = "#thumbnails .thumbnail-select";
const SELECTED_THUMBNAIL: &str = ".thumbnail.is-current .thumbnail-select";

fn named_thumbnail(image: &NamedImage) -> String {
    format!(
        "#thumbnails .thumbnail{} .thumbnail-select[aria-label={}]",
        origin_selector(image.origin),
        json!(format!("Show {}", image.name)),
    )
}

fn wait_for_thumbnails(
    page: &Page<'_>,
    origin: ImageOrigin,
    count: usize,
) -> Result<(), DriverError> {
    let check = page
        .locator(&format!(
            "#thumbnails .thumbnail{}",
            origin_selector(origin)
        ))
        .expect()
        .to_have_count(count);
    if let Err(error) = check {
        let startup = page.locator("#application").attribute("data-error")?;
        let toast = page.locator("#toast").text()?;
        return Err(
            format!("{error}. Startup error {startup:?}. Gallery message {toast:?}").into(),
        );
    }
    Ok(())
}

fn wait_for_named_image(page: &Page<'_>, image: &NamedImage) -> Result<(), DriverError> {
    let origin = origin_selector(image.origin);
    let selected = format!(
        "#thumbnails .thumbnail.is-current{origin} .thumbnail-select[aria-label={}]",
        json!(format!("Show {}", image.name)),
    );
    page.locator("#photo-title")
        .expect()
        .to_have_text(&image.name)?;
    page.locator(&selected).expect().to_be_visible()?;
    let photo = format!("#current-slide{origin} #current-photo");
    page.locator(&photo).expect().to_be_visible()?;
    page.decode_images(&photo)?;
    Ok(())
}

fn read_origin(page: &Page<'_>, selector: &str) -> Result<ImageOrigin, DriverError> {
    let class = page
        .locator(selector)
        .attribute("class")?
        .unwrap_or_default();
    if class.split_ascii_whitespace().any(|part| part == "local") {
        return Ok(ImageOrigin::Local);
    }
    if class.split_ascii_whitespace().any(|part| part == "server") {
        return Ok(ImageOrigin::Server);
    }
    Err(format!("The Gallery element {selector} has no source class").into())
}

fn read_sources(page: &Page<'_>) -> Result<SourceFrame, DriverError> {
    let observed = page.observe_collection(THUMBNAILS, SELECTED_THUMBNAIL)?;
    let selected = observed
        .selected
        .ok_or("The Gallery has no selected thumbnail")?;
    let mut thumbnails = Vec::with_capacity(observed.elements.len());
    for (index, thumbnail) in observed.elements.iter().enumerate() {
        thumbnails.push(NamedImage {
            name: thumbnail_name(&thumbnail.name)?.into(),
            origin: read_origin(
                page,
                &format!("#thumbnails .thumbnail:nth-child({})", index + 1),
            )?,
        });
    }
    let theme = if page.locator("#gallery.gallery-dark").is_visible()? {
        ui_gallery::Theme::Dark
    } else {
        ui_gallery::Theme::Light
    };
    let current = page.locator("#current-photo").bounding_box()?;
    let badge = page.locator("#current-source");
    let bounds = badge.bounding_box()?;
    let classes = badge.attribute("class")?.unwrap_or_default();
    let icon = classes
        .split_ascii_whitespace()
        .find(|class| matches!(*class, "cloud" | "folder"))
        .ok_or("The source badge has no icon class")?;
    if !badge.computed_style("--gallery-icon")?.starts_with("url(") {
        return Err("The source badge has no icon resource".into());
    }
    Ok(SourceFrame {
        current: NamedImage {
            name: page.locator("#photo-title").text()?,
            origin: read_origin(page, "#current-slide")?,
        },
        selected: NamedImage {
            name: thumbnails[selected].name.clone(),
            origin: thumbnails[selected].origin,
        },
        thumbnails,
        theme,
        position: page.locator("#photo-count").text()?,
        badge: SourceBadge {
            label: badge
                .attribute("aria-label")?
                .ok_or("The source badge has no accessible label")?,
            icon: icon.into(),
            background: badge.computed_style("background-color")?,
            visible: badge.is_visible()? && badge.computed_style("opacity")?.parse::<f64>()? > 0.0,
            lower_right: bounds.x >= current.center().0
                && bounds.y >= current.center().1
                && bounds.x + bounds.width <= current.x + current.width
                && bounds.y + bounds.height <= current.y + current.height,
        },
    })
}

fn thumbnail_name(label: &str) -> Result<&str, DriverError> {
    label
        .strip_prefix("Show ")
        .ok_or_else(|| format!("Invalid thumbnail label {label:?}").into())
}

fn read_layout(page: &Page<'_>) -> Result<Layout, DriverError> {
    let collection = page.observe_collection(THUMBNAILS, SELECTED_THUMBNAIL)?;
    let selected = collection
        .selected
        .ok_or("The Gallery has no selected thumbnail")?;
    let main = page.locator("#current-photo").bounding_box()?;
    let previous = page.locator("#previous");
    let next = page.locator("#next");
    let sync = page.locator("#sync").bounding_box()?;
    let theme = page.locator("#theme").bounding_box()?;
    let faded = page.observe_images(
        "#thumbnails .thumbnail:not(.is-current):not(:hover) img",
        false,
    )?;
    Ok(Layout {
        current: page.locator("#photo-title").text()?,
        main_images: page.locator("#current-photo").count()?,
        main_width: main.width,
        main_top: main.y,
        main_bottom: main.y + main.height,
        previous_center: previous.bounding_box()?.center().0,
        next_center: next.bounding_box()?.center().0,
        main_center: main.center().0,
        thumbnail_count: collection.elements.len(),
        thumbnail_top: page.locator("#thumbnails").bounding_box()?.y,
        thumbnail_width: collection.elements[selected].element.bounds.width,
        other_thumbnail_opacity: faded.first().map_or(1.0, |image| image.opacity),
        previous_disabled: previous.attribute("disabled")?.is_some(),
        next_disabled: next.attribute("disabled")?.is_some(),
        previous_opacity: previous.computed_style("opacity")?.parse()?,
        next_opacity: next.computed_style("opacity")?.parse()?,
        selected_thumbnail: thumbnail_name(&collection.elements[selected].name)?.into(),
        toolbar_top: sync.y,
        sync_left: sync.x,
        theme_left: theme.x,
        control_size_difference: [
            (sync.width - theme.width).abs(),
            (sync.height - theme.height).abs(),
        ],
    })
}

struct GalleryFiles {
    directory: PathBuf,
    paths: Vec<PathBuf>,
}

impl GalleryFiles {
    fn create(endpoint: &str, names: &[String]) -> Result<Self, DriverError> {
        let port = endpoint.rsplit(':').next().expect("fixture endpoint port");
        let root = Path::new(env!("EWE_GALLERY_WORKSPACE_DIR"));
        let base = root.join(".gallery-acceptance.local");
        fs::create_dir_all(&base)?;
        let directory = base.join(format!("files-{port}"));
        fs::create_dir(&directory)?;
        let mut fixture = Self {
            directory,
            paths: Vec::with_capacity(names.len()),
        };
        for (name, artwork) in names.iter().zip(ARTWORK.into_iter().cycle().skip(2)) {
            let path = fixture.directory.join(format!("{name}.jpg"));
            fs::write(&path, artwork)?;
            fixture.paths.push(path);
        }
        Ok(fixture)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.directory.join(format!("{name}.jpg"))
    }
}

impl Drop for GalleryFiles {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.directory) {
            tracing::warn!(path = %self.directory.display(), %error, "Remove Gallery fixture files");
        }
    }
}

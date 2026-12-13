//! Drive the Gallery application in headless Chromium.

use std::{
    fs,
    future::Future,
    io::{BufRead, BufReader, Read},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc,
    time::Duration,
};

use ewe_specs::AsyncFixture;
use foundation_browser::{web, Page};
use serde_json::json;
use ui_gallery::{ImageOrigin, ServerReference};

use crate::{
    infra::shared::source::GallerySource,
    protocol::{
        BrowseObservation, BrowseRequest, Control, EmptyGallery, FolderBrowse, FolderObservation,
        GalleryProtocol, ImportBrowse, ImportObservation, Layout, MotionFrame, NamedImage,
        RestoreBrowse, SeparateGalleries, SourceAction, SourceBrowse, SourceFrame,
    },
};

type DriverError = Box<dyn std::error::Error + Send + Sync>;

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
}

const ARTWORK: [&[u8]; 3] = [
    include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.workbenches/ewe_desktop_ui/stories/03-browse-image-gallery/design/coast.jpg"
    )),
    include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.workbenches/ewe_desktop_ui/stories/03-browse-image-gallery/design/forest.jpg"
    )),
    include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.workbenches/ewe_desktop_ui/stories/03-browse-image-gallery/design/dunes.jpg"
    )),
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
    let ctx = foundation_core::env::host();
    let source = GallerySource::start(ctx.clone(), &format!("/api/gallery/{gallery}/snapshot"))?;
    publish_images(&source, images, "\"gallery-first\"")?;

    let (_application, endpoint) = start_application(&source.url(), depth)?;
    let browser = web::launch(ctx)?;
    let page = browser.new_page()?;
    let url = gallery_url::<REMOTE>(&endpoint, gallery);
    observe(&page, &url, &source)
}

fn gallery_url<const REMOTE: bool>(endpoint: &str, gallery: &str) -> String {
    let mode = if REMOTE { "remote" } else { "local" };
    format!("{endpoint}/?mode={mode}&gallery={gallery}&picker=input")
}

fn open_gallery(page: &Page<'_>, url: &str) -> Result<(), DriverError> {
    page.goto(url)?;
    page.locator("#gallery[data-ready=true]")
        .expect()
        .to_be_visible()?;
    Ok(())
}

fn observe_browsing<const REMOTE: bool>(
    request: BrowseRequest,
) -> Result<BrowseObservation, DriverError> {
    with_gallery::<REMOTE, _>(&request.gallery, &request.images, |page, _, _| {
        page.locator("#thumbnails .thumbnail")
            .expect()
            .to_have_count(request.images.len())?;
        wait_for_image(page, &request.images[0])?;
        if request.start != 0 {
            let initial = &request.images[request.start];
            page.locator(&thumbnail(initial)).click()?;
            wait_for_image(page, initial)?;
        }

        let mut motion = Vec::new();
        let mut scrolled_to_thumbnail = false;
        if let Some(action) = request.action {
            page.eval(START_MOTION)?;
            let control = match action.control {
                Control::Next => "#next".to_owned(),
                Control::Previous => "#previous".to_owned(),
                Control::Thumbnail(index) => {
                    let control = thumbnail(&request.images[index]);
                    scrolled_to_thumbnail = scroll_to_thumbnail(page, &control)?;
                    control
                }
            };
            page.locator(&control).click()?;
            wait_for_image(page, &action.destination)?;
            motion = serde_json::from_value::<Vec<MotionFrame>>(page.eval(STOP_MOTION)?)?;
        }
        let layout = serde_json::from_value::<Layout>(page.eval(READ_LAYOUT)?)?;
        Ok(BrowseObservation {
            layout,
            motion,
            scrolled_to_thumbnail,
        })
    })
}

fn scroll_to_thumbnail(page: &Page<'_>, selector: &str) -> Result<bool, DriverError> {
    let expression = format!(
        r##"(selector => {{
          const thumbnail = document.querySelector(selector);
          const strip = document.querySelector("#thumbnails");
          const thumbnailBox = thumbnail.getBoundingClientRect();
          const stripBox = strip.getBoundingClientRect();
          if (thumbnailBox.right <= stripBox.right && thumbnailBox.left >= stripBox.left) return false;
          thumbnail.scrollIntoView({{ block: "nearest", inline: "center" }});
          return true;
        }})({})"##,
        json!(selector),
    );
    Ok(serde_json::from_value(page.eval(&expression)?)?)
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
            let previous = source.server().requests().len();
            open_gallery(page, url)?;
            wait_for_sync(page)?;
            wait_for_thumbnails(page, ImageOrigin::Local, request.local.len())?;
            let requests = source.server().requests();
            assert_eq!(requests.len(), previous + 1, "{requests:?}");
            assert!(requests[previous].request_url.path().ends_with("/snapshot"));
        }

        let mut frames = vec![read_sources(page)?];
        for step in &request.steps {
            let control = match &step.action {
                SourceAction::Next => "#next".into(),
                SourceAction::Previous => "#previous".into(),
                SourceAction::Select(image) => named_thumbnail(image),
                SourceAction::ChangeTheme => "#theme".into(),
            };
            page.locator(&control).click()?;
            if matches!(step.action, SourceAction::ChangeTheme) {
                page.locator("#theme")
                    .expect()
                    .to_have_attribute("aria-pressed", "true")?;
            }
            wait_for_named_image(page, &step.destination)?;
            frames.push(read_sources(page)?);
        }
        Ok(frames)
    })
}

fn wait_for_sync(page: &Page<'_>) -> Result<(), DriverError> {
    page.locator("#sync")
        .expect()
        .to_have_attribute("data-sync", "synced")?;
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
        page.locator(command).click()
    })?;
    Ok(())
}

fn wait_for_import(page: &Page<'_>) -> Result<(), DriverError> {
    page.locator("#file")
        .expect()
        .to_have_attribute("aria-busy", "false")?;
    Ok(())
}

fn read_empty_gallery(page: &Page<'_>) -> Result<EmptyGallery, DriverError> {
    page.locator("#empty").expect().to_be_visible()?;
    Ok(EmptyGallery {
        message: page.locator("#empty p").text()?.trim().to_owned(),
        images: page
            .locator("#stage .slide:not([aria-hidden=true]) .photo")
            .count()?,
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
        let message = web::visible_text(page, "#toast-message")?;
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

        if let Some(during) = &request.during {
            install_scan_pause(page, &during.delayed_file)?;
        }
        choose_paths(page, &[folder], "#add-folder")?;
        let during = if let Some(during) = &request.during {
            page.eval("galleryScan.started")?;
            page.locator("#file")
                .expect()
                .to_have_attribute("aria-busy", "true")?;
            page.locator("#next").click()?;
            wait_for_named_image(page, &during.selection)?;
            let frame = read_sources(page)?;
            page.eval("galleryScan.release()")?;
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

fn install_scan_pause(page: &Page<'_>, delayed_file: &str) -> Result<(), DriverError> {
    page.eval(&format!(
        r"(name => {{
          const open = File.prototype.stream;
          const started = Promise.withResolvers();
          const resume = Promise.withResolvers();
          File.prototype.stream = function () {{
            const stream = open.call(this);
            if (this.name !== name) return stream;
            File.prototype.stream = open;
            return stream.pipeThrough(new TransformStream({{
              async transform(chunk, controller) {{
                started.resolve();
                await resume.promise;
                controller.enqueue(chunk);
              }},
            }}));
          }};
          window.galleryScan = {{ started: started.promise, release: resume.resolve }};
        }})({})",
        json!(delayed_file),
    ))?;
    Ok(())
}

fn choose_thumbnail(page: &Page<'_>, image: &NamedImage) -> Result<(), DriverError> {
    let control = named_thumbnail(image);
    scroll_to_thumbnail(page, &control)?;
    page.locator(&control).click()?;
    wait_for_named_image(page, image)
}

fn wait_for_server_order(page: &Page<'_>, names: &[String]) -> Result<(), DriverError> {
    wait_for_thumbnails(page, ImageOrigin::Server, names.len())?;
    for (index, name) in names.iter().enumerate() {
        let expected = named_thumbnail(&NamedImage::server(name));
        page.locator(&format!("{expected}:nth-child({})", index + 1))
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
            page.locator("#theme").click()?;
            page.locator("#theme")
                .expect()
                .to_have_attribute("aria-pressed", "true")?;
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
        ImageOrigin::Server => "[data-origin=server]",
        ImageOrigin::Local => "[data-origin=local]",
    }
}

fn named_thumbnail(image: &NamedImage) -> String {
    format!(
        "#thumbnails .thumbnail{}[aria-label={}]",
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
        let startup = page.locator("#startup-error").text()?;
        let toast = page.locator("#toast-message").text()?;
        return Err(format!("{error}; startup: {startup:?}; message: {toast:?}").into());
    }
    Ok(())
}

fn wait_for_named_image(page: &Page<'_>, image: &NamedImage) -> Result<(), DriverError> {
    let active = format!(
        "#stage .slide:not([aria-hidden=true]){} .photo[alt={}]",
        origin_selector(image.origin),
        json!(image.name),
    );
    let selected = format!("{}[aria-current=true]", named_thumbnail(image));
    wait_for_selection(page, &active, &selected)
}

fn read_sources(page: &Page<'_>) -> Result<SourceFrame, DriverError> {
    Ok(serde_json::from_value(page.eval(READ_SOURCES)?)?)
}

fn thumbnail(image: &str) -> String {
    format!("#thumbnails .thumbnail[data-image={}]", json!(image))
}

fn wait_for_image(page: &Page<'_>, image: &str) -> Result<(), DriverError> {
    let active = format!(
        "#stage .slide:not([aria-hidden=true])[data-image={}] .photo",
        json!(image)
    );
    let selected = format!("{}[aria-current=true]", thumbnail(image));
    wait_for_selection(page, &active, &selected)
}

fn wait_for_selection(page: &Page<'_>, active: &str, selected: &str) -> Result<(), DriverError> {
    page.locator(active).expect().to_be_visible()?;
    page.eval(&format!(
        "document.querySelector({}).decode()",
        json!(active)
    ))?;
    page.locator("#stage .slide").expect().to_have_count(1)?;
    page.locator(selected).expect().to_be_visible()?;
    Ok(())
}

const READ_SOURCES: &str = r##"
(() => {
  const active = document.querySelector("#stage .slide:not([aria-hidden=true])");
  const image = active.querySelector(".photo");
  const badge = active.querySelector(".source-tag");
  const imageBox = image.getBoundingClientRect();
  const badgeBox = badge.getBoundingClientRect();
  const style = getComputedStyle(badge);
  const thumbnails = [...document.querySelectorAll("#thumbnails .thumbnail")];
  const named = button => ({
    name: button.getAttribute("aria-label").slice("Show ".length),
    origin: button.dataset.origin,
  });
  return {
    current: { name: image.alt, origin: active.dataset.origin },
    selected: named(thumbnails.find(button => button.getAttribute("aria-current") === "true")),
    thumbnails: thumbnails.map(named),
    theme: document.documentElement.dataset.theme,
    position: document.querySelector("#photo-count").textContent,
    badge: {
      label: badge.getAttribute("aria-label"),
      icon: badge.querySelector("use").getAttribute("href"),
      background: style.backgroundColor,
      lower_right: badgeBox.left >= imageBox.left + imageBox.width / 2 &&
        badgeBox.top >= imageBox.top + imageBox.height / 2 &&
        badgeBox.right <= imageBox.right && badgeBox.bottom <= imageBox.bottom,
      visible: badge.checkVisibility({ opacityProperty: true, visibilityProperty: true }) &&
        badgeBox.width > 0 && badgeBox.height > 0,
    },
  };
})()
"##;

struct GalleryFiles {
    directory: PathBuf,
    paths: Vec<PathBuf>,
}

impl GalleryFiles {
    fn create(endpoint: &str, names: &[String]) -> Result<Self, DriverError> {
        let port = endpoint.rsplit(':').next().expect("fixture endpoint port");
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .expect("workspace root");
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

const START_MOTION: &str = r##"
(() => {
  const stage = document.querySelector("#stage");
  const frames = [];
  let collecting = true;
  function sample() {
    const incoming = stage.querySelector(".slide:not([aria-hidden=true])");
    const outgoing = stage.querySelector(".slide[aria-hidden=true]");
    if (incoming && outgoing) {
      const origin = stage.getBoundingClientRect().left;
      frames.push({
        incoming_x: incoming.getBoundingClientRect().left - origin,
        outgoing_x: outgoing.getBoundingClientRect().left - origin,
      });
    }
    if (collecting) requestAnimationFrame(sample);
  }
  window.galleryMotion = {
    stop() {
      collecting = false;
      return frames;
    },
  };
  requestAnimationFrame(sample);
})()
"##;

const STOP_MOTION: &str = r"
new Promise(resolve => {
  requestAnimationFrame(() => requestAnimationFrame(() => {
    const frames = window.galleryMotion.stop();
    delete window.galleryMotion;
    resolve(frames);
  }));
})
";

const READ_LAYOUT: &str = r##"
(() => {
  const stage = document.querySelector("#stage");
  const active = stage.querySelector(".slide:not([aria-hidden=true])");
  const main = active.querySelector(".photo").getBoundingClientRect();
  const previous = document.querySelector("#previous");
  const next = document.querySelector("#next");
  const row = document.querySelector("#thumbnails");
  const thumbnails = row.querySelectorAll(".thumbnail");
  const selected = row.querySelector(".thumbnail[aria-current=true]");
  const other = row.querySelector(".thumbnail:not([aria-current=true]) img");
  const sync = document.querySelector("#sync").getBoundingClientRect();
  const theme = document.querySelector("#theme").getBoundingClientRect();
  function center(control) {
    const box = control.getBoundingClientRect();
    return box.left + box.width / 2;
  }
  return {
    current: active.dataset.image,
    main_images: stage.querySelectorAll(".slide:not([aria-hidden=true]) .photo").length,
    main_width: main.width,
    main_top: main.top,
    main_bottom: main.bottom,
    main_center: main.left + main.width / 2,
    previous_center: center(previous),
    next_center: center(next),
    thumbnail_count: thumbnails.length,
    thumbnail_top: row.getBoundingClientRect().top,
    thumbnail_width: selected.getBoundingClientRect().width,
    other_thumbnail_opacity: other ? Number(getComputedStyle(other).opacity) : 1,
    previous_disabled: previous.disabled,
    next_disabled: next.disabled,
    previous_opacity: Number(getComputedStyle(previous).opacity),
    next_opacity: Number(getComputedStyle(next).opacity),
    selected_thumbnail: selected.dataset.image,
    toolbar_top: sync.top,
    sync_left: sync.left,
    theme_left: theme.left,
  };
})()
"##;

struct ApplicationProcess(Child);

impl Drop for ApplicationProcess {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(None)) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

fn start_application(
    source: &str,
    depth: Option<u32>,
) -> Result<(ApplicationProcess, String), DriverError> {
    let package = Path::new(env!("CARGO_MANIFEST_DIR"));
    let server = package.join("web/serve.mjs");
    let default_artifacts = package.join("../../.gallery-acceptance.local/pkg");
    let artifacts = std::env::var_os("EWE_GALLERY_WASM_DIR")
        .map_or(default_artifacts, std::path::PathBuf::from);
    let mut command = Command::new("node");
    command
        .arg(&server)
        .args(["--bind", "127.0.0.1", "--port", "0", "--wasm-dir"])
        .arg(artifacts)
        .args(["--snapshot-endpoint", source])
        .stdout(Stdio::piped());
    if let Some(depth) = depth {
        command.args(["--folder-depth", &depth.to_string()]);
    }
    let mut application = ApplicationProcess(command.spawn()?);
    let stdout = application
        .0
        .stdout
        .take()
        .expect("pipe the endpoint output");
    let (reply, endpoint) = mpsc::sync_channel(1);
    let reader = std::thread::spawn(move || {
        let mut line = String::new();
        let read = BufReader::new(stdout.take(512)).read_line(&mut line);
        let _ = reply.send(read.map(|_| line.trim().to_owned()));
    });
    let result = endpoint.recv_timeout(Duration::from_secs(15));
    let endpoint = match result {
        Ok(endpoint) => {
            reader.join().expect("read the Gallery endpoint");
            endpoint?
        }
        Err(error) => {
            drop(application);
            reader.join().expect("close the Gallery endpoint reader");
            return Err(error.into());
        }
    };
    if !endpoint.starts_with("http://127.0.0.1:") {
        return Err(format!(
            "Gallery app did not publish a listening endpoint: {}",
            server.display()
        )
        .into());
    }
    Ok((application, endpoint))
}

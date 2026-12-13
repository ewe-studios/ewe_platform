//! Drive the Gallery application in headless Chromium.

use std::{
    future::Future,
    io::{BufRead, BufReader, Read},
    path::Path,
    process::{Child, Command, Stdio},
    sync::{mpsc, Arc},
    time::Duration,
};

use ewe_specs::AsyncFixture;
use foundation_browser::{web, Page};
use foundation_ui_native::test_infrastructure::{
    ServerStub, SimpleHeader, SimpleHeaders, SimpleMethod, SimpleResponse, Status,
};
use serde_json::json;

use crate::protocol::{
    BrowseObservation, BrowseRequest, Control, EmptyGallery, GalleryProtocol, Layout, MotionFrame,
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
            with_gallery::<REMOTE, _>(&gallery, &[], |page| {
                let message = page.locator("#empty");
                message.expect().to_be_visible()?;
                Ok(EmptyGallery {
                    message: page.locator("#empty p").text()?.trim().to_owned(),
                    images: page
                        .locator("#stage .slide:not([aria-hidden=true]) .photo")
                        .count()?,
                })
            })
        })
        .await
        .expect("open the production Gallery and observe its empty state")
    }

    async fn browse(&mut self, request: BrowseRequest) -> BrowseObservation {
        blocking::unblock(move || observe_browsing::<REMOTE>(request))
            .await
            .expect("browse the production Gallery and observe the selected image")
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

fn headers(content_type: &str) -> SimpleHeaders {
    SimpleHeaders::from([(SimpleHeader::CONTENT_TYPE, vec![content_type.into()])])
}

fn register_images(
    source: &ServerStub,
    pictures: &[String],
    path: &str,
) -> Result<(), DriverError> {
    let mut images = Vec::with_capacity(pictures.len());
    for (name, artwork) in pictures.iter().zip(ARTWORK.into_iter().cycle()) {
        let url = format!("/images/{name}.jpg");
        images.push(json!({"id": name, "name": name, "version": "1", "url": url}));
        source.register_response(
            SimpleMethod::GET,
            &url,
            SimpleResponse::new(Status::OK, headers("image/jpeg"), Arc::from(artwork)),
            false,
        )?;
    }

    let payload = serde_json::to_vec(&json!({"images": images}))?;
    let snapshot_headers = SimpleHeaders::from([
        (SimpleHeader::CONTENT_TYPE, vec!["application/json".into()]),
        (SimpleHeader::ETAG, vec!["\"gallery-first\"".into()]),
    ]);
    source.register_response(
        SimpleMethod::GET,
        path,
        SimpleResponse::new(Status::OK, snapshot_headers, Arc::from(payload)),
        false,
    )?;
    Ok(())
}

fn with_gallery<const REMOTE: bool, T>(
    gallery: &str,
    images: &[String],
    observe: impl FnOnce(&Page<'_>) -> Result<T, DriverError>,
) -> Result<T, DriverError> {
    let ctx = foundation_core::env::host();
    let source = ServerStub::start(ctx.clone(), None)?;
    let snapshot = format!("/api/gallery/{gallery}/snapshot");
    register_images(&source, images, &snapshot)?;

    let (_application, endpoint) = start_application(&format!("{}{snapshot}", source.endpoint()))?;
    let browser = web::launch(ctx)?;
    let page = browser.new_page()?;
    let mode = if REMOTE { "remote" } else { "local" };
    page.goto(&format!("{endpoint}/?mode={mode}&gallery={gallery}"))?;
    page.locator("#gallery[data-ready=true]")
        .expect()
        .to_be_visible()?;
    observe(&page)
}

fn observe_browsing<const REMOTE: bool>(
    request: BrowseRequest,
) -> Result<BrowseObservation, DriverError> {
    with_gallery::<REMOTE, _>(&request.gallery, &request.images, |page| {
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
        if let Some(action) = request.action {
            page.eval(START_MOTION)?;
            let control = match action.control {
                Control::Next => "#next".to_owned(),
                Control::Previous => "#previous".to_owned(),
                Control::Thumbnail(index) => thumbnail(&request.images[index]),
            };
            page.locator(&control).click()?;
            wait_for_image(page, &action.destination)?;
            motion = serde_json::from_value::<Vec<MotionFrame>>(page.eval(STOP_MOTION)?)?;
        }
        let layout = serde_json::from_value::<Layout>(page.eval(READ_LAYOUT)?)?;
        Ok(BrowseObservation { layout, motion })
    })
}

fn thumbnail(image: &str) -> String {
    format!("#thumbnails .thumbnail[data-image={}]", json!(image))
}

fn wait_for_image(page: &Page<'_>, image: &str) -> Result<(), DriverError> {
    let active = format!(
        "#stage .slide:not([aria-hidden=true])[data-image={}] .photo",
        json!(image)
    );
    page.locator(&active).expect().to_be_visible()?;
    page.eval(&format!(
        "document.querySelector({}).decode()",
        json!(active)
    ))?;
    page.locator("#stage .slide").expect().to_have_count(1)?;
    page.locator(&format!("{}[aria-current=true]", thumbnail(image)))
        .expect()
        .to_be_visible()?;
    Ok(())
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

fn start_application(source: &str) -> Result<(ApplicationProcess, String), DriverError> {
    let package = Path::new(env!("CARGO_MANIFEST_DIR"));
    let server = package.join("web/serve.mjs");
    let default_artifacts = package.join("../../.gallery-acceptance.local/pkg");
    let artifacts = std::env::var_os("EWE_GALLERY_WASM_DIR")
        .map_or(default_artifacts, std::path::PathBuf::from);
    let mut application = ApplicationProcess(
        Command::new("node")
            .arg(&server)
            .args(["--bind", "127.0.0.1", "--port", "0", "--wasm-dir"])
            .arg(artifacts)
            .args(["--snapshot-endpoint", source])
            .stdout(Stdio::piped())
            .spawn()?,
    );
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

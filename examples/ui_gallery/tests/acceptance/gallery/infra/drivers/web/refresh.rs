//! Control when the Gallery receives a Server snapshot.

use std::time::Duration;

use foundation_browser::Page;
use ui_gallery::{ImageOrigin, RefreshTrigger, ServerReference};

use crate::{
    infra::shared::source::GallerySource,
    protocol::{
        NamedImage, RefreshBrowse, RefreshObservation, ServerChange, ServerUpdate,
        UpdateObservation,
    },
};

use super::{
    choose_thumbnail, open_gallery, pick_images, publish_images, read_sources,
    sample_current_image, source_requests, wait_for_named_image, wait_for_sync,
    wait_for_thumbnails, with_gallery, with_gallery_page, DriverError, ARTWORK,
};

// This fixture advances the browser clock and releases its fifteen-minute timer.
const CLOCK: &str = r"
(() => {
  const now = performance.now.bind(performance);
  const setTimeout = window.setTimeout.bind(window);
  const waiting = [];
  let offset = 0;
  Object.defineProperty(performance, 'now', {value: () => now() + offset});
  window.setTimeout = (callback, delay, ...args) => {
    if (delay >= 899_000 && delay <= 900_000 && typeof callback === 'function') {
      waiting.push(() => callback(...args));
      return -waiting.length;
    }
    return setTimeout(callback, delay, ...args);
  };
  window.advanceGalleryClock = () => {
    const ready = waiting.shift();
    if (!ready) throw new Error('The Gallery did not start its fifteen-minute timer');
    offset += 900_000;
    ready();
  };
})();
";

pub(super) fn observe<const REMOTE: bool>(
    request: &RefreshBrowse,
) -> Result<RefreshObservation, DriverError> {
    with_gallery_page::<REMOTE, _>(
        &request.gallery,
        &request.images,
        None,
        |page, url, source| {
            if request.trigger == RefreshTrigger::Scheduled {
                page.add_init_script(CLOCK)?;
            }
            open_gallery(page, url)?;
            wait_for_sync(page)?;
            wait_for_thumbnails(page, ImageOrigin::Server, request.images.len())?;
            let before = snapshot_checks(source);
            let release = source.pause_snapshot();
            match request.trigger {
                RefreshTrigger::Open => open_gallery(page, url)?,
                RefreshTrigger::Scheduled => {
                    page.eval("advanceGalleryClock()")?;
                }
                RefreshTrigger::Manual => page.locator("#sync").click()?,
                RefreshTrigger::Retry => return Err("Use a failed snapshot to test retry".into()),
            }
            page.locator("#sync.syncing").expect().to_be_visible()?;
            let pulsed = pulse(page)?;
            if request.browse_during_check {
                page.locator("#next").click()?;
            }
            let current = usize::from(request.browse_during_check);
            wait_for_named_image(page, &NamedImage::server(&request.images[current]))?;
            page.locator("#outgoing-slide").expect().to_be_hidden()?;
            let during = read_sources(page)?;
            release
                .try_send(())
                .map_err(|_| "Release the pending Server snapshot")?;
            wait_for_sync(page)?;
            let sync = page.locator("#sync");
            Ok(RefreshObservation {
                during,
                after: read_sources(page)?,
                pulsed,
                steady_after: sync.computed_style("animation-name")? == "none"
                    && sync.computed_style("opacity")? == "1",
                snapshot_checks: snapshot_checks(source) - before,
            })
        },
    )
}

fn snapshot_checks(source: &GallerySource) -> usize {
    source_requests(source)
        .iter()
        .filter(|path| path.ends_with("/snapshot"))
        .count()
}

pub(super) fn update<const REMOTE: bool>(
    request: &ServerUpdate,
) -> Result<UpdateObservation, DriverError> {
    with_gallery::<REMOTE, _>(&request.gallery, &request.server, |page, _, source| {
        wait_for_sync(page)?;
        let _files = pick_images(page, source, &request.local)?;
        wait_for_thumbnails(page, ImageOrigin::Local, request.local.len())?;
        choose_thumbnail(page, &request.selection)?;
        page.locator("#outgoing-slide").expect().to_be_hidden()?;
        let before = read_sources(page)?;
        let initial_pixels = sample_current_image(page)?;
        let downloads = image_downloads(source);

        let held_image = stage_change(source, request)?;
        let hold = held_image.as_deref().map(|path| source.pause_image(path));
        let snapshot = hold.is_none().then(|| source.pause_snapshot());
        page.locator("#sync").click()?;
        page.locator("#sync.syncing").expect().to_be_visible()?;
        if let Some(hold) = &hold {
            hold.requested.recv_timeout(Duration::from_secs(5))?;
        }
        if !page.wait_for_reactive(120, 5000)? {
            return Err("The Gallery did not settle while the Server response was held".into());
        }
        let during = read_sources(page)?;
        let held_pixels = sample_current_image(page)?;
        let release = hold
            .map(|hold| hold.release)
            .or(snapshot)
            .expect("hold the Server reply");
        release
            .try_send(())
            .map_err(|_| "Release the pending Server update")?;

        wait_for_sync(page)?;
        let after = read_sources(page)?;
        Ok(UpdateObservation {
            before,
            during,
            after,
            pixels: [initial_pixels, held_pixels, sample_current_image(page)?],
            image_downloads: image_downloads(source) - downloads,
        })
    })
}

fn stage_change(
    source: &GallerySource,
    request: &ServerUpdate,
) -> Result<Option<String>, DriverError> {
    match &request.change {
        ServerChange::Unchanged => Ok(None),
        ServerChange::Order { names, held_image } => {
            publish_images(source, names, "\"gallery-update\"")?;
            Ok(Some(format!("/images/{held_image}.jpg")))
        }
        ServerChange::Picture { name } => {
            let location = format!("/images/{name}-replacement.jpg");
            source.provide_image(&location, ARTWORK[2]);
            let images: Vec<_> = request
                .server
                .iter()
                .map(|image| {
                    let replacement = image == name;
                    ServerReference {
                        id: image.clone(),
                        name: image.clone(),
                        version: if replacement { "2".into() } else { "1".into() },
                        location: if replacement {
                            location.clone()
                        } else {
                            format!("/images/{image}.jpg")
                        },
                    }
                })
                .collect();
            source.publish("\"gallery-picture\"", &images)?;
            Ok(Some(location))
        }
    }
}

fn image_downloads(source: &GallerySource) -> usize {
    source_requests(source)
        .iter()
        .filter(|path| path.starts_with("/images/"))
        .count()
}

fn pulse(page: &Page<'_>) -> Result<bool, DriverError> {
    let sync = page.locator("#sync");
    if !page.pause_animations("#sync", 1, Duration::ZERO, Duration::from_secs(2))? {
        return Ok(false);
    }
    let minimum = sync.computed_style("opacity")?.parse::<f64>()?;
    let maximum = page.pause_animations(
        "#sync",
        1,
        Duration::from_millis(500),
        Duration::from_secs(2),
    )?;
    let opacity = sync.computed_style("opacity")?.parse::<f64>()?;
    page.resume_animations()?;
    Ok(maximum && opacity > minimum)
}

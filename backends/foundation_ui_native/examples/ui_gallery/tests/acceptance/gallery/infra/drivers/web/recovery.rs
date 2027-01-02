//! Observe browsing and messages while the Server fails or recovers.

use std::time::Duration;

use ui_gallery::ImageOrigin;

use crate::{
    infra::shared::source::GallerySource,
    protocol::{
        MissingServerObservation, NamedImage, NoticeAction, NoticeObservation, NoticeSource,
        OutageObservation,
    },
};

use super::{
    choose_thumbnail, open_gallery, pick_images, publish_images, read_sources, source_requests,
    wait_for_named_image, wait_for_sync, wait_for_thumbnails, with_gallery, with_gallery_page,
    DriverError, ARTWORK,
};

const FAILURE: &str = "unable to sync with server, retry later";
const NEW_IMAGES: &str = "New Server images are available";
const LOST_IMAGE: &str = "/images/Forest.jpg";

pub(super) fn outage<const REMOTE: bool>(
    gallery: &str,
    recover: bool,
) -> Result<OutageObservation, DriverError> {
    let server = ["Coast".into(), "Forest".into()];
    with_gallery::<REMOTE, _>(gallery, &server, |page, _, source| {
        wait_for_sync(page)?;
        let _files = pick_images(page, source, &["Dunes".into()])?;
        wait_for_thumbnails(page, ImageOrigin::Local, 1)?;
        choose_thumbnail(page, &NamedImage::server("Forest"))?;
        let before = request_count(source, "/snapshot");
        source.set_offline(true);
        page.locator("#sync").click()?;
        let offline = page.locator("#sync.offline");
        offline.expect().to_be_visible()?;
        page.locator("#toast").expect().to_have_text(FAILURE)?;
        let message = page.locator("#toast").text()?;
        let ring_unlit = offline.computed_style("animation-name")? == "none";
        if recover {
            source.set_offline(false);
        }
        page.locator("#next").click()?;
        wait_for_named_image(page, &NamedImage::local("Dunes"))?;
        let during = read_sources(page)?;
        if recover {
            wait_for_sync(page)?;
        }
        Ok(OutageObservation {
            during,
            after: read_sources(page)?,
            message,
            ring_unlit,
            recovered: page.locator("#sync.synced").is_visible()?,
            snapshot_checks: request_count(source, "/snapshot") - before,
        })
    })
}

pub(super) fn missing_image<const REMOTE: bool>(
    gallery: &str,
    reopen: bool,
) -> Result<MissingServerObservation, DriverError> {
    let server = ["Coast".into(), "Forest".into(), "Canyon".into()];
    with_gallery_page::<REMOTE, _>(gallery, &server, None, |page, url, source| {
        source.remove_image(LOST_IMAGE);
        open_gallery(page, url)?;
        page.locator("#sync.synced")
            .expect()
            .timeout(Duration::from_secs(12))
            .to_be_visible()?;
        let _files = pick_images(page, source, &["Dunes".into()])?;
        wait_for_thumbnails(page, ImageOrigin::Local, 1)?;
        let before = read_sources(page)?;
        let failed_attempts = request_count(source, LOST_IMAGE);
        source.provide_image(LOST_IMAGE, ARTWORK[1]);
        if reopen {
            open_gallery(page, url)?;
        } else {
            page.locator("#next").click()?;
            wait_for_named_image(page, &NamedImage::server("Canyon"))?;
            page.locator("#next").click()?;
            wait_for_named_image(page, &NamedImage::local("Dunes"))?;
            let release = source.pause_snapshot();
            page.locator("#sync").click()?;
            page.locator("#sync.syncing").expect().to_be_visible()?;
            release
                .try_send(())
                .map_err(|_| "Release the pending Server snapshot")?;
        }
        wait_for_sync(page)?;
        Ok(MissingServerObservation {
            before,
            after: read_sources(page)?,
            failed_attempts,
            new_attempts: request_count(source, LOST_IMAGE) - failed_attempts,
        })
    })
}

fn request_count(source: &GallerySource, suffix: &str) -> usize {
    source_requests(source)
        .iter()
        .filter(|path| path.ends_with(suffix))
        .count()
}

pub(super) fn message<const REMOTE: bool>(
    gallery: &str,
    notice: NoticeSource,
    action: NoticeAction,
) -> Result<NoticeObservation, DriverError> {
    let server = ["Coast".into(), "Forest".into()];
    with_gallery::<REMOTE, _>(gallery, &server, |page, _, source| {
        wait_for_sync(page)?;
        let toast = page.locator("#toast");
        if toast.is_visible()? {
            toast.click()?;
            toast.expect().to_be_hidden()?;
        }
        let text = match notice {
            NoticeSource::NewImages => {
                let updated = ["Coast".into(), "Forest".into(), "Canyon".into()];
                publish_images(source, &updated, "\"gallery-new-pictures\"")?;
                NEW_IMAGES
            }
            NoticeSource::Outage => {
                source.set_offline(true);
                FAILURE
            }
        };
        let before = read_sources(page)?.current;
        page.locator("#sync").click()?;
        toast.expect().to_have_text(text)?;
        let text = toast.text()?;
        let start = source.clock().now();
        match action {
            NoticeAction::Browse => {
                page.locator("#next").click()?;
                wait_for_named_image(page, &NamedImage::server("Forest"))?;
            }
            NoticeAction::Dismiss => {
                toast.click()?;
                toast.expect().to_be_hidden()?;
            }
            NoticeAction::Wait => toast.expect().to_be_hidden()?,
        }
        // Record the elapsed time immediately before follow-up browser queries run.
        let elapsed = source.clock().now().duration_since(start);
        Ok(NoticeObservation {
            text,
            before,
            after: read_sources(page)?.current,
            visible_after: toast.is_visible()?,
            elapsed,
        })
    })
}

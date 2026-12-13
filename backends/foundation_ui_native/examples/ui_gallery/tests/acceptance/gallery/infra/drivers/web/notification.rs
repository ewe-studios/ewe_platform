//! Keep a scrolled thumbnail under the pointer when a message expires.

use std::time::Duration;

use ui_gallery::GalleryConfig;

use super::{
    current_image_identity, named_thumbnail, open_gallery, wait_for_named_image, wait_for_sync,
    wait_for_thumbnails, with_gallery_page, within_horizontal_bounds, DriverError, ImageOrigin,
    NamedImage,
};
use crate::spec::valtron;

#[valtron::test]
async fn local_thumbnail_stays_under_pointer_when_message_expires() {
    blocking::unblock(expire_over_thumbnail::<false>)
        .await
        .unwrap();
}

#[valtron::test]
async fn remote_thumbnail_stays_under_pointer_when_message_expires() {
    blocking::unblock(expire_over_thumbnail::<true>)
        .await
        .unwrap();
}

fn expire_over_thumbnail<const REMOTE: bool>() -> Result<(), DriverError> {
    let names: Vec<_> = (0..12).map(|index| format!("photo-{index}")).collect();
    with_gallery_page::<REMOTE, _>("pointer", &names, None, |page, url, _| {
        let duration = GalleryConfig::default().bubble_duration;
        let timer =
            page.control_timers(duration.saturating_sub(Duration::from_millis(100))..=duration)?;
        open_gallery(page, url)?;
        wait_for_sync(page)?;
        wait_for_thumbnails(page, ImageOrigin::Server, names.len())?;
        page.locator("#toast").expect().to_be_visible()?;
        let photo = NamedImage::server(&names[11]);
        let selector = named_thumbnail(&photo);
        let control = page.locator(&selector);
        let strip = page.locator("#thumbnails");
        let area = strip.bounding_box()?;
        assert!(!within_horizontal_bounds(control.bounding_box()?, area));
        control.scroll_into_view()?;
        let before = control.bounding_box()?;
        assert!(within_horizontal_bounds(before, area));
        let original_image = current_image_identity(page)?;
        control.hover()?;
        assert_eq!(timer.advance(duration)?, 1);
        page.locator("#toast").expect().to_have_count(0)?;
        let after = control.bounding_box()?;
        assert_eq!(
            before, after,
            "The thumbnail moved when the message expired"
        );
        assert_eq!(original_image, current_image_identity(page)?);
        strip.click_at_offset(
            before.x - area.x + before.width * 0.9,
            before.y - area.y + before.height * 0.85,
        )?;
        wait_for_named_image(page, &photo)
    })
}

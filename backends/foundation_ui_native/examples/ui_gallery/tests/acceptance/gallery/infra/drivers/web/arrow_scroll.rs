//! Verify the thumbnail row without scrolling from the driver.

use std::time::Duration;

use foundation_browser::{web, Page};
use ui_gallery::{GalleryConfig, ImageOrigin};

use super::{
    open_gallery, use_dark_theme, wait_for_sync, wait_for_thumbnails, with_gallery_runtime_page,
    within_horizontal_bounds, DriverError,
};

const ROW: &str = "#thumbnails";
const CURRENT_THUMBNAIL: &str = "#thumbnails .thumbnail.is-current";
const THUMBNAILS: &str = "#thumbnails .thumbnail";
const FIRST_CONTROL: &str = "#thumbnails .thumbnail:first-child .thumbnail-select";

pub(super) fn observe<const REMOTE: bool>(width: u32, height: u32) -> Result<(), DriverError> {
    let config = GalleryConfig::default();
    let radius = config.validation_radius.max(config.page_size / 2);
    let initial_count = usize::try_from(radius)? + 1;
    let images: Vec<_> = (0..initial_count + 5)
        .map(|index| format!("arrow-{index:02}"))
        .collect();
    with_gallery_runtime_page::<REMOTE, _>(
        "arrow-scroll",
        &images,
        None,
        web::Runtime::Production,
        |page, url, _| {
            page.set_viewport(width, height)?;
            open_gallery(page, url)?;
            wait_for_sync(page)?;
            wait_for_thumbnails(page, ImageOrigin::Server, initial_count)?;
            let page_y = page.locator("body").bounding_box()?.y;
            let last = images.len() - 1;
            let row = page.locator(ROW).bounding_box()?;
            let end = page
                .locator(&thumbnail_named(&images[initial_count - 1]))
                .bounding_box()?;
            assert!(
                end.x + end.width > row.x + row.width,
                "The row must overflow"
            );
            assert_eq!(page.locator(&thumbnail_named(&images[last])).count()?, 0);
            check_selection(page, &images[0], page_y)?;
            assert!(page.locator("#previous").attribute("disabled")?.is_some());

            for name in images.iter().skip(1) {
                follow_arrow(page, "#next", name, page_y)?;
            }
            assert!(page.locator("#next").attribute("disabled")?.is_some());
            assert_eq!(page.locator(&thumbnail_named(&images[0])).count()?, 0);
            let last_thumbnail = page.locator(CURRENT_THUMBNAIL);
            let before_theme = last_thumbnail.bounding_box()?;
            use_dark_theme(page)?;
            let after_theme = last_thumbnail.bounding_box()?;
            assert!(
                (before_theme.x - after_theme.x).abs() < 1.0,
                "Changing theme moved the thumbnail row"
            );

            for name in images.iter().take(last).rev() {
                follow_arrow(page, "#previous", name, page_y)?;
            }
            assert!(page.locator("#previous").attribute("disabled")?.is_some());
            assert_eq!(page.locator(&thumbnail_named(&images[last])).count()?, 0);
            Ok(())
        },
    )
}

fn thumbnail_named(name: &str) -> String {
    format!(r#"{THUMBNAILS}:has(> .thumbnail-select[aria-label="Show {name}"])"#)
}

fn follow_arrow(
    page: &Page<'_>,
    arrow: &str,
    name: &str,
    initial_page_y: f64,
) -> Result<(), DriverError> {
    let row = page.locator(ROW).bounding_box()?;
    let first = page.locator(FIRST_CONTROL);
    let thumbnails = page.locator(THUMBNAILS);
    let before_window = (first.attribute("aria-label")?, thumbnails.count()?);
    let card = page.locator(&thumbnail_named(name));
    let before = if card.count()? == 0 {
        None
    } else {
        Some(card.bounding_box()?)
    };

    page.locator(arrow).click()?;
    check_selection(page, name, initial_page_y)?;
    if page.locator(arrow).attribute("disabled")?.is_none() {
        assert!(
            page.locator(&format!("{arrow}:focus")).is_visible()?,
            "The active arrow lost focus during the selection update"
        );
    }

    // A change to the item window can move the same card to a different slot.
    let same_window = before_window == (first.attribute("aria-label")?, thumbnails.count()?);
    if let Some(before) = before.filter(|_| same_window) {
        let expected = if before.x < row.x {
            before.x - row.x
        } else {
            (before.x + before.width - row.x - row.width).max(0.0)
        };
        let shift = before.x - card.bounding_box()?.x;
        assert!(
            (shift - expected).abs() < 1.0,
            "The row moved by {shift} pixels. It needed {expected} pixels at {name}."
        );
    }
    Ok(())
}

fn check_selection(page: &Page<'_>, name: &str, initial_page_y: f64) -> Result<(), DriverError> {
    page.locator("#photo-title").expect().to_have_text(name)?;
    let thumbnail = page.locator(CURRENT_THUMBNAIL);
    thumbnail.expect().to_be_visible()?;
    page.locator(&format!("{CURRENT_THUMBNAIL} > .thumbnail-select"))
        .expect()
        .to_have_attribute("aria-label", &format!("Show {name}"))?;
    page.wait_for_decoded_image("#current-photo", Duration::from_secs(8))?;
    let row = page.locator(ROW).bounding_box()?;
    let bounds = thumbnail.bounding_box()?;
    println!("Selected {name}: row {row:?}, thumbnail {bounds:?}");
    assert!(
        within_horizontal_bounds(bounds, row),
        "The current thumbnail is clipped at {name}: {bounds:?}, row {row:?}"
    );
    assert_eq!(
        page.locator("#current-photo").attribute("src")?,
        page.locator(&format!("{CURRENT_THUMBNAIL} > img"))
            .attribute("src")?,
    );
    assert!((page.locator("body").bounding_box()?.y - initial_page_y).abs() < 1.0);
    Ok(())
}

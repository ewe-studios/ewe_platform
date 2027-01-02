//! Send consecutive trusted clicks without waiting for an intermediate frame.

use std::time::{Duration, Instant};

use foundation_browser::{web, Page};
use serde_json::json;

use super::{
    click_thumbnail_overlay, current_image_identity, open_gallery, startup::capture,
    wait_for_named_image, wait_for_server_order, wait_for_sync, with_gallery_runtime_page,
    DriverError, NamedImage,
};

pub(super) fn observe<const REMOTE: bool>() -> Result<(), DriverError> {
    let images = ["Coast", "Forest", "Dunes"].map(str::to_owned);
    with_gallery_runtime_page::<REMOTE, _>(
        "rapid-selection",
        &images,
        None,
        web::Runtime::Tools,
        |page, url, _| {
            open_gallery(page, url)?;
            wait_for_sync(page)?;
            wait_for_server_order(page, &images)?;
            wait_for_named_image(page, &NamedImage::server("Coast"))?;
            for (phase, clicks, expected) in [
                ("rapid-distinct", &["Forest", "Dunes"][..], "Dunes"),
                ("rapid-return", &["Coast", "Dunes"][..], "Dunes"),
                ("rapid-latest", &["Coast", "Dunes", "Forest"][..], "Forest"),
            ] {
                click_sequence(page, clicks, expected)?;
                capture::<REMOTE>(page, phase)?;
                open_gallery(page, url)?;
                wait_for_sync(page)?;
                verify_selection(page, expected)?;
            }
            Ok(())
        },
    )
}

fn click_sequence(page: &Page<'_>, clicks: &[&str], expected: &str) -> Result<(), DriverError> {
    let before = current_image_identity(page)?;
    let start = Instant::now();
    for (index, name) in clicks.iter().enumerate() {
        let target = if index == 1 { ".source-tag" } else { "img" };
        let thumbnail = format!(
            "#thumbnails .thumbnail:has(.thumbnail-select[aria-label={}])",
            json!(format!("Show {name}"))
        );
        let button = page.locator(&format!("{thumbnail} > .thumbnail-select"));
        let part = page.locator(&format!("{thumbnail} > {target}"));
        click_thumbnail_overlay(&button, &part, (0.5, 0.5))?;
    }
    let dispatch = start.elapsed();
    // A return to the old selection must observe the replacement, not the initial image.
    let timeout = Duration::from_secs(5);
    while current_image_identity(page)? == before {
        if start.elapsed() > timeout {
            return Err(format!("No image replacement after {clicks:?}").into());
        }
        page.wait_for_decoded_image("#current-photo", timeout)?;
    }
    page.wait_for_decoded_image(
        &format!("#current-photo[aria-label={}]", json!(expected)),
        timeout,
    )?;
    println!(
        "rapid clicks={clicks:?} dispatch={dispatch:?} decoded_visible={:?}",
        start.elapsed()
    );
    verify_selection(page, expected)
}

fn verify_selection(page: &Page<'_>, expected: &str) -> Result<(), DriverError> {
    wait_for_named_image(page, &NamedImage::server(expected))?;
    page.locator("#thumbnails .is-current")
        .expect()
        .to_have_count(1)?;
    let source = page
        .locator("#thumbnails .is-current img")
        .attribute("src")?
        .ok_or("The selected thumbnail has no image source")?;
    page.locator("#current-photo")
        .expect()
        .to_have_attribute("src", &source)?;
    if let Some(error) = page.locator("#application").attribute("data-error")? {
        return Err(format!("Rapid selection reported {error}").into());
    }
    Ok(())
}

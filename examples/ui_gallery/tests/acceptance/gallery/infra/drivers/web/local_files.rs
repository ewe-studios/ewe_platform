//! Change or delete a real browser file retained through its private handle.

use foundation_browser::Page;
use serde_json::json;
use ui_gallery::{surface::GalleryCommand, ImageId, ImageOrigin};

use crate::protocol::{LocalChangeObservation, NamedImage, SourceFrame};

use super::{
    choose_thumbnail, open_gallery, read_sources, sample_current_image, wait_for_import,
    wait_for_named_image, wait_for_sync, wait_for_thumbnails, with_gallery_page, DriverError,
    ARTWORK, SELECTED_THUMBNAIL,
};

const DIRECTORY: &str = "gallery-input";
const FIRST_PICTURE: &str = "/images/gallery-fixture-first.jpg";
const SECOND_PICTURE: &str = "/images/gallery-fixture-second.jpg";

pub(super) fn changed<const REMOTE: bool>(
    gallery: &str,
) -> Result<LocalChangeObservation, DriverError> {
    let server = ["Canyon", "River", "Lake", "Field", "Hill"].map(str::to_owned);
    with_gallery_page::<REMOTE, _>(gallery, &server, None, |page, url, source| {
        let url = handle_picker_url(url)?;
        open_gallery(page, url)?;
        wait_for_sync(page)?;
        source.provide_image(FIRST_PICTURE, ARTWORK[0]);
        source.provide_image(SECOND_PICTURE, ARTWORK[2]);
        write_file(page, "Dunes.jpg", FIRST_PICTURE)?;
        pick_handles(page, &["Dunes.jpg"])?;
        let dunes = NamedImage::local("Dunes");
        choose_thumbnail(page, &dunes)?;
        page.locator("#outgoing-slide").expect().to_be_hidden()?;
        let before = read_sources(page)?;
        let before_id = selection_id(page)?;
        let before_pixels = sample_current_image(page)?;

        choose_thumbnail(page, &NamedImage::server("Canyon"))?;
        write_file(page, "Dunes.jpg", SECOND_PICTURE)?;
        choose_thumbnail(page, &dunes)?;
        page.locator("#outgoing-slide").expect().to_be_hidden()?;
        Ok(LocalChangeObservation {
            before,
            after: read_sources(page)?,
            before_pixels,
            after_pixels: sample_current_image(page)?,
            same_thumbnail: selection_id(page)? == before_id,
        })
    })
}

pub(super) fn deleted<const REMOTE: bool>(gallery: &str) -> Result<[SourceFrame; 2], DriverError> {
    with_gallery_page::<REMOTE, _>(gallery, &["Coast".into()], None, |page, url, source| {
        let url = handle_picker_url(url)?;
        open_gallery(page, url)?;
        wait_for_sync(page)?;
        source.provide_image(FIRST_PICTURE, ARTWORK[0]);
        source.provide_image(SECOND_PICTURE, ARTWORK[1]);
        write_file(page, "Dunes.jpg", FIRST_PICTURE)?;
        write_file(page, "Cliff.jpg", SECOND_PICTURE)?;
        pick_handles(page, &["Dunes.jpg", "Cliff.jpg"])?;
        choose_thumbnail(page, &NamedImage::local("Dunes"))?;
        page.locator("#outgoing-slide").expect().to_be_hidden()?;
        let before = read_sources(page)?;

        let address = source.server().endpoint();
        page.goto(&format!("{address}/app/theme.css"))?;
        page.eval(&format!(
            "navigator.storage.getDirectory().then(root => root.getDirectoryHandle({})).then(dir => dir.removeEntry('Dunes.jpg'))",
            json!(DIRECTORY),
        ))?;
        open_gallery(page, url)?;
        wait_for_sync(page)?;
        wait_for_named_image(page, &NamedImage::local("Cliff"))?;
        Ok([before, read_sources(page)?])
    })
}

fn handle_picker_url(url: &str) -> Result<&str, DriverError> {
    url.strip_suffix("&picker=input")
        .ok_or_else(|| "The Gallery fixture address has no picker setting".into())
}

fn selection_id(page: &Page<'_>) -> Result<ImageId, DriverError> {
    let control = page.locator(SELECTED_THUMBNAIL);
    let value = control
        .attribute("value")?
        .ok_or("The selected thumbnail has no action")?;
    let GalleryCommand::Select(id) = serde_json::from_str(&value)? else {
        return Err("The selected thumbnail does not select its image".into());
    };
    Ok(id)
}

fn write_file(page: &Page<'_>, name: &str, source: &str) -> Result<(), DriverError> {
    page.eval(&format!(
        r"(async (directory, name, source) => {{
            const root = await navigator.storage.getDirectory();
            const fixture = await root.getDirectoryHandle(directory, {{ create: true }});
            const handle = await fixture.getFileHandle(name, {{ create: true }});
            const data = await fetch(source);
            if (!data.ok || !data.body) throw new Error('Cannot supply the fixture file');
            await data.body.pipeTo(await handle.createWritable());
        }})({}, {}, {})",
        json!(DIRECTORY),
        json!(name),
        json!(source),
    ))?;
    Ok(())
}

fn pick_handles(page: &Page<'_>, names: &[&str]) -> Result<(), DriverError> {
    page.eval(&format!(
        r"(async (directory, names) => {{
            const root = await navigator.storage.getDirectory();
            const fixture = await root.getDirectoryHandle(directory);
            const handles = await Promise.all(names.map(name => fixture.getFileHandle(name)));
            window.showOpenFilePicker = async () => handles;
        }})({}, {})",
        json!(DIRECTORY),
        json!(names),
    ))?;
    page.locator("#file").click()?;
    let command = page.locator("#add-images");
    command.expect().to_be_visible()?;
    command.click()?;
    wait_for_import(page)?;
    wait_for_thumbnails(page, ImageOrigin::Local, names.len())
}

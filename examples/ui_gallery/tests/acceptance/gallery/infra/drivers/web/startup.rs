//! Check browser startup, storage, private files, and animation captures.

use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use foundation_browser::{web::Runtime, Page};
use serde_json::{json, Value};
use ui_gallery::surface::GalleryCommand;

use super::{
    open_gallery, select_files, wait_for_sync, with_gallery_page, with_gallery_runtime_page,
    DriverError, GalleryFiles,
};

const ACTIVE_IMAGE: &str = "#current-photo";
const LOCAL_THUMBNAILS: &str = "#thumbnails .thumbnail.local";
const SELECTED_THUMBNAIL: &str = "#thumbnails .thumbnail.is-current .thumbnail-select";
const SLIDE: &str = "#stage .slide";
const CAPTURE_WIDTH: u32 = 1440;
const CAPTURE_HEIGHT: u32 = 960;

fn mode<const REMOTE: bool>() -> &'static str {
    if REMOTE {
        "remote"
    } else {
        "local"
    }
}

fn capture<const REMOTE: bool>(page: &Page<'_>, phase: &str) -> Result<(), DriverError> {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let file = format!("{phase}-{}.png", mode::<REMOTE>());
    page.screenshot(
        workspace
            .join(".gallery-acceptance.local/framework/browser")
            .join(file),
    )?;
    Ok(())
}

fn tools(page: &Page<'_>) -> Result<(), DriverError> {
    page.eval("Boolean(globalThis.FoundationUiObservation)")
        .map(|loaded| assert_eq!(loaded, true, "load browser inspection tools"))?;
    Ok(())
}

fn startup<const REMOTE: bool>() -> Result<(), DriverError> {
    with_gallery_page::<REMOTE, _>("startup", &[], None, |page, url, _| {
        page.set_viewport(CAPTURE_WIDTH, CAPTURE_HEIGHT)?;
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
    with_gallery_runtime_page::<REMOTE, _>(
        "production",
        &[],
        None,
        Runtime::Production,
        |page, url, _| {
            let recording = page.record_requests()?;
            open_gallery(page, url)?;
            wait_for_sync(page)?;
            page.locator("#application")
                .expect()
                .to_have_attribute("data-gallery-mode", mode::<REMOTE>())?;
            page.locator("#gallery.gallery-light")
                .expect()
                .to_be_visible()?;
            page.locator("#theme").click()?;
            page.locator("#gallery.gallery-dark")
                .expect()
                .to_be_visible()?;

            let requests = recording.finish()?;
            assert!(requests.iter().any(|request| {
                request.url.ends_with("/app/bundle.js") && request.method == "GET"
            }));
            assert!(requests
                .iter()
                .all(|request| !request.url.ends_with("/app/bundle.tools.js")));
            Ok(())
        },
    )
}

fn sqlite(page: &Page<'_>, request: &Value) -> Result<Value, DriverError> {
    let argument = json!(request.to_string());
    Ok(page.eval(&format!(
        "import('/app/platform.js').then(platform => platform.sqliteOperation({argument})).then(JSON.parse)"
    ))?)
}

fn sqlite_reopens_after_rollback<const REMOTE: bool>() -> Result<(), DriverError> {
    with_gallery_page::<REMOTE, _>("sqlite", &[], None, |page, url, _| {
        open_gallery(page, url)?;
        assert_eq!(page.eval("crossOriginIsolated")?, true);

        sqlite(
            page,
            &json!({
                "operation": "batch",
                "sql": "CREATE TABLE example (id INTEGER PRIMARY KEY, value TEXT)",
            }),
        )?;
        let value = json!({"kind": "text", "value": "private gallery"});
        let id = json!({"kind": "integer", "value": "9223372036854775806"});
        sqlite(
            page,
            &json!({
                "operation": "execute",
                "sql": "INSERT INTO example VALUES(?,?)",
                "params": [id, value],
            }),
        )?;
        let rollback = sqlite(
            page,
            &json!({
                "operation": "transaction",
                "statements": [
                    ["INSERT INTO example VALUES(?,?)", [{"kind": "integer", "value": "7"}, value]],
                    ["INSERT INTO example VALUES(?,?)", [id, value]],
                ],
            }),
        );
        let error = rollback.expect_err("duplicate key rejects the batch");
        assert!(
            matches!(
                error.downcast_ref(),
                Some(foundation_browser::BrowserError::Protocol { .. })
            ),
            "{error}"
        );

        open_gallery(page, url)?;
        let rows = sqlite(
            page,
            &json!({
                "operation": "query",
                "sql": "SELECT id, value FROM example",
                "params": [],
            }),
        )?;
        assert_eq!(rows, json!([[["id", id], ["value", value]]]));
        Ok(())
    })
}

fn captures_slide<const REMOTE: bool>() -> Result<(), DriverError> {
    let pictures = ["Coast".into(), "Forest".into()];
    with_gallery_page::<REMOTE, _>("slide", &pictures, None, |page, url, _| {
        page.set_viewport(CAPTURE_WIDTH, CAPTURE_HEIGHT)?;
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
    let image = json!(image);
    page.eval(&format!(
        r#"
        new Promise((resolve, reject) => {{
            const source = indexedDB.open("ewe-gallery-handles", 1);
            source.onerror = () => reject(source.error);
            source.onsuccess = () => {{
                const database = source.result;
                const write = database.transaction("files", "readwrite");
                const files = write.objectStore("files");
                const existing = files.getKey({image});
                existing.onsuccess = () => {{
                    if (existing.result === undefined) {{
                        reject(new Error("The fixture file is absent before deletion"));
                        write.abort();
                    }} else {{
                        files.delete({image});
                    }}
                }};
                write.oncomplete = () => {{ database.close(); resolve(); }};
                write.onabort = () => {{ database.close(); reject(write.error); }};
            }};
        }})
    "#
    ))?;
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
        page.set_viewport(CAPTURE_WIDTH, CAPTURE_HEIGHT)?;
        let recording = page.record_requests()?;
        open_gallery(page, url)?;
        wait_for_sync(page)?;
        let image = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../.workbenches/ewe_desktop_ui/stories/03-browse-image-gallery/design/forest.jpg")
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
    production_runtime_starts_and_handles_input,
    sqlite_reopens_after_rollback,
    captures_slide,
    recovers_missing_distant_image,
    reopens_private_file_without_upload,
);

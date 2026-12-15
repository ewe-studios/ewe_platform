//! Check the native catalog navigation used by the component specifications.

use super::{valtron, DesktopDriver, Example};

#[valtron::test]
async fn desktop_local_opens_catalog_details() {
    check_catalog_details::<false>().await;
}

#[valtron::test]
async fn desktop_signed_server_opens_catalog_details() {
    check_catalog_details::<true>().await;
}

async fn check_catalog_details<const SIGNED: bool>() {
    for (example, expected) in [
        (Example::Button, "Run a named action with a clear result."),
        (Example::Alert, "Dismiss a warning while keeping your work."),
    ] {
        let mut driver = DesktopDriver::new();
        driver.prepare::<SIGNED>().await.expect("Open the catalog");
        let detail = driver.open_example(example).await;
        assert_eq!(detail.elements["panel-description"].text, expected);
        driver.finish().await.expect("Close the catalog");
    }
}

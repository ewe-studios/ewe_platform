//! Check the native catalog navigation used by the component specifications.

use super::{DesktopDriver, Example, valtron};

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
        (
            Example::Button,
            "Displays a button or a component that looks like a button.",
        ),
        (
            Example::Alert,
            "Communicate important status changes without interrupting the user's workflow.",
        ),
    ] {
        let mut driver = DesktopDriver::new();
        driver.prepare::<SIGNED>().await.expect("Open the catalog");
        let detail = driver.open_example(example).await;
        assert_eq!(detail.elements["panel-description"].text, expected);
        driver.finish().await.expect("Close the catalog");
    }
}

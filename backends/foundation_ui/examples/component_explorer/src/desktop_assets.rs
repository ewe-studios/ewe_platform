//! Configure the desktop launcher and simulated host with the same local resources.

use std::{collections::BTreeMap, path::Path, sync::Arc};

use foundation_resources::BundledLaunchAssets;
use foundation_ui::stories::ExplorerMedia;
use foundation_ui_native::desktop::{GeneratedTheme, LaunchAssets};

/// Return the splash and exact image keys that Explorer shares with server views.
#[must_use]
pub fn launch_assets() -> LaunchAssets {
    let directory = Path::new(env!("OUT_DIR")).join("desktop-media");
    let mut paths: BTreeMap<String, Arc<Path>> = ExplorerMedia::directory()
        .list()
        .map(|name| {
            let path = directory.join(name);
            (format!("/explorer-media/{name}"), Arc::from(path.as_path()))
        })
        .collect();
    for name in ExplorerMedia::directory().list() {
        if let Some(stem) = name.strip_suffix(".svg") {
            let path = directory.join(name);
            paths.insert(stem.to_owned(), Arc::from(path.as_path()));
        }
    }
    let local_paths = paths.clone();
    LaunchAssets::new(
        BundledLaunchAssets {
            png: include_bytes!("../public/splash.png"),
            light: 0x00FA_FAFC,
            dark: 0x0009_090B,
        },
        "Component explorer",
    )
    .with_image_paths(move |key| local_paths.get(key).cloned())
    .with_server_image_paths(paths)
    .with_external_link(
        "bubble-documentation-link",
        "Bubble/documentation-link",
        "https://gpui-kit.com/",
    )
    .with_external_link(
        "description-list-repository-value",
        "DescriptionList/repository-value",
        "https://github.com/longbridge/gpui-kit",
    )
    .with_external_link(
        "menu-item-about",
        "Menu/item-about",
        "https://github.com/longbridge/gpui-kit",
    )
    .with_external_link(
        "menu-item-gpui-component",
        "Menu/item-gpui-component",
        "https://github.com/longbridge/gpui-kit",
    )
    .with_external_link("menu-item-zed", "Menu/item-zed", "https://zed.dev")
    .with_external_link(
        "menu-item-gpui-kit",
        "Menu/item-gpui-kit",
        "https://gpui-kit.com",
    )
    .with_external_link("menu-item-crates", "Menu/item-crates", "https://crates.io")
    .with_external_link(
        "menu-item-rust-docs",
        "Menu/item-rust-docs",
        "https://docs.rs",
    )
    .with_external_link("menu-item-docs-rs", "Menu/item-docs-rs", "https://docs.rs")
    .with_external_link("checkbox-terms-link", "terms", "https://github.com")
    .with_external_link(
        "hover-card-api-link",
        "HoverCard/api-link",
        "https://github.com/longbridge/gpui-kit",
    )
    .with_external_link(
        "notification-custom-link",
        "Notification/custom-link",
        "https://github.com/longbridge/gpui-kit",
    )
    .with_external_link(
        "marker-documentation-link",
        "Marker/documentation-link",
        "https://gpui-kit.com/",
    )
    .with_external_link(
        "empty-learn-more",
        "https://github.com/ewe-studios/ewe_platform",
        "https://github.com/ewe-studios/ewe_platform",
    )
    .with_external_link(
        "empty-read-docs",
        "https://github.com/ewe-studios/ewe_platform",
        "https://github.com/ewe-studios/ewe_platform",
    )
}

/// Return the Explorer native theme backed by the build-time compiled table.
///
/// # Errors
/// Returns an error string when theme initialization fails.
pub fn native_theme() -> Result<GeneratedTheme, String> {
    Ok(GeneratedTheme::from_static("", &[])
        .with_compiled_native_theme(foundation_ui::stories::explorer::EXPLORER_NATIVE_THEME))
}

#[cfg(all(
    feature = "desktop",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod desktop_image_tests;
mod latest_input;
mod media_route_tests;

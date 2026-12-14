//! Shared application identity and launch artwork.
pub const TITLE: &str = include_str!("../assets/title.txt");

/// Application artwork and colors for a desktop host.
#[cfg(all(
    feature = "desktop-launch",
    any(target_os = "macos", target_os = "windows", target_os = "linux")
))]
pub const DESKTOP_LAUNCH: foundation_resources::BundledLaunchAssets =
    foundation_resources::bundled_desktop_launch!();

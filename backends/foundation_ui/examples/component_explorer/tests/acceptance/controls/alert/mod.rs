//! Check alert messages and dismissal across hosts.

#[cfg(all(
    feature = "desktop-acceptance",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod desktop;
mod dsl;
#[cfg(all(
    feature = "desktop-acceptance",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod infra;
mod protocol;
mod spec;

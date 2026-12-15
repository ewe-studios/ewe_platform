//! Desktop checks for removing and restoring the tooltip button.
//! Seeing the tip first, dismissing it and checking keyboard focus remain open.
//! The desktop inspector cannot yet hover, report focus or advance the tooltip clock.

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

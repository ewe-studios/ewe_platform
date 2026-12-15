//! Change editable ratings and preserve locked ratings.
#[cfg(all(
    feature = "desktop-acceptance",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod desktop;
#[cfg(all(
    feature = "desktop-acceptance",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod infra {
    mod drivers {
        mod desktop;
    }
}
mod dsl;
mod protocol;
mod spec;

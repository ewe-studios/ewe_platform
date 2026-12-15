//! Select acceptance checks.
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
    pub(super) mod drivers {
        pub(super) mod desktop;
    }
}
mod dsl;
mod protocol;
mod spec;

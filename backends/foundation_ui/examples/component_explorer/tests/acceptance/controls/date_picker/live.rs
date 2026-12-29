//! Verify Date Picker behavior through live Web, Android, and iOS host drivers.

mod android;
mod dsl;
#[cfg(all(feature = "ios-acceptance", target_os = "macos"))]
mod ios;
mod protocol;
mod spec;
mod web;

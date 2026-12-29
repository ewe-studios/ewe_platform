//! Exercise the Dialog examples across live web, Android, and iOS hosts.

#[path = "android.rs"]
mod android;
#[path = "dsl.rs"]
mod dsl;
#[cfg(all(feature = "ios-acceptance", target_os = "macos"))]
#[path = "ios.rs"]
mod ios;
#[path = "protocol.rs"]
pub(crate) mod protocol;
#[path = "spec.rs"]
mod spec;
#[path = "web.rs"]
mod web;

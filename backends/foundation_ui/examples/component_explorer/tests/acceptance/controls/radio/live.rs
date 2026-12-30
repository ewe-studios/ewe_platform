//! Exercise the shared Radio and Radio Group examples on the live hosts.

#[cfg(feature = "android-acceptance")]
mod android;
#[path = "dsl.rs"]
mod dsl;
#[cfg(all(feature = "ios-acceptance", target_os = "macos"))]
mod ios;
#[path = "protocol.rs"]
mod protocol;
#[path = "spec.rs"]
mod spec;
#[path = "web.rs"]
mod web;

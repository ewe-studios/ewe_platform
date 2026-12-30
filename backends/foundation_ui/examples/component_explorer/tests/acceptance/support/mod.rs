//! Shared acceptance drivers for Component Explorer hosts.

#[cfg(feature = "server")]
pub(crate) mod android;
#[cfg(all(feature = "ios-acceptance", target_os = "macos"))]
pub(crate) mod ios;

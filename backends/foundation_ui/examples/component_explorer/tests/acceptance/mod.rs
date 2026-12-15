//! Exercise the explorer through live host drivers.

#[cfg(feature = "android-acceptance")]
mod android;
#[cfg(feature = "server")]
mod browser;
#[cfg(feature = "server")]
mod catalog;
#[cfg(feature = "server")]
mod collection;
#[cfg(feature = "server")]
mod focus_fixture;
#[cfg(feature = "server")]
mod order;
#[cfg(feature = "server")]
mod settings;
#[cfg(feature = "server")]
mod workspace;

#[cfg(feature = "overlap-acceptance")]
mod overlap;

#[cfg(feature = "overlap-acceptance")]
mod local_overlap;

#[cfg(feature = "overlap-acceptance")]
mod native_server_overlap;

#[cfg(feature = "server")]
mod interrupt;

#[cfg(feature = "server")]
mod message;

#[cfg(feature = "server")]
mod visuals;

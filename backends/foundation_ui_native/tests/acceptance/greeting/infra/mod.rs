//! Observe one greeting form through each approved rendering host.

pub(crate) mod drivers;
#[cfg(not(feature = "greeting-desktop-only"))]
pub(crate) mod shared;

//! Loopback server stub, media negotiation, and desktop observer integration tests.

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod desktop_observer;
mod media_route;
mod server_stub;

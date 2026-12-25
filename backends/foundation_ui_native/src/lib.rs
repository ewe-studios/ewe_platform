#![doc = include_str!("../README.md")]
uniffi::setup_scaffolding!();

#[cfg(all(
    feature = "android-device-host",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
pub mod android_device_host;

pub mod command;
mod core;
#[cfg(all(
    feature = "desktop",
    any(target_os = "macos", target_os = "windows", target_os = "linux")
))]
pub mod desktop;
pub mod graphics;
mod host;
#[cfg(all(feature = "test-infrastructure", not(target_family = "wasm")))]
pub mod infrastructure;
#[cfg(all(feature = "visual-inspect", not(target_family = "wasm")))]
pub mod inspect;
pub mod inspection_activation;
#[cfg(not(target_family = "wasm"))]
pub mod resources;
pub mod rpc;
#[cfg(feature = "storage")]
pub mod storage;
pub mod websocket;
pub use core::{CoreConfig, NativeCore, NativeCoreBuilder, NativePlatform};
pub use host::{
    action_sender, CoreError, EventInput, FrameListener, HostTransport, HostTransportProvider,
    NativeSender, ServiceError,
};
/// Keep the previous import path for shared test fixtures.
#[cfg(all(feature = "test-infrastructure", not(target_family = "wasm")))]
pub use infrastructure::testing as test_infrastructure;
pub use inspection_activation::{
    resolve_inspection_launch, ActivationError, InspectionLaunchState, INSPECTION_DRIVER_FLAG,
};

#[cfg(feature = "app")]
mod sink;
#[cfg(feature = "app")]
pub use sink::CoreSink;

#[cfg(feature = "tasks")]
pub mod tasks;

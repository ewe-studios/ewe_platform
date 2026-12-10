mod core_tests;

#[cfg(feature = "tasks")]
mod tasks;

#[cfg(feature = "tasks")]
mod release_tasks;
mod resource_tests;

#[cfg(feature = "tasks")]
mod android_screen_tests;

#[cfg(feature = "tasks")]
mod ios_simulator_tests;

#[cfg(feature = "tasks")]
mod android_library;
#[cfg(feature = "tasks")]
mod resource_build;
#[cfg(feature = "storage")]
mod storage;

#[cfg(all(feature = "test-infrastructure", not(target_family = "wasm")))]
mod server_stub_tests;

#[cfg(all(
    feature = "test-infrastructure",
    any(target_os = "linux", target_os = "macos")
))]
mod desktop_observer_tests;

#[cfg(all(
    feature = "hello-server",
    feature = "test-infrastructure",
    not(target_family = "wasm")
))]
#[path = "acceptance/hello/media_route_tests.rs"]
mod hello_media_route_tests;

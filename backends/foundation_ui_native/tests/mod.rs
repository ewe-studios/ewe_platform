mod core_tests;

#[cfg(feature = "tasks")]
mod tasks;

#[cfg(feature = "tasks")]
mod release_tasks;
mod resource_tests;

#[cfg(feature = "tasks")]
mod android_screen_tests;

#[cfg(feature = "tasks")]
mod android_library;
#[cfg(feature = "tasks")]
mod resource_build;
#[cfg(feature = "storage")]
mod storage;

#[cfg(feature = "hello-server")]
#[path = "acceptance/hello/infra/stubs/server_stub_tests.rs"]
mod server_stub_tests;

#[cfg(feature = "hello-server")]
#[path = "acceptance/hello/media_route_tests.rs"]
mod hello_media_route_tests;

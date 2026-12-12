//! Submit one greeting through each approved rendering host.
#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]

mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

mod protocol;
mod shared;

include!("greeting_tests.rs");
include!("greeting_other_hosts.rs");

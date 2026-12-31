//! Executable acceptance specifications for Story 11 (`foundation_durables::streams`).

pub(crate) mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

pub mod stream_auth;
pub mod streams_hosts;

//! Executable acceptance specifications for Story 7 (`foundation_promise`).

pub(crate) mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

pub mod ancestry;
pub mod http_json;
pub mod lifecycle;
pub mod retries_and_quarantine;
pub mod schedules;
pub mod transports;
pub mod workers;

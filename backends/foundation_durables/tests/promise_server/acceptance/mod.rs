//! Executable acceptance specifications for Story 7 (`foundation_durables`).

pub(crate) mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

pub mod action_routing_scope_and_auth;
pub mod ancestry;
pub mod cas_documents;
pub mod cron_calendars;
pub mod external_triggers_and_metrics;
pub mod hooks_and_event_streams;
pub mod http_json;
pub mod lifecycle;
pub mod retries_and_quarantine;
pub mod schedules;
pub mod transports;
pub mod workers;

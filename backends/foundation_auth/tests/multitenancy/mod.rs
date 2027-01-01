//! Multi-tenancy executable specifications and protocol drivers.

pub(crate) mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

pub mod http_routes;
pub mod protocol_drivers;
pub mod story_00_ownership;
pub mod story_02_accept_invitation;
pub mod story_02_company_access;
pub mod story_02_delegated_admin;
pub mod story_02_manage_members;
pub mod story_03_account_boundaries;
pub mod story_03_app_signin;
pub mod stubs;

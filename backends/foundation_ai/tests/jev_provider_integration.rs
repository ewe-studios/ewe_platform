//! Integration test target for `JevDecisionProvider`.

#![allow(clippy::disallowed_methods)]

pub mod infra {
    pub mod fixtures {
        pub mod jev_decision;
    }
}

pub mod integration {
    pub mod jev_provider_integration;
}

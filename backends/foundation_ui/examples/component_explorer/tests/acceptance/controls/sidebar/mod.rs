//! Exercise Sidebar routes and workspace controls on the simulated desktop.

pub(crate) mod desktop;
mod dsl;
pub(crate) mod protocol;
pub(crate) mod spec;

pub(crate) mod infra {
    pub(crate) mod drivers {
        pub(crate) mod desktop;
    }
}

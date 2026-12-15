//! Exercise the Switch examples through a shared specification.

mod desktop;
mod dsl;
mod protocol;
mod spec;

pub(crate) mod infra {
    pub(crate) mod drivers {
        pub(crate) mod desktop;
    }
}

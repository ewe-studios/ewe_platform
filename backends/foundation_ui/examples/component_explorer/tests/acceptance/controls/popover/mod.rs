//! Exercise the Popover examples on the simulated desktop.

mod desktop;
mod dsl;
mod protocol;
mod spec;

mod infra {
    pub(super) mod drivers {
        pub(in crate::popover) mod desktop;
    }
}

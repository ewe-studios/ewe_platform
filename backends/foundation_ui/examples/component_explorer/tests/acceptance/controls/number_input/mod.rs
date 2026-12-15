//! Exercise the Number Input examples on the simulated desktop.

mod desktop;
mod dsl;
mod protocol;
mod spec;

mod infra {
    pub(super) mod drivers {
        pub(in crate::number_input) mod desktop;
    }
}

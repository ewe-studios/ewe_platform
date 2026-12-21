//! Exercise the Date Picker examples on the simulated desktop.

mod desktop;
mod dsl;
mod protocol;
mod spec;

mod infra {
    pub(super) mod drivers {
        pub(in crate::date_picker) mod desktop;
    }
}

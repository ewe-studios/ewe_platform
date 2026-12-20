//! Exercise the `DataTable` examples on the simulated desktop.

mod desktop;
mod dsl;
mod protocol;
mod spec;

mod infra {
    pub(super) mod drivers {
        pub(in crate::datatable) mod desktop;
    }
}

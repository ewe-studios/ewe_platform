//! Executable acceptance specifications for Content-Addressable Storage (CAS).

pub(crate) mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

pub mod cas;

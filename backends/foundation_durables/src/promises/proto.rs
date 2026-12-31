//! Generated Protocol Buffers (Protobuf) wire types and `ConnectRPC` service definitions.

/// `ewe.promise.v1` wire messages and service traits.
#[allow(
    clippy::all,
    clippy::pedantic,
    missing_docs,
    unused_qualifications,
    rustdoc::all
)]
pub mod v1 {
    include!(concat!(env!("OUT_DIR"), "/ewe.promise.v1.mod.rs"));

    /// `PromiseService` trait, router registration, typed client, and procedure paths.
    pub mod promise_service {
        #[allow(unused_imports)]
        use super::*;
        include!(concat!(env!("OUT_DIR"), "/promise_service.rs"));
    }
}

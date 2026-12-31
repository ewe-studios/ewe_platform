//! Pure core infrastructure primitives shared by the Foundation crates.
//!
//! WHY: A primitive that more than one crate needs must have one definition.
//! Two copies drift, and a defect must then be fixed twice.
//!
//! WHAT: The `signer` module signs an Amazon Web Services (AWS) request with
//! Signature Version 4 (`SigV4`).
//!
//! The caller passes a request and timestamp to the signer. It receives the
//! `Authorization` header and the signed date.
//!
//! The optional manifest module validates service declarations. Its file
//! reader loads the manifest from a path that its caller supplies.

pub mod signer;

/// Shared runtime-neutral authorization traits and types.
#[cfg(feature = "authz")]
pub mod authorization;

/// Shared manifest parsing and service declarations.
#[cfg(feature = "manifest")]
pub mod manifest;

//! Pure core infrastructure primitives shared by the Foundation crates.
//!
//! WHY: A primitive that more than one crate needs must have one definition.
//! Two copies drift, and a defect must then be fixed twice.
//!
//! WHAT: The `sigv4` module signs an Amazon Web Services (AWS) request with
//! Signature Version 4 (SigV4).
//!
//! HOW: The crate is pure. It does no I/O, reads no clock and touches no
//! global. The caller passes the request and the timestamp, and receives the
//! `Authorization` header and the signed date.

// The `sigv4` module is added by the next step.

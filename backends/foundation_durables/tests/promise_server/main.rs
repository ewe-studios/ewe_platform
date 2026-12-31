// Tests construct simulated clocks and deterministic test signers on purpose.
#![allow(clippy::disallowed_methods)]
#![cfg(all(feature = "multi", feature = "testing"))]

//! Frozen strict spec-by-example acceptance tests for `foundation_durables`.

mod acceptance;
mod infra;

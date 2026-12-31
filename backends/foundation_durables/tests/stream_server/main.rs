// Tests construct simulated clocks and local temporary directories on purpose.
#![allow(clippy::disallowed_methods)]
#![cfg(all(feature = "multi", feature = "testing"))]

//! Frozen strict spec-by-example acceptance tests for `foundation_durables::streams`.

mod acceptance;
mod infra;

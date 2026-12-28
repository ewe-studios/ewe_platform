// Tests build simulated clocks, signers, and manual wakers on purpose.
#![allow(clippy::disallowed_methods)]
#![cfg(all(feature = "valtron", feature = "test-clock"))]

//! Executable acceptance specifications, unit tests, and integration guards
//! for durable promises and tasks.

mod acceptance;
mod infra;
mod integration;
mod units;

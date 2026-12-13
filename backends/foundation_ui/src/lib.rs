//! Share component rules across hosts. Enable `web` for browser controls.

#![no_std]
#![allow(clippy::module_name_repetitions)]

extern crate alloc;

pub mod shared;

#[cfg(feature = "web")]
pub mod web;

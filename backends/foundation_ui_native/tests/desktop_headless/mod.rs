//! Headless desktop test modules for `foundation_ui_native`.

#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]

#[allow(dead_code)]
#[path = "../support/mod.rs"]
mod support;

mod controls;
mod language;
mod pickers;
mod rendering;
mod visuals;

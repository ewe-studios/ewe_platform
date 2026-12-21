//! Check the Chart examples with the same scenarios in both delivery modes.

mod desktop;
mod dsl;
mod infra;
pub(crate) mod protocol;
mod spec;

pub(crate) mod geometry;
pub(crate) use dsl::GallerySteps;
pub(crate) use infra::drivers::desktop::{SimulatedChart, Viewport};

//! Desktop fixture and observation boundary for control specifications.

mod drivers;
mod fixtures;
mod navigation;

pub(crate) use drivers::desktop::{DesktopDriver, Example};
pub(crate) use fixtures::desktop::{LocalDesktopFixture, SignedDesktopFixture};
pub(crate) use foundation_ui::gpui::inspection::CheckboxState;
pub(crate) use foundation_ui_native::infrastructure::testing::desktop::{
    ElementRole, ElementSelector, WindowObservation, WindowRequest, WindowStep,
};

pub(crate) mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

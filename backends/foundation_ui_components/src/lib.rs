//! Keep the existing package and import paths for browser components.
//!
//! New applications use `foundation_ui::web` with the `web` feature.
//!
//! ```
//! use foundation_ui_components::separator::Orientation;
//! use foundation_ui_components::{separator, SeparatorConfig};
//!
//! let control = separator(SeparatorConfig { orientation: Orientation::Vertical, ..SeparatorConfig::default() });
//! assert!(control.attributes.iter().any(|(name, value)| {
//!     name.name() == Some("aria-orientation") && value.as_ref() == "vertical"
//! }));
//! ```

#![no_std]

pub use foundation_ui::{shared, web::*};

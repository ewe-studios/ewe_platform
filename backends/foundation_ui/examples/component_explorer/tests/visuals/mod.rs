//! Visual acceptance test suite for Component Explorer.
//!
//! Each component module keeps its approved reference images in a co-located
//! `references/` directory. Local capture runs write temporary files into
//! `.scans/`, which Git ignores.

mod alert;
mod alert_dialog;
mod button;
mod carousel;
mod checkbox;
mod color_picker;
mod combobox;
mod date_picker;
mod harness;
mod input;
mod menu;
mod radio;
mod select;
mod slider;
mod switch;
mod tabs;

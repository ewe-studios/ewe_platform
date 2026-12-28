//! Visual acceptance test suite for Component Explorer.
//!
//! Each component module keeps its approved reference images in a co-located
//! `references/` directory. Local capture runs write temporary files into
//! `.scans/`, which Git ignores.

mod alert;
mod carousel;
mod color_picker;
mod harness;

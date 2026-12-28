//! JavaScript Object Notation (JSON) file storage engine driver.

#[allow(
    clippy::module_inception,
    reason = "preserves the json_file module path for compatibility re-exports"
)]
pub mod json_file;

pub use json_file::*;

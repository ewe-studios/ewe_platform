#![allow(dead_code)]

mod error;
mod files;
mod package;

pub mod tinytemplate;

pub use error::BoxedError;
pub use files::*;
/// The template macro uses this version to create its environment.
pub use minijinja;
pub use package::*;

//! Generate and operate an Ewe user interface application.

pub mod cli;
mod local;
mod operations;
mod wizard;

pub(crate) use cli::New;
pub(crate) use foundation_ui_project::application::{Application, Host, Target};

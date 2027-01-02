//! The Ewe platform toolset library.

#![allow(clippy::pedantic)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::cast_possible_wrap)]
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::cast_sign_loss)]
#![allow(clippy::too_many_lines)]
#![allow(clippy::cognitive_complexity)]
#![allow(clippy::type_complexity)]

pub mod cli;
mod generate;
mod local;
mod models;
mod platform_tasks;
mod tcp_capture;

pub(crate) type BoxedError = Box<dyn std::error::Error + Send + Sync + 'static>;

//! The slave process tests. Each test starts the real slave as a normal
//! process on a Unix socket and calls it with the generated client.

mod container;
#[cfg(feature = "control")]
mod control;
mod exec;
mod files;
mod info;
mod input;
mod lifecycle;
mod network;
#[cfg(feature = "slave-cli")]
mod release;
mod root;
pub(crate) mod support;
mod unpack;

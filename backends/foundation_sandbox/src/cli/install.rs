//! Arguments for the native sandbox installer.

use clap::{Args, ValueEnum};

use crate::cli::sandbox::ConnectArgs;

/// The driver to install on this host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum InstallDriver {
    /// Firecracker on Linux.
    Firecracker,
    /// Libkrun on Apple silicon or Linux.
    #[value(alias = "libkrun")]
    Krun,
}

/// Install and check the tools on the execution host.
#[derive(Debug, Args)]
pub struct InstallArgs {
    /// The local driver. The default depends on the host.
    #[arg(long, value_enum, conflicts_with = "connect")]
    pub driver: Option<InstallDriver>,
    /// Check the installed tools and the execution host.
    #[arg(long)]
    pub check: bool,
    /// Include build tools for the x86-64 Firecracker example.
    #[arg(long, conflicts_with = "connect")]
    pub demo: bool,
    /// Connect to a sandbox service and check its host.
    #[command(flatten)]
    pub remote: ConnectArgs,
}

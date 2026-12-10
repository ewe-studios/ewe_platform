//! Run the native sandbox address reporter from its manifest.

use std::process::ExitCode;

use clap::Parser;
use foundation_sandbox::cli::address_reporter::{run, ReporterArgs};

#[derive(Parser)]
#[command(
    name = "sandbox-address-reporter",
    about = "Report a changing public address"
)]
struct Args {
    #[command(flatten)]
    reporter: ReporterArgs,
}

fn main() -> ExitCode {
    run(Args::parse().reporter)
}

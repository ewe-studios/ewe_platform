//! Native command-line binary for `foundation-secrets`.

use std::io::Write as _;
use std::process::ExitCode;

use clap::Parser as _;
use foundation_context::Ctx;
use foundation_core::valtron::block_on_future_scoped;
use foundation_secrets::cli::{execute_cli, Cli, CliConfig};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let ctx = match Ctx::try_host() {
        Ok(ctx) => ctx,
        Err(err) => {
            let _ = writeln!(
                std::io::stderr(),
                "error: host context initialization failed: {err}"
            );
            return ExitCode::from(1);
        }
    };

    let mut stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    let mut stderr = std::io::stderr();
    let config = CliConfig::default();

    match block_on_future_scoped(execute_cli(
        cli,
        &ctx,
        &config,
        &mut stdin,
        &mut stdout,
        &mut stderr,
    )) {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            let _ = writeln!(stderr, "error: {err}");
            ExitCode::from(1)
        }
    }
}

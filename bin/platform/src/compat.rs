//! Compatibility Command Line Interface (CLI) entry point for `ewe_platform`.

fn main() -> std::process::ExitCode {
    ewe_platform::cli::run_main_for(env!("CARGO_BIN_NAME"))
}

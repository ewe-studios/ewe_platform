//! Start the `ewe_sandbox_address_reporter` command-line process.

fn main() -> std::process::ExitCode {
    foundation_sandbox::cli::address_reporter::run_main()
}

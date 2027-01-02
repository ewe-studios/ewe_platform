//! Start the standalone Linux guest service executable.

#[cfg(target_os = "linux")]
fn main() {
    std::process::exit(foundation_sandbox::cli::slave::run_standalone());
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("ewe_sandbox_slave requires a Linux guest");
    std::process::exit(1);
}

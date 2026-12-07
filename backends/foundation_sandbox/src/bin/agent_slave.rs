//! The `agent-slave` program (feature 06).
//!
//! This build uses only the `slave` and `cli` features, so it links no TLS
//! library and no Docker client and builds as a static musl program (decision
//! D11). The slave blocks `SIGCHLD` as its first act, before any thread starts.

#[cfg(target_os = "linux")]
fn main() {
    use clap::Parser as _;
    use foundation_sandbox::cli::slave::{run_process, unpack_child, SlaveCli};

    let arguments: Vec<_> = std::env::args_os().take(4).collect();
    let code = unpack_child(&arguments).unwrap_or_else(|| run_process(SlaveCli::parse()));
    std::process::exit(code);
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("agent-slave: the slave needs Linux");
    std::process::exit(1);
}

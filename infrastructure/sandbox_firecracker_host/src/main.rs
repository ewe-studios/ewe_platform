//! Start the Linux operator with the linked Firecracker and libkrun runtimes.

#[cfg(not(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64"))))]
compile_error!("linked Firecracker supports Linux x86-64 and Arm64");

#[cfg(target_os = "linux")]
fn main() {
    use foundation_sandbox::native::firecracker::linked::MonitorEntry;

    std::process::exit(foundation_sandbox::cli::entry::run_linked(MonitorEntry {
        version: firecracker::LINKED_VERSION,
        has_filters: firecracker::linked_seccomp_ready,
        start: firecracker::linked_main,
    }));
}

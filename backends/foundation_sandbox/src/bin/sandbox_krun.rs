//! Compatibility name for the libkrun process runner.

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn main() {
    std::process::exit(foundation_sandbox::native::libkrun::runner::legacy(
        std::env::args().skip(1).collect(),
    ));
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn main() {
    eprintln!("sandbox-krun: libkrun runs on Linux and macOS only");
    std::process::exit(71);
}

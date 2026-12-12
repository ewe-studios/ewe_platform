//! Register the Hello launch assets and prepared fixture inputs.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(feature = "desktop-hello")]
    if matches!(
        std::env::var("CARGO_CFG_TARGET_OS").as_deref(),
        Ok("macos" | "windows" | "linux")
    ) {
        foundation_resources::build::DesktopLaunch::from_cargo("tests/acceptance/hello/app/public")
            .build()
            .expect("stage the Hello desktop launch assets");
    }
    #[cfg(feature = "desktop-test")]
    register_hello_workspace().expect("locate the Hello fixture workspace");
}

#[cfg(feature = "desktop-test")]
fn register_hello_workspace() -> Result<(), Box<dyn std::error::Error>> {
    use std::{env, path::Path, process::Command};

    let cargo = env::var_os("CARGO").ok_or("Cargo did not supply its executable path")?;
    let output = Command::new(cargo)
        .args(["locate-project", "--workspace", "--message-format", "plain"])
        .output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned().into());
    }
    let manifest = String::from_utf8(output.stdout)?;
    let workspace = Path::new(manifest.trim())
        .parent()
        .ok_or("Cargo did not return a workspace manifest path")?;
    println!("cargo:rerun-if-changed={}", manifest.trim());
    println!(
        "cargo:rustc-env=EWE_HELLO_WORKSPACE={}",
        workspace.display()
    );
    println!(
        "cargo:rustc-env=EWE_GREETING_WORKSPACE={}",
        workspace.display()
    );
    Ok(())
}

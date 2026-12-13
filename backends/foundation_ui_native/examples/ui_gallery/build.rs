//! Provide the workspace and design paths for the Gallery host and tests.

use std::{env, path::Path, process::Command};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=EWE_GALLERY_DESIGN_DIR");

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
    let design = env::var_os("EWE_GALLERY_DESIGN_DIR").map_or_else(
        || workspace.join(".workbenches/ewe_desktop_ui/stories/03-browse-image-gallery/design"),
        |path| workspace.join(path),
    );

    println!("cargo:rerun-if-changed={}", manifest.trim());
    println!(
        "cargo:rustc-env=EWE_GALLERY_WORKSPACE_DIR={}",
        workspace.display()
    );
    println!(
        "cargo:rustc-env=EWE_GALLERY_DESIGN_DIR={}",
        design.display()
    );
    Ok(())
}

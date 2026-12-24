//! Generate browser runtime scripts for a Cargo consumer.
pub use crate::binding_build::bindings;
use crate::runtime_build::{generate, stage_tooling, MINIFIED, READABLE, TOOLING_ENTRY, TOOLS};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    prelude::rust_2021::*,
};

pub use crate::runtime_build::tooling_sources as application_tool_sources;

/// Version shared by Cargo and the public JavaScript package.
pub const RUNTIME_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Build the classic browser runtime and its optional tooling script in the calling package's Cargo output directory.
///
/// # Errors
/// Returns a missing output directory, source, or bundling error.
pub fn generate_from_cargo() -> io::Result<()> {
    let output =
        std::env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("Cargo did not set OUT_DIR"))?;
    let runtime = Path::new(foundation_wasm_jsruntime::RUNTIMES_DIR);
    // Registry packages have versioned directory names. Resolve the cross-package
    // import through the same directory layout that the source entry declares.
    let layout = tempfile::tempdir_in(&output)?;
    let inputs = layout.path().join("foundation_wasm_jsruntime/runtimes");
    let core = layout.path().join("foundation_wasm/runtime");
    fs::create_dir_all(&inputs)?;
    fs::create_dir_all(&core)?;
    fs::write(
        core.join("foundation-wasm.js"),
        foundation_wasm_jsruntime::FOUNDATION_WASM_JS,
    )?;
    copy_runtime(runtime, &inputs)?;
    let inputs = inputs.canonicalize()?;
    for input in generate(&inputs, Path::new(&output), false)? {
        if let Ok(relative) = input.strip_prefix(&inputs) {
            if let Ok(file) = relative.strip_prefix("inspection") {
                if let Some(source) = runtime
                    .parent()
                    .and_then(Path::parent)
                    .map(|backends| backends.join("foundation_inspect/js").join(file))
                    .filter(|path| path.is_file())
                {
                    std::println!("cargo:rerun-if-changed={}", source.display());
                }
                continue;
            }
            std::println!(
                "cargo:rerun-if-changed={}",
                runtime.join(relative).display()
            );
        }
    }
    Ok(())
}

fn copy_runtime(runtime: &Path, destination: &Path) -> io::Result<()> {
    for entry in fs::read_dir(runtime)? {
        let entry = entry?;
        let name = entry.file_name();
        if entry.path().extension().is_some_and(|ext| ext == "js")
            && [READABLE, MINIFIED, TOOLS, "bundle.js"]
                .iter()
                .all(|skip| name != *skip)
        {
            fs::copy(entry.path(), destination.join(&name))?;
        }
    }
    let output = destination.join("inspection");
    fs::create_dir_all(&output)?;
    for &(name, contents) in foundation_wasm_jsruntime::INSPECTION_TOOL_MODULES {
        if name.starts_with("inspection/") {
            fs::write(destination.join(name), contents)?;
        }
    }
    Ok(())
}

/// Prepare framework modules as private inputs for an application script.
///
/// # Errors
/// Returns an error if a runtime source cannot be read or copied.
pub fn application_sources(destination: &Path) -> io::Result<()> {
    let runtime = Path::new(foundation_wasm_jsruntime::RUNTIMES_DIR);
    fs::create_dir_all(destination)?;
    copy_runtime(runtime, destination)?;
    fs::write(
        destination.join("foundation-wasm.js"),
        foundation_wasm_jsruntime::FOUNDATION_WASM_JS,
    )?;
    std::println!("cargo:rerun-if-changed={}", runtime.display());
    Ok(())
}

/// Stage a browser entry that loads the application's entry and the shared tools.
/// The application entry must be a file in `destination`.
///
/// # Errors
/// Returns an error for an invalid entry path or a failed staging write.
pub fn application_tools(entry: &Path, destination: &Path) -> io::Result<PathBuf> {
    let name = entry
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .filter(|_| entry.parent() == Some(destination))
        .ok_or_else(|| {
            io::Error::other("Expected an application script in the staging directory")
        })?;
    let application = serde_json::to_string(&format!("./{name}"))?;
    let tooling = destination.join("ewe-tooling");
    fs::create_dir(&tooling)?;
    stage_tooling(&tooling)?;
    let output = destination.join("ewe-tools-entry.js");
    let mut wrapper = fs::File::create_new(&output)?;
    writeln!(wrapper, "import {application};")?;
    writeln!(wrapper, "import \"./ewe-tooling/{TOOLING_ENTRY}\";")?;
    Ok(output)
}

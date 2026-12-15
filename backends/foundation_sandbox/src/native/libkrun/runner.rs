//! Load the libkrun library and run one guest process.

use std::path::{Path, PathBuf};

use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::OpenMode;

use super::ffi;
use crate::shared::krun_config::KrunRunnerConfig;

const EXIT_USAGE: i32 = 64;
const EXIT_CALL_FAILED: i32 = 70;
const EXIT_LIBRARY: i32 = 71;

fn report(result: Result<i32, (i32, String)>) -> i32 {
    match result {
        Ok(code) => code,
        Err((code, message)) => {
            eprintln!("agent_sandbox krun: {message}");
            code
        }
    }
}

/// Report the configured library and its supported CPU count.
#[must_use]
pub fn probe_library(library: Option<&Path>, firmware: Option<&Path>) -> i32 {
    probe_library_with_dependencies(library, firmware, &[])
}

/// Probe libkrun after opening its private dependencies by absolute path.
///
/// # Errors
/// Returns the runner's documented exit code and diagnostic when loading or
/// probing fails.
#[must_use]
pub fn probe_library_with_dependencies(
    library: Option<&Path>,
    firmware: Option<&Path>,
    dependencies: &[PathBuf],
) -> i32 {
    report(probe(library, firmware, dependencies))
}

fn load_runtime(
    library: Option<&Path>,
    firmware: Option<&Path>,
    dependencies: &[PathBuf],
    with_disks: bool,
) -> Result<ffi::KrunLibrary, ffi::LoadError> {
    match firmware {
        Some(firmware) => ffi::KrunLibrary::load_private_with_dependencies(
            firmware,
            library,
            dependencies,
            with_disks,
        ),
        None if !dependencies.is_empty() => Err(ffi::LoadError::Dependency {
            path: dependencies[0].clone(),
            message: "private dependencies require a verified firmware path".into(),
        }),
        None => ffi::KrunLibrary::load(library, with_disks),
    }
}

fn probe(
    library: Option<&Path>,
    firmware: Option<&Path>,
    dependencies: &[PathBuf],
) -> Result<i32, (i32, String)> {
    let loaded = load_runtime(library, firmware, dependencies, false)
        .map_err(|error| (EXIT_LIBRARY, error.to_string()))?;
    let answer = loaded
        .probe()
        .map_err(|error| (EXIT_LIBRARY, error.to_string()))?;
    let line = serde_json::to_string(&answer).map_err(|error| {
        (
            EXIT_CALL_FAILED,
            format!("encode the probe answer: {error}"),
        )
    })?;
    println!("{line}");
    Ok(0)
}

/// The files and library that one native guest launch needs.
pub struct PreparedGuest {
    config: KrunRunnerConfig,
    loaded: ffi::KrunLibrary,
    slave_data: Vec<u8>,
}

impl PreparedGuest {
    /// Start the guest on the runner's process thread. It returns when the guest stops.
    #[must_use]
    pub fn run(self) -> i32 {
        report(
            self.loaded
                .run(&self.config, self.slave_data)
                .map_err(|error| (EXIT_CALL_FAILED, error.to_string())),
        )
    }
}

/// Open the runner configuration and slave executable through the host filesystem.
/// # Errors
/// Returns the runner exit code and diagnostic if an input or the library is unavailable.
pub async fn prepare(files: &NativeFs, path: &Path) -> Result<PreparedGuest, (i32, String)> {
    let config = files
        .open_path_async(path.to_path_buf(), OpenMode::Read)
        .await
        .map_err(|error| {
            (
                EXIT_USAGE,
                format!("cannot read {}: {error}", path.display()),
            )
        })?;
    let config: KrunRunnerConfig = config
        .read_with_async(|reader| {
            serde_json::from_reader(std::io::BufReader::new(reader)).map_err(std::io::Error::other)
        })
        .await
        .map_err(|error| {
            (
                EXIT_USAGE,
                format!("bad JSON in {}: {error}", path.display()),
            )
        })?;
    let loaded = load_runtime(
        config.libkrun_path.as_deref(),
        config.firmware_path.as_deref(),
        &config.libkrun_dependencies,
        !config.disks.is_empty(),
    )
    .map_err(|error| (EXIT_LIBRARY, error.to_string()))?;
    let input = files
        .open_path_async(config.slave_path.clone(), OpenMode::Read)
        .await
        .map_err(|error| slave_error(&config, error))?;
    // The native interface retains a contiguous byte slice until the guest stops.
    let slave_data = input
        .read_with_async(|source| {
            let mut bytes = Vec::new();
            source.read_to_end(&mut bytes)?;
            Ok(bytes)
        })
        .await
        .map_err(|error| slave_error(&config, error))?;
    Ok(PreparedGuest {
        config,
        loaded,
        slave_data,
    })
}

fn slave_error(config: &KrunRunnerConfig, error: impl std::fmt::Display) -> (i32, String) {
    (
        EXIT_CALL_FAILED,
        format!(
            "cannot read the slave program {}: {error}",
            config.slave_path.display()
        ),
    )
}

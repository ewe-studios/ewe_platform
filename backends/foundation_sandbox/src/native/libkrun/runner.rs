//! Load the libkrun library and run one guest process.

use std::path::Path;

use super::ffi;
use crate::shared::krun_config::KrunRunnerConfig;

const EXIT_USAGE: i32 = 64;
const EXIT_CALL_FAILED: i32 = 70;
const EXIT_LIBRARY: i32 = 71;

fn report(result: Result<i32, (i32, String)>) -> i32 {
    match result {
        Ok(code) => code,
        Err((code, message)) => {
            eprintln!("sandbox-krun: {message}");
            code
        }
    }
}

/// Probe the configured library or launch the guest with the given configuration.
#[must_use]
pub fn run(path: Option<&Path>, library: Option<&Path>) -> i32 {
    report(match path {
        Some(path) => launch(path),
        None => probe(library),
    })
}

fn probe(library: Option<&Path>) -> Result<i32, (i32, String)> {
    let loaded = ffi::KrunLibrary::load(library, false)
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

fn launch(path: &Path) -> Result<i32, (i32, String)> {
    let bytes = std::fs::read(path).map_err(|error| {
        (
            EXIT_USAGE,
            format!("cannot read {}: {error}", path.display()),
        )
    })?;
    let config: KrunRunnerConfig = serde_json::from_slice(&bytes).map_err(|error| {
        (
            EXIT_USAGE,
            format!("bad JSON in {}: {error}", path.display()),
        )
    })?;
    let loaded = ffi::KrunLibrary::load(config.libkrun_path.as_deref(), !config.disks.is_empty())
        .map_err(|error| (EXIT_LIBRARY, error.to_string()))?;
    loaded
        .run(&config)
        .map_err(|error| (EXIT_CALL_FAILED, error.to_string()))
}

/// Run the standalone runner with its existing command-line syntax.
#[must_use]
pub fn legacy(args: Vec<String>) -> i32 {
    const USAGE: &str = "usage: sandbox-krun <krun.json> | --probe [--libkrun <path>]";
    match args.as_slice() {
        [flag] if flag == "--probe" => run(None, None),
        [probe, flag, path] if probe == "--probe" && flag == "--libkrun" => {
            run(None, Some(Path::new(path)))
        }
        [path] if !path.starts_with("--") => run(Some(Path::new(path)), None),
        _ => report(Err((EXIT_USAGE, USAGE.to_string()))),
    }
}

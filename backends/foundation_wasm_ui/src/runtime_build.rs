//! Build the application and optional tooling scripts used by the browser host.
use std::prelude::rust_2021::*;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub const READABLE: &str = "foundation-ui-runtime.js";
pub const MINIFIED: &str = "foundation-ui-runtime.min.js";
pub const PRODUCTION: &str = "bundle.js";
pub const TOOLS: &str = "bundle.tools.js";
pub const TOOLS_ENTRY: &str = "tools-entry.js";
pub const STATS_MODULE: &str = "foundation-ui-stats.js";

pub fn bundle_tools(
    runtime: &Path,
) -> io::Result<foundation_codegen::javascript::JavaScriptBundle> {
    bundle(&runtime.join(TOOLS_ENTRY))
}

fn bundle(entry: &Path) -> io::Result<foundation_codegen::javascript::JavaScriptBundle> {
    foundation_codegen::javascript::bundle(entry).map_err(|e| io::Error::other(format!("{e:#}")))
}

/// Generate the browser scripts or compare them with the destination files.
pub fn generate(runtime: &Path, output: &Path, check: bool) -> io::Result<Vec<PathBuf>> {
    let application = bundle(&runtime.join("runtime-entry.js"))?;
    let tools = bundle_tools(runtime)?;
    let stats = fs::read(runtime.join(STATS_MODULE))?;
    if !check {
        fs::create_dir_all(output)?;
    }
    write_script(output, PRODUCTION, &application.readable, check)?;
    write_script(output, READABLE, &application.readable, check)?;
    write_script(output, MINIFIED, &application.minified, check)?;

    write_script(output, TOOLS, &tools.readable, check)?;
    write_script(output, STATS_MODULE, &stats, check)?;
    let mut inputs = application.inputs;
    inputs.extend(tools.inputs);
    inputs.sort_unstable();
    inputs.dedup();
    Ok(inputs)
}

fn write_script(output: &Path, name: &str, contents: &[u8], check: bool) -> io::Result<()> {
    let target = output.join(name);
    match fs::read(&target) {
        Ok(existing) if existing == contents => Ok(()),
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ if check => Err(io::Error::other(format!(
            "Generated file differs: {}",
            target.display()
        ))),
        _ => fs::write(target, contents),
    }
}

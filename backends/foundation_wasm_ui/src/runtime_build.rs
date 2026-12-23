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
pub const TOOLING_ENTRY: &str = "tooling-entry.js";
pub const STATS_MODULE: &str = "foundation-ui-stats.js";

/// The source files that an application adds to its development bundle.
pub fn tooling_sources() -> impl Iterator<Item = (&'static str, &'static str)> {
    use foundation_wasm_jsruntime as js;

    [
        (TOOLING_ENTRY, js::TOOLING_ENTRY_JS),
        (STATS_MODULE, js::FOUNDATION_UI_OBSERVATION_JS),
        ("primal-test.js", js::PRIMAL_TEST_JS),
    ]
    .into_iter()
    .chain(js::INSPECTION_TOOL_MODULES.iter().copied())
}

pub fn stage_tooling(destination: &Path) -> io::Result<()> {
    fs::create_dir_all(destination.join("inspection"))?;
    for (name, contents) in tooling_sources() {
        fs::write(destination.join(name), contents)?;
    }
    Ok(())
}

pub fn bundle_tools(
    runtime: &Path,
) -> io::Result<foundation_codegen::javascript::JavaScriptBundle> {
    if !runtime.join("foundation-inspect-tools.js").is_file() || runtime.join("inspection").is_dir()
    {
        return bundle(&runtime.join(TOOLS_ENTRY));
    }

    // Stage the embedded inspection modules in a temporary directory so bundling
    // never writes duplicate inspection files into the repository.
    let staging = tempfile::tempdir()?;
    let staged_runtime = staging.path().join("foundation_wasm_jsruntime/runtimes");
    fs::create_dir_all(staged_runtime.join("inspection"))?;
    for entry in fs::read_dir(runtime)? {
        let entry = entry?;
        let name = entry.file_name();
        if entry.path().extension().is_some_and(|ext| ext == "js")
            && [READABLE, MINIFIED, TOOLS, PRODUCTION]
                .iter()
                .all(|skip| name != *skip)
        {
            fs::copy(entry.path(), staged_runtime.join(&name))?;
        }
    }
    for &(name, contents) in foundation_wasm_jsruntime::INSPECTION_TOOL_MODULES {
        if name.starts_with("inspection/") {
            fs::write(staged_runtime.join(name), contents)?;
        }
    }
    let runtime_canon = runtime.canonicalize()?;
    let backends = runtime_canon.parent().and_then(Path::parent);
    if let Some(core_source) = backends
        .map(|dir| dir.join("foundation_wasm/runtime/foundation-wasm.js"))
        .filter(|path| path.is_file())
    {
        let staged_core = staging.path().join("foundation_wasm/runtime");
        fs::create_dir_all(&staged_core)?;
        fs::copy(core_source, staged_core.join("foundation-wasm.js"))?;
    }

    let mut bundled = bundle(&staged_runtime.join(TOOLS_ENTRY))?;
    let staged_runtime_canon = staged_runtime.canonicalize()?;
    let staged_root_canon = staging.path().canonicalize()?;
    bundled.inputs = bundled
        .inputs
        .into_iter()
        .map(|input| {
            if let Ok(relative) = input.strip_prefix(&staged_runtime_canon) {
                if let Ok(file) = relative.strip_prefix("inspection") {
                    if let Some(source) = backends
                        .map(|dir| dir.join("foundation_inspect/js").join(file))
                        .filter(|path| path.is_file())
                    {
                        return source;
                    }
                }
                return runtime_canon.join(relative);
            }
            if let Ok(relative) = input.strip_prefix(&staged_root_canon) {
                if let Some(source) = backends
                    .map(|dir| dir.join(relative))
                    .filter(|path| path.is_file())
                {
                    return source;
                }
            }
            input
        })
        .collect();
    Ok(bundled)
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

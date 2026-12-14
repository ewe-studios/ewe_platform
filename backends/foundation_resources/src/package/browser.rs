//! Produce browser artifacts before committing an application's staged resource tree.
use super::{BrowserPackage, WorkspaceCompanion};
use crate::build::Staged;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    collections::BTreeSet,
    env,
    ffi::OsStr,
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const RECEIPT: &str = "EWE_BROWSER_RECEIPT";
const PRODUCTION_BUNDLE: &str = "bundle.js";
const TOOLS_BUNDLE: &str = "bundle.tools.js";

fn selected_bundle(compact: bool) -> &'static str {
    if compact {
        PRODUCTION_BUNDLE
    } else {
        TOOLS_BUNDLE
    }
}

#[derive(Serialize, Deserialize)]
struct Receipt {
    package: PathBuf,
    compact: bool,
    options: [u8; 32],
    tools: Vec<String>,
    inputs: Vec<(PathBuf, [u8; 32])>,
    outputs: Vec<ArtifactRecord>,
    bindings: Vec<ArtifactRecord>,
}

fn digest(path: &Path) -> io::Result<[u8; 32]> {
    let mut hash = Sha256::new();
    if path.is_dir() {
        let mut entries = fs::read_dir(path)?
            .map(|entry| entry.map(|entry| entry.file_name()))
            .collect::<io::Result<Vec<_>>>()?;
        entries.sort();
        for entry in entries {
            hash.update(entry.as_encoded_bytes());
            hash.update([0]);
        }
    } else {
        let mut reader = BufReader::new(fs::File::open(path)?);
        loop {
            let chunk = reader.fill_buf()?;
            if chunk.is_empty() {
                break;
            }
            hash.update(chunk);
            let length = chunk.len();
            reader.consume(length);
        }
    }
    Ok(hash.finalize().into())
}

fn config_digest(config: &BrowserPackage<'_>) -> io::Result<[u8; 32]> {
    let bytes = serde_json::to_vec(&(
        config.entry,
        config.feature,
        config.module_path,
        config.connect,
        config.resources,
        &config.companions,
        config.npm_lock,
        config.page,
        config.asset_directory,
        config.service_base,
        [PRODUCTION_BUNDLE, TOOLS_BUNDLE],
    ))?;
    let mut hash = Sha256::new();
    hash.update(bytes);
    if config.binding_output.is_some() || !config.workspace_companions.is_empty() {
        hash.update(serde_json::to_vec(&(
            config.binding_output,
            &config.workspace_companions,
        ))?);
    }
    for (name, contents) in foundation_wasm_ui::build_hook::application_tool_sources() {
        hash.update(name);
        hash.update([0]);
        hash.update(contents);
        hash.update([0]);
    }
    Ok(hash.finalize().into())
}

fn version(tool: &Path) -> io::Result<String> {
    let output = Command::new(tool).arg("--version").output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "Cannot get the version of {}",
            tool.display()
        )));
    }
    String::from_utf8(output.stdout).map_err(io::Error::other)
}

fn bindgen() -> PathBuf {
    env::var_os("WASM_BINDGEN").map_or_else(|| PathBuf::from("wasm-bindgen"), PathBuf::from)
}

fn receipt_lock(receipt: &Path) -> io::Result<fs::File> {
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(receipt.with_extension("lock"))?;
    lock.lock()?;
    Ok(lock)
}

pub(super) fn build(
    options: &BrowserPackage<'_>,
    stage: impl FnOnce(&[(String, PathBuf)]) -> io::Result<Staged>,
) -> io::Result<Staged> {
    println!("cargo:rerun-if-env-changed={RECEIPT}");
    println!("cargo:rerun-if-env-changed=WASM_BINDGEN");
    let package = required("CARGO_MANIFEST_DIR")?.canonicalize()?;
    let output = required("OUT_DIR")?;
    let compact = env::var("PROFILE").map_err(io::Error::other)? == "release";
    let receipt =
        env::var_os(RECEIPT).map_or_else(|| receipt_path(&package, compact), PathBuf::from);
    println!("cargo:rerun-if-changed={}", receipt.display());
    let invalid = |reason: &str| {
        io::Error::other(format!(
            "{reason}. Prepare browser assets first: ewe_ui browser-prepare --manifest-path {}{}",
            package.join("Cargo.toml").display(),
            if compact { " --release" } else { "" },
        ))
    };
    let _lock = receipt_lock(&receipt)
        .map_err(|_| invalid("Browser preparation receipt is unavailable"))?;
    let file = fs::File::open(&receipt)
        .map_err(|_| invalid("Browser preparation receipt is unavailable"))?;
    let data: Receipt = serde_json::from_reader(BufReader::new(file))
        .map_err(|_| invalid("Invalid browser preparation receipt"))?;
    if data.package != package
        || data.options != config_digest(options)?
        || data.compact != compact
        || data.tools != [version(&required("CARGO")?)?, version(&bindgen())?]
    {
        return Err(invalid("Browser preparation settings changed"));
    }
    for name in required_outputs(options) {
        if !data.outputs.iter().any(|(output, _, _)| *output == name) {
            return Err(invalid("Prepared browser outputs are incomplete"));
        }
    }
    validate_outputs(data.outputs.iter().map(|(name, _, _)| name.as_str()))?;
    for (path, checksum) in data.inputs {
        println!("cargo:rerun-if-changed={}", path.display());
        if digest(&path).ok().as_ref() != Some(&checksum) {
            return Err(invalid("Browser preparation inputs changed"));
        }
    }
    let directory = receipt
        .parent()
        .ok_or_else(|| invalid("Invalid receipt path"))?;
    let validate = |name: &str, path: &Path, checksum: [u8; 32]| -> io::Result<PathBuf> {
        crate::ResourceName::new(name).map_err(io::Error::other)?;
        if path.components().count() != 2
            || !path
                .components()
                .all(|component| matches!(component, std::path::Component::Normal(_)))
        {
            return Err(invalid("Invalid browser artifact path"));
        }
        let path = directory.join(path);
        println!("cargo:rerun-if-changed={}", path.display());
        if digest(&path).ok() != Some(checksum) {
            return Err(invalid("Prepared browser artifact changed"));
        }
        Ok(path)
    };
    let mut artifacts = Vec::new();
    for (name, path, checksum) in data.outputs {
        let path = validate(&name, &path, checksum)?;
        artifacts.push((name, path));
    }
    for (name, path, checksum) in data.bindings {
        let path = validate(&name, &path, checksum)?;
        let destination = output.join("browser-bindings").join(name);
        let parent = destination
            .parent()
            .ok_or_else(|| invalid("Invalid browser binding path"))?;
        fs::create_dir_all(parent)?;
        if !crate::build::same_file(&path, &destination)? {
            fs::copy(path, destination)?;
        }
    }
    let staged = stage_artifacts(artifacts, &output, stage, validate_layout(options)?)?;
    if options.entry.is_some() {
        println!(
            "cargo:rustc-env=EWE_BROWSER_BUNDLE={}",
            selected_bundle(compact)
        );
    }
    Ok(staged)
}

fn produce_bundles(
    options: &BrowserPackage<'_>,
    tools: &Tools<'_>,
    packages: &[Package],
    app: &Package,
    tree: &Path,
    entry: &Path,
    compact: bool,
) -> io::Result<Vec<(String, PathBuf)>> {
    let private = tree
        .parent()
        .ok_or_else(|| io::Error::other("Missing private directory"))?;
    let mut artifacts = produce_modules(options, tools, packages, app, private, tree)?;
    artifacts.push(write_bundle(
        entry,
        tree,
        private,
        PRODUCTION_BUNDLE,
        compact,
    )?);
    let tools_entry = foundation_wasm_ui::build_hook::application_tools(entry, tree)?;
    artifacts.push(write_bundle(
        &tools_entry,
        tree,
        private,
        TOOLS_BUNDLE,
        false,
    )?);
    Ok(artifacts)
}

fn receipt_path(package: &Path, compact: bool) -> PathBuf {
    package.join(".ewe-browser").join(if compact {
        "release.json"
    } else {
        "debug.json"
    })
}

pub(super) fn prepare(
    options: &BrowserPackage<'_>,
    manifest: &Path,
    compact: bool,
    offline: bool,
) -> io::Result<PathBuf> {
    for (_, folder) in &options.companions {
        crate::ResourceName::new(folder).map_err(io::Error::other)?;
    }
    let manifest = manifest.canonicalize()?;
    let package = manifest
        .parent()
        .ok_or_else(|| io::Error::other("Missing package directory"))?;
    let receipt = receipt_path(package, compact);
    let output = receipt
        .parent()
        .ok_or_else(|| io::Error::other("Missing receipt directory"))?;
    fs::create_dir_all(output)?;
    validate_layout(options)?;
    let cargo = env::var_os("CARGO").map_or_else(|| PathBuf::from("cargo"), PathBuf::from);
    let bindgen = bindgen();
    let metadata = preparation_metadata(&cargo, &manifest, offline)?;
    // Host build scripts acquire only the receipt lock. This lock protects the
    // producer's shared Cargo aliases across successive browser builds.
    fs::create_dir_all(&metadata.target_directory)?;
    let _build_lock = receipt_lock(&metadata.target_directory.join(".ewe-browser-producer"))?;
    let packages = &metadata.packages;
    let app = packages
        .iter()
        .find(|p| {
            p.manifest_path == manifest
                || p.manifest_path
                    .canonicalize()
                    .is_ok_and(|path| path == manifest)
        })
        .ok_or_else(|| io::Error::other(format!("Cargo did not report {}", manifest.display())))?;
    for companion in &options.workspace_companions {
        workspace_package(&metadata, companion.package)?;
    }
    let private = tempfile::tempdir_in(output)?;
    let versions = vec![version(&cargo)?, version(&bindgen)?];
    let inputs = RefCell::new(BTreeSet::from([
        manifest.clone(),
        metadata.workspace_root.join("Cargo.lock"),
        metadata.workspace_root.join("Cargo.toml"),
    ]));
    let settings = manifest.with_file_name("browser.toml");
    if settings.is_file() {
        inputs.borrow_mut().insert(settings);
    }
    let tools = Tools {
        cargo,
        bindgen,
        offline,
        inputs: &inputs,
        target: metadata.target_directory.clone(),
        private_bindings: private.path().join("browser-bindings"),
    };
    let artifacts = produce_outputs(options, &metadata, &tools, app, private.path(), compact)?;
    validate_outputs(artifacts.iter().map(|(name, _)| name.as_str()))?;
    let host_bindings = &tools.private_bindings;
    let generated = tempfile::Builder::new()
        .prefix("bundle-")
        .tempdir_in(output)?;
    let outputs = record_files(generated.path(), output, "artifact", artifacts)?;
    let bindings = binding_files(host_bindings, host_bindings)?;
    let bindings = record_files(generated.path(), output, "binding", bindings)?;
    let data = Receipt {
        package: package.to_owned(),
        compact,
        options: config_digest(options)?,
        tools: versions,
        inputs: inputs
            .into_inner()
            .into_iter()
            .map(|path| digest(&path).map(|digest| (path, digest)))
            .collect::<io::Result<_>>()?,
        outputs,
        bindings,
    };
    publish_receipt(&receipt, output, generated, &data)
}

fn produce_outputs(
    options: &BrowserPackage<'_>,
    metadata: &Metadata,
    tools: &Tools<'_>,
    app: &Package,
    private: &Path,
    compact: bool,
) -> io::Result<Vec<(String, PathBuf)>> {
    let package = app
        .manifest_path
        .parent()
        .ok_or_else(|| io::Error::other("Missing package directory"))?;
    let asset_directory = validate_layout(options)?;
    let mut artifacts = Vec::new();
    if let Some((template, directory)) = options.page.zip(asset_directory) {
        artifacts.push(write_page(
            package,
            private,
            template,
            directory,
            selected_bundle(compact),
            tools.inputs,
        )?);
    }
    if let Some(entry) = options.entry {
        let tree = private.join("modules");
        let entry = stage_sources(
            options,
            &SourceLayout {
                package,
                private,
                tree: &tree,
                entry,
                asset_directory,
            },
            tools.inputs,
            tools.offline,
        )?;
        artifacts.extend(produce_bundles(
            options,
            tools,
            &metadata.packages,
            app,
            &tree,
            &entry,
            compact,
        )?);
    } else if let Some(output) = options.binding_output {
        let files = produce_application(options, tools, app, private)?;
        artifacts.push((output.to_owned(), files.bindings));
        artifacts.push((options.module_path.to_owned(), files.wasm));
    }
    for (index, companion) in options.workspace_companions.iter().enumerate() {
        let worker = workspace_package(metadata, companion.package)?;
        let directory = private.join(format!("workspace-module-{index}"));
        artifacts.extend(produce_workspace_module(
            tools, worker, companion, &directory,
        )?);
    }
    Ok(artifacts)
}

fn preparation_metadata(cargo: &Path, manifest: &Path, offline: bool) -> io::Result<Metadata> {
    let discovery = metadata(cargo, manifest, offline, &["--no-deps"])?;
    let lock = discovery.workspace_root.join("Cargo.lock");
    let resolution = if lock.is_file() {
        &["--locked"][..]
    } else {
        &[][..]
    };
    metadata(cargo, manifest, offline, resolution)
}

fn write_bundle(
    entry: &Path,
    tree: &Path,
    directory: &Path,
    name: &str,
    compact: bool,
) -> io::Result<(String, PathBuf)> {
    let script = foundation_codegen::javascript::application(entry, tree, compact)
        .map_err(|e| io::Error::other(format!("{}: {e:#}", entry.display())))?;
    let script_file = directory.join(name);
    fs::write(&script_file, script.bytes)?;
    Ok((name.to_owned(), script_file))
}

fn record_files(
    generated: &Path,
    output: &Path,
    prefix: &str,
    files: Vec<(String, PathBuf)>,
) -> io::Result<Vec<ArtifactRecord>> {
    files
        .into_iter()
        .enumerate()
        .map(|(index, (name, source))| {
            let mut file = generated.join(format!("{prefix}-{index}"));
            if let Some(extension) = source.extension() {
                file.set_extension(extension);
            }
            validate_wasm(&name, &source)?;
            fs::copy(source, &file)?;
            let relative = file
                .strip_prefix(output)
                .map_err(io::Error::other)?
                .to_owned();
            Ok((name, relative, digest(&file)?))
        })
        .collect()
}

fn produce_modules(
    options: &BrowserPackage<'_>,
    tools: &Tools<'_>,
    packages: &[Package],
    app: &Package,
    private: &Path,
    tree: &Path,
) -> io::Result<Vec<(String, PathBuf)>> {
    let mut artifacts = Vec::new();
    let files = produce_application(options, tools, app, private)?;
    fs::create_dir_all(tree.join("bindings"))?;
    fs::copy(&files.bindings, tree.join("bindings").join(files.name))?;
    artifacts.push((options.module_path.to_owned(), files.wasm));
    if options.connect {
        let rpc = choose(packages, "foundation_ui_connectrpc")?;
        add_companion(tools, rpc, "browser", "rpc", tree, &mut artifacts)?;
    }
    if options.resources {
        let resources = choose(packages, "foundation_resources")?;
        add_companion(
            tools,
            resources,
            "browser-bindings",
            "resources-wasm",
            tree,
            &mut artifacts,
        )?;
    }
    for (feature, directory) in &options.companions {
        if tree.join(directory).exists() {
            return Err(io::Error::other(format!(
                "Browser module directory already exists: {directory}"
            )));
        }
        add_companion(tools, app, feature, directory, tree, &mut artifacts)?;
    }
    Ok(artifacts)
}

struct ApplicationFiles {
    name: String,
    bindings: PathBuf,
    wasm: PathBuf,
}

fn produce_application(
    options: &BrowserPackage<'_>,
    tools: &Tools<'_>,
    app: &Package,
    private: &Path,
) -> io::Result<ApplicationFiles> {
    let temporary = private.join("bindings");
    let stem = tools.produce(app, options.feature, "bundler", None, &temporary)?;
    let name = format!("{stem}_bg.js");
    fs::create_dir_all(&tools.private_bindings)?;
    let bindings = tools.private_bindings.join(&name);
    foundation_wasm_ui::build_hook::bindings(&temporary.join(&name), &bindings)?;
    Ok(ApplicationFiles {
        name,
        bindings,
        wasm: temporary.join(format!("{stem}_bg.wasm")),
    })
}

fn produce_workspace_module(
    tools: &Tools<'_>,
    package: &Package,
    companion: &WorkspaceCompanion<'_>,
    directory: &Path,
) -> io::Result<Vec<(String, PathBuf)>> {
    tools.produce(
        package,
        companion.feature,
        "web",
        Some(companion.output_name),
        directory,
    )?;
    Ok(binding_files(directory, directory)?
        .into_iter()
        .map(|(name, path)| (companion.output(&name), path))
        .collect())
}

pub(super) fn required_outputs(options: &BrowserPackage<'_>) -> Vec<String> {
    let mut outputs = vec![options.module_path.to_owned()];
    if let Some(binding) = options.binding_output {
        outputs.push(binding.to_owned());
    } else {
        outputs.extend([PRODUCTION_BUNDLE, TOOLS_BUNDLE].map(str::to_owned));
    }
    if options.page.is_some() {
        outputs.push("index.html".to_owned());
    }
    for companion in &options.workspace_companions {
        for suffix in [".js", "_bg.wasm"] {
            outputs.push(companion.output(&format!("{}{suffix}", companion.output_name)));
        }
    }
    outputs
}

pub(super) fn validate_outputs<'a>(names: impl IntoIterator<Item = &'a str>) -> io::Result<()> {
    let mut paths = BTreeSet::new();
    for name in names {
        crate::ResourceName::new(name).map_err(io::Error::other)?;
        if !paths.insert(name.to_ascii_lowercase()) {
            return Err(io::Error::other(format!("Duplicate browser output {name}")));
        }
    }
    for path in &paths {
        if path
            .match_indices('/')
            .any(|(index, _)| paths.contains(&path[..index]))
        {
            return Err(io::Error::other(format!(
                "Overlapping browser output {path}"
            )));
        }
    }
    Ok(())
}

fn publish_receipt(
    receipt: &Path,
    output: &Path,
    generated: tempfile::TempDir,
    data: &Receipt,
) -> io::Result<PathBuf> {
    // Take this lock only after all Cargo commands have finished.
    let _lock = receipt_lock(receipt)?;
    let previous = fs::File::open(receipt)
        .ok()
        .and_then(|file| serde_json::from_reader::<_, Receipt>(BufReader::new(file)).ok());
    let unchanged = previous.as_ref().is_some_and(|previous| {
        previous.compact == data.compact
            && previous.package == data.package
            && previous.options == data.options
            && previous.tools == data.tools
            && previous.inputs == data.inputs
            && same_artifacts(output, &previous.outputs, &data.outputs)
            && same_artifacts(output, &previous.bindings, &data.bindings)
    });
    if unchanged {
        return Ok(receipt.to_owned());
    }
    let mut file = tempfile::NamedTempFile::new_in(output)?;
    serde_json::to_writer(file.as_file_mut(), data)?;
    let generated = generated.keep();
    if let Err(error) = file.persist(receipt) {
        fs::remove_dir_all(generated)?;
        return Err(error.into());
    }
    if let Some(previous) = previous {
        remove_previous(output, &previous)?;
    }
    Ok(receipt.to_owned())
}

fn remove_previous(output: &Path, previous: &Receipt) -> io::Result<()> {
    let directories = previous
        .outputs
        .iter()
        .chain(&previous.bindings)
        .filter_map(|(_, file, _)| file.parent())
        .filter(|directory| {
            directory.components().count() == 1
                && directory
                    .to_str()
                    .is_some_and(|name| name.starts_with("bundle-"))
        })
        .collect::<BTreeSet<_>>();
    for directory in directories {
        let full = output.join(directory);
        match fs::remove_dir_all(full) {
            Ok(()) => {}
            Err(cause) if cause.kind() == io::ErrorKind::NotFound => {}
            Err(cause) => return Err(cause),
        }
    }
    Ok(())
}

type ArtifactRecord = (String, PathBuf, [u8; 32]);

fn same_artifacts(
    directory: &Path,
    previous: &[ArtifactRecord],
    current: &[ArtifactRecord],
) -> bool {
    previous.len() == current.len()
        && previous.iter().zip(current).all(
            |((old_name, old_file, old_digest), (name, _, digest_value))| {
                old_name == name
                    && old_digest == digest_value
                    && old_file.components().count() == 2
                    && old_file
                        .components()
                        .all(|part| matches!(part, std::path::Component::Normal(_)))
                    && digest(&directory.join(old_file)).ok().as_ref() == Some(old_digest)
            },
        )
}

fn binding_files(directory: &Path, origin: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            files.extend(binding_files(&path, origin)?);
        } else {
            let name = path
                .strip_prefix(origin)
                .map_err(io::Error::other)?
                .components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            files.push((name, path));
        }
    }
    files.sort();
    Ok(files)
}

fn validate_layout<'a>(options: &BrowserPackage<'a>) -> io::Result<Option<&'a str>> {
    let asset_directory = options.page.map(|_| options.asset_directory);
    if let Some(directory) = asset_directory.filter(|directory| *directory != ".") {
        crate::ResourceName::new(directory).map_err(io::Error::other)?;
        if !directory
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte))
        {
            return Err(io::Error::other(
                "Asset directory must use URL path characters",
            ));
        }
    }
    let check_base = url::Url::parse("https://example.invalid/app/").map_err(io::Error::other)?;
    let service = check_base
        .join(options.service_base)
        .map_err(io::Error::other)?;
    if !options.service_base.ends_with('/')
        || options.service_base.starts_with("//")
        || !matches!(service.scheme(), "http" | "https")
        || !service.username().is_empty()
        || service.password().is_some()
        || service.query().is_some()
        || service.fragment().is_some()
    {
        return Err(io::Error::other(
            "Expected an HTTP service directory without credentials, query, or fragment",
        ));
    }
    Ok(asset_directory)
}

fn write_page(
    package: &Path,
    private: &Path,
    template: &Path,
    directory: &str,
    script: &str,
    inputs: &RefCell<BTreeSet<PathBuf>>,
) -> io::Result<(String, PathBuf)> {
    let source = crate::build::checked_source(package, template)?;
    inputs.borrow_mut().insert(source.clone());
    let page = fs::read_to_string(&source)?;
    if !(page.contains("{{ewe_assets}}") || directory == "." && page.contains("{{ewe_bundle}}")) {
        return Err(io::Error::other(
            "Page template needs an asset directory or root bundle marker",
        ));
    }
    let index = private.join("index.html");
    let page = page
        .replace("{{ewe_assets}}", directory)
        .replace("{{ewe_bundle}}", script);
    fs::write(&index, page)?;
    Ok(("index.html".to_owned(), index))
}

struct SourceLayout<'a> {
    package: &'a Path,
    private: &'a Path,
    tree: &'a Path,
    entry: &'a Path,
    asset_directory: Option<&'a str>,
}

fn stage_sources(
    options: &BrowserPackage<'_>,
    layout: &SourceLayout<'_>,
    inputs: &RefCell<BTreeSet<PathBuf>>,
    offline: bool,
) -> io::Result<PathBuf> {
    let SourceLayout {
        package,
        private,
        tree,
        entry,
        asset_directory,
    } = *layout;
    if let Some(lock) = options.npm_lock {
        npm_runtime(package, lock, private, tree, inputs, offline)?;
    } else {
        foundation_wasm_ui::build_hook::application_sources(tree)?;
    }
    let entry = package.join(entry).canonicalize()?;
    if !entry.starts_with(package) {
        return Err(io::Error::other("Application entry escapes its package"));
    }
    let parent = entry
        .parent()
        .ok_or_else(|| io::Error::other("Missing application directory"))?;
    copy_sources(parent, tree, parent, Some(inputs))?;
    write_config(options, tree, asset_directory)?;
    Ok(tree.join(
        entry
            .file_name()
            .ok_or_else(|| io::Error::other("Missing application entry name"))?,
    ))
}

fn write_config(
    options: &BrowserPackage<'_>,
    tree: &Path,
    asset_directory: Option<&str>,
) -> io::Result<()> {
    let config = tree.join("ewe-app-config.js");
    let mut config = fs::File::create_new(&config).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("Create private module {}: {error}", config.display()),
        )
    })?;
    writeln!(
        config,
        "export const moduleUrl = new URL({}.split(\"/\").map(encodeURIComponent).join(\"/\"), import.meta.url).href;",
        serde_json::to_string(options.module_path)?
    )?;
    let mount = asset_directory
        .filter(|directory| *directory != ".")
        .map_or_else(
            || "./".to_owned(),
            |directory| "../".repeat(directory.split('/').count()),
        );
    writeln!(
        config,
        "export const assetBase = new URL('./', import.meta.url).href;
const mount = new URL({}, assetBase);
export const serviceBase = new URL({}, mount).href;
export const serviceUrl = route => new URL(route.startsWith('/') && !route.startsWith('//') ? route.slice(1) : route, serviceBase).href;",
        serde_json::to_string(&mount)?,
        serde_json::to_string(options.service_base)?,
    )?;
    Ok(())
}

fn npm_runtime(
    package: &Path,
    lock: &Path,
    private: &Path,
    tree: &Path,
    inputs: &RefCell<BTreeSet<PathBuf>>,
    offline: bool,
) -> io::Result<()> {
    let name = "@ewe-studios/foundation-wasm-ui";
    let version = foundation_wasm_ui::build_hook::RUNTIME_VERSION;
    let lock = package.join(lock).canonicalize()?;
    if !lock.starts_with(package) {
        return Err(io::Error::other("Browser runtime lock escapes its package"));
    }
    let manifest = lock.with_file_name("package.json");
    inputs.borrow_mut().extend([lock.clone(), manifest.clone()]);
    let file: serde_json::Value = serde_json::from_reader(BufReader::new(fs::File::open(&lock)?))?;
    let entry = &file["packages"][format!("node_modules/{name}")];
    if entry["version"].as_str() != Some(version)
        || !entry["integrity"]
            .as_str()
            .is_some_and(|s| s.starts_with("sha512-") && s.len() == 95)
    {
        return Err(io::Error::other(format!(
            "Expected a locked SHA-512 for {name}@{version}"
        )));
    }
    let npm = private.join("npm");
    fs::create_dir(&npm)?;
    fs::copy(lock, npm.join("package-lock.json"))?;
    fs::copy(manifest, npm.join("package.json"))?;
    let mut cmd = Command::new(if cfg!(windows) { "npm.cmd" } else { "npm" });
    cmd.current_dir(&npm)
        .args([
            "ci",
            "--ignore-scripts",
            "--no-audit",
            "--no-fund",
            "--prefer-offline",
        ])
        .env_remove("NPM_TOKEN")
        .env_remove("NODE_AUTH_TOKEN");
    if offline
        || env::var_os("EWE_UI_OFFLINE").as_deref() == Some(OsStr::new("1"))
        || env::var_os("CARGO_NET_OFFLINE").as_deref() == Some(OsStr::new("true"))
    {
        cmd.arg("--offline");
    }
    let status = cmd
        .status()
        .map_err(|e| io::Error::other(format!("Install {name}@{version}: {e}")))?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "Cannot resolve {name}@{version} from {} ({status})",
            npm.display()
        )));
    }
    let installed = npm.join("node_modules").join(name);
    fs::create_dir_all(tree)?;
    let modules = installed.join("ui/runtimes");
    for entry in fs::read_dir(&modules)? {
        let entry = entry?;
        if entry.path().extension() == Some(OsStr::new("js")) {
            fs::copy(entry.path(), tree.join(entry.file_name()))?;
        }
    }
    fs::copy(
        installed.join("foundation_wasm/runtime/foundation-wasm.js"),
        tree.join("foundation-wasm.js"),
    )?;
    Ok(())
}

fn validate_wasm(name: &str, source: &Path) -> io::Result<()> {
    if source.extension() == Some(OsStr::new("wasm")) {
        let mut header = [0; 8];
        fs::File::open(source)?
            .read_exact(&mut header)
            .map_err(|e| io::Error::new(e.kind(), format!("Read {name}: {e}")))?;
        if &header != b"\0asm\x01\0\0\0" {
            return Err(io::Error::other(format!(
                "Invalid WebAssembly header in {name}"
            )));
        }
    }
    Ok(())
}

fn stage_artifacts(
    artifacts: Vec<(String, PathBuf)>,
    output: &Path,
    stage: impl FnOnce(&[(String, PathBuf)]) -> io::Result<Staged>,
    asset_directory: Option<&str>,
) -> io::Result<Staged> {
    let mut generated = Vec::new();
    for (index, (name, source)) in artifacts.into_iter().enumerate() {
        validate_wasm(&name, &source)?;
        let relative = PathBuf::from("browser-package").join(format!("artifact-{index}"));
        let destination = output.join(&relative);
        fs::create_dir_all(
            destination
                .parent()
                .ok_or_else(|| io::Error::other("Generated file has no parent"))?,
        )?;
        if !crate::build::same_file(&source, &destination)? {
            fs::copy(&source, &destination)?;
        }
        generated.push((name, relative));
    }
    let staged = stage(&generated)?;
    if let Some(directory) = asset_directory {
        println!("cargo:rustc-env=EWE_BROWSER_ASSET_DIRECTORY={directory}");
    }
    Ok(staged)
}

fn add_companion(
    tools: &Tools<'_>,
    package: &Package,
    feature: &str,
    folder: &str,
    tree: &Path,
    assets: &mut Vec<(String, PathBuf)>,
) -> io::Result<()> {
    let out = tree.join(folder);
    let name = tools.produce(package, feature, "web", None, &out)?;
    let private = tools.private_bindings.join(folder);
    fs::create_dir_all(&private)?;
    let source_root = out.canonicalize()?;
    copy_sources(&out, &private, &source_root, None)?;
    let file = format!("{name}_bg.wasm");
    assets.push((format!("{folder}/{file}"), out.join(file)));
    Ok(())
}

fn required(name: &str) -> io::Result<PathBuf> {
    env::var_os(name)
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::other(format!("Cargo did not set {name}")))
}

fn copy_sources(
    dir: &Path,
    dest: &Path,
    root: &Path,
    inputs: Option<&RefCell<BTreeSet<PathBuf>>>,
) -> io::Result<()> {
    if let Some(inputs) = inputs {
        inputs.borrow_mut().insert(dir.to_owned());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let target = dest.join(entry.file_name());
        if dest.starts_with(&path)
            || ["target", ".git", "node_modules"]
                .iter()
                .any(|skip| entry.file_name() == *skip)
        {
            continue;
        }
        if entry.file_type()?.is_dir() {
            fs::create_dir_all(&target)?;
            copy_sources(&path, &target, root, inputs)?;
        } else if path.extension() == Some(OsStr::new("js")) {
            let source = path.canonicalize()?;
            if !source.starts_with(root) {
                return Err(io::Error::other(format!(
                    "Source escapes its directory: {}",
                    path.display()
                )));
            }
            if inputs.is_some() && target.exists() {
                return Err(io::Error::other(format!(
                    "Application source conflicts with {}",
                    target.display()
                )));
            }
            if let Some(inputs) = inputs {
                inputs.borrow_mut().insert(source.clone());
            }
            fs::copy(source, target)?;
        }
    }
    Ok(())
}

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
    workspace_members: BTreeSet<String>,
    workspace_root: PathBuf,
    target_directory: PathBuf,
}

#[derive(Deserialize)]
struct Package {
    id: String,
    name: String,
    manifest_path: PathBuf,
    targets: Vec<Target>,
}

#[derive(Deserialize)]
struct Target {
    name: String,
    crate_types: Vec<String>,
}

fn workspace_package<'a>(metadata: &'a Metadata, name: &str) -> io::Result<&'a Package> {
    metadata
        .packages
        .iter()
        .find(|package| package.name == name && metadata.workspace_members.contains(&package.id))
        .ok_or_else(|| io::Error::other(format!("Missing browser workspace package {name}")))
}

fn choose<'a>(packages: &'a [Package], name: &str) -> io::Result<&'a Package> {
    let mut iter = packages.iter().filter(|p| p.name == name);
    let found = iter.next().ok_or_else(|| {
        io::Error::other(format!(
            "Missing browser package {name} in the Cargo dependency graph"
        ))
    })?;
    if iter.next().is_some() {
        return Err(io::Error::other(format!(
            "Multiple browser packages named {name}"
        )));
    }
    Ok(found)
}

fn metadata(cargo: &Path, manifest: &Path, offline: bool, flags: &[&str]) -> io::Result<Metadata> {
    let mut command = Command::new(cargo);
    if offline {
        command.arg("--offline");
    }
    let directory = manifest
        .parent()
        .ok_or_else(|| io::Error::other("Missing package directory"))?;
    let mut child = command
        .current_dir(directory)
        .args(["metadata", "--format-version", "1", "--manifest-path"])
        .arg(manifest)
        .args(flags)
        .stdout(Stdio::piped())
        .spawn()?;
    let data = serde_json::from_reader::<_, Metadata>(BufReader::new(
        child
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("Missing metadata pipe"))?,
    ));
    if !child.wait()?.success() {
        return Err(io::Error::other(format!(
            "Cargo metadata failed for {}",
            manifest.display()
        )));
    }
    data.map_err(io::Error::other)
}

struct Tools<'a> {
    private_bindings: PathBuf,
    cargo: PathBuf,
    target: PathBuf,
    bindgen: PathBuf,
    offline: bool,
    inputs: &'a RefCell<BTreeSet<PathBuf>>,
}

impl Tools<'_> {
    fn produce(
        &self,
        package: &Package,
        feature: &str,
        mode: &str,
        output_name: Option<&str>,
        dest: &Path,
    ) -> io::Result<String> {
        let lib = package
            .targets
            .iter()
            .find(|t| t.crate_types.iter().any(|s| s == "cdylib"))
            .ok_or_else(|| io::Error::other(format!("{} needs a cdylib target", package.name)))?;
        let stem = lib.name.replace('-', "_");
        let mut cmd = Command::new(&self.cargo);
        if self.offline {
            cmd.arg("--offline");
        }
        cmd.args([
            "build",
            "--locked",
            "--lib",
            "--no-default-features",
            "--target",
            "wasm32-unknown-unknown",
            "--release",
            "--message-format=json-render-diagnostics",
        ])
        .arg("--manifest-path")
        .arg(&package.manifest_path)
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env_remove("CARGO_MAKEFLAGS")
        .env_remove("MAKEFLAGS")
        .env_remove("EWE_RESOURCE_TARGET")
        .env_remove("EWE_RESOURCE_DEST")
        .env_remove("EWE_RESOURCE_PAYLOAD")
        .env_remove("EWE_RESOURCE_RECEIPT")
        .env_remove("EWE_LAUNCH_DEST");
        if let Some(jobs) = std::env::var_os("NUM_JOBS") {
            cmd.arg("--jobs").arg(jobs);
        }
        if !feature.is_empty() {
            cmd.args(["--features", feature]);
        }
        let wasm = wasm_artifact(&mut cmd, &package.manifest_path, &lib.name)?;
        track(&wasm.with_extension("d"), &self.target, self.inputs)?;
        self.inputs
            .borrow_mut()
            .insert(package.manifest_path.clone());
        fs::create_dir_all(dest)?;
        let mut command = Command::new(&self.bindgen);
        command
            .arg(wasm)
            .args(["--target", mode, "--no-typescript", "--out-dir"])
            .arg(dest);
        if let Some(name) = output_name {
            command.args(["--out-name", name]);
        }
        run(
            &mut command,
            &format!("Generate browser bindings for {}", package.name),
        )?;
        Ok(stem)
    }
}

fn run(command: &mut Command, description: &str) -> io::Result<()> {
    let status = command
        .status()
        .map_err(|e| io::Error::new(e.kind(), format!("{description}: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("{description}: {status}")))
    }
}

fn wasm_artifact(command: &mut Command, manifest: &Path, name: &str) -> io::Result<PathBuf> {
    let mut child = command.stdout(Stdio::piped()).spawn()?;
    let pipe = child
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("Missing Cargo output"))?;
    let result = (|| {
        let mut files = BTreeSet::new();
        for line in BufReader::new(pipe).lines() {
            let line = line?;
            let event: serde_json::Value = serde_json::from_str(&line)?;
            if let Some(diagnostic) = event
                .pointer("/message/rendered")
                .and_then(serde_json::Value::as_str)
            {
                eprint!("{diagnostic}");
            }
            if event["reason"].as_str() != Some("compiler-artifact")
                || event
                    .pointer("/target/name")
                    .and_then(serde_json::Value::as_str)
                    != Some(name)
                || !event["manifest_path"].as_str().is_some_and(|reported| {
                    let path = Path::new(reported);
                    path == manifest
                        || path.canonicalize().is_ok_and(|reported| {
                            manifest
                                .canonicalize()
                                .is_ok_and(|manifest| reported == manifest)
                        })
                })
            {
                continue;
            }
            for file in event["filenames"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(serde_json::Value::as_str)
            {
                let file = PathBuf::from(file);
                if file.extension() == Some(OsStr::new("wasm")) {
                    files.insert(file);
                }
            }
        }
        if files.len() != 1 {
            return Err(io::Error::other(format!(
                "Expected one WebAssembly output for {name}, found {files:?}"
            )));
        }
        Ok(files.pop_first().expect("one artifact"))
    })();
    if !child.wait()?.success() {
        return Err(io::Error::other(format!(
            "Cargo browser build failed for {name}"
        )));
    }
    result
}

fn track(depfile: &Path, target: &Path, inputs: &RefCell<BTreeSet<PathBuf>>) -> io::Result<()> {
    // Cargo includes build outputs and their source inputs in this file.
    let track_source = |path: &str| {
        if !Path::new(path).starts_with(target) {
            inputs.borrow_mut().insert(PathBuf::from(path));
        }
    };
    let mut line = String::new();
    BufReader::new(fs::File::open(depfile)?).read_line(&mut line)?;
    let (_, inputs) = line.split_once(": ").ok_or_else(|| {
        io::Error::other(format!(
            "Invalid Cargo dependency file {}",
            depfile.display()
        ))
    })?;
    let mut parts = inputs.trim_end().chars().peekable();
    let mut path = String::new();
    while let Some(ch) = parts.next() {
        match ch {
            '\\' if parts.peek() == Some(&' ') => {
                parts.next();
                path.push(' ');
            }
            ' ' if !path.is_empty() => {
                track_source(&path);
                path.clear();
            }
            ' ' => {}
            _ => path.push(ch),
        }
    }
    if !path.is_empty() {
        track_source(&path);
    }
    Ok(())
}

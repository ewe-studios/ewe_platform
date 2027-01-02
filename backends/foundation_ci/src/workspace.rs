//! Build the workspace dependency graph from Cargo metadata.
use crate::{config::Policy, CiEnvironment, Settings};
use foundation_tasks::{OutputStream, ProcessCommand, TaskContext, TaskEnv, TaskError, TaskOutput};
use futures_util::future::BoxFuture;
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    fs::File,
    io::{self, BufReader, Seek, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub struct Package {
    pub name: String,
    pub dir: String,
    pub needs_llama: bool,
    pub recipe: Option<crate::GroupRecipe>,
    /// A gate has no crate of its own: it runs the commands of its recipe in
    /// its own workflow job. It has no directory and is never a matrix entry.
    pub gate: Option<crate::GateRecipe>,
    pub build_members: Vec<String>,
    pub(crate) example_dirs: Vec<String>,
    pub dependents: BTreeSet<String>,
    pub external: BTreeSet<String>,
    pub direct_deps: BTreeSet<String>,
    features: Option<BTreeMap<String, Vec<String>>>,
}
/// Strip the Windows `\\?\` verbatim prefix from drive and Universal Naming Convention (UNC) paths.
///
/// External tools such as Microsoft Visual C++ (`cl.exe`) reject verbatim
/// paths in include flags and `--manifest-path` arguments. Paths without a
/// drive or UNC verbatim prefix stay unchanged.
#[must_use]
pub fn strip_windows_verbatim_prefix(path: &Path) -> PathBuf {
    if let Some(text) = path.to_str() {
        if let Some(unc) = text
            .strip_prefix(r"\\?\UNC\")
            .or_else(|| text.strip_prefix(r"\\?\unc\"))
        {
            return PathBuf::from(format!(r"\\{unc}"));
        }
        if let Some(rest) = text.strip_prefix(r"\\?\") {
            let bytes = rest.as_bytes();
            if bytes.first().is_some_and(u8::is_ascii_alphabetic) && bytes.get(1) == Some(&b':') {
                return PathBuf::from(rest);
            }
        }
    }
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        let mut components = path.components();
        if let Some(Component::Prefix(prefix)) = components.next() {
            match prefix.kind() {
                Prefix::VerbatimDisk(drive) => {
                    let mut local = PathBuf::from(format!("{}:", char::from(drive)));
                    local.push(components.as_path());
                    return local;
                }
                Prefix::VerbatimUNC(server, share) => {
                    let mut unc = std::ffi::OsString::from(r"\\");
                    unc.push(server);
                    unc.push(r"\");
                    unc.push(share);
                    let mut local = PathBuf::from(unc);
                    local.push(components.as_path());
                    return local;
                }
                _ => {}
            }
        }
    }
    path.to_path_buf()
}

pub struct Workspace {
    pub root: PathBuf,
    pub(crate) command_root: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub packages: BTreeMap<String, Package>,
    pub settings: BTreeMap<String, Settings>,
    pub(crate) policy: Policy,
}
#[derive(Deserialize)]
struct Metadata {
    workspace_root: PathBuf,
    target_directory: PathBuf,
    workspace_members: Vec<String>,
    packages: Vec<MetadataPackage>,
    resolve: Resolve,
}
#[derive(Deserialize)]
struct MetadataPackage {
    id: String,
    name: String,
    manifest_path: PathBuf,
    dependencies: Vec<Dependency>,
    features: BTreeMap<String, Vec<String>>,
}
#[derive(Deserialize)]
struct Dependency {
    name: String,
    rename: Option<String>,
}
#[derive(Deserialize)]
struct Resolve {
    nodes: Vec<Node>,
}
#[derive(Deserialize)]
struct Node {
    id: String,
    deps: Vec<Edge>,
}
#[derive(Deserialize)]
struct Edge {
    pkg: String,
}

struct Capture {
    file: Mutex<File>,
    forward: Arc<dyn TaskOutput>,
    combine: bool,
}
impl TaskOutput for Capture {
    fn write<'a>(&'a self, stream: OutputStream, bytes: &'a [u8]) -> BoxFuture<'a, io::Result<()>> {
        Box::pin(async move {
            if stream == OutputStream::Stderr && !self.combine {
                return self.forward.write(stream, bytes).await;
            }
            self.file
                .lock()
                .map_err(|_| io::Error::other("output lock poisoned"))?
                .write_all(bytes)
        })
    }
    fn flush(&self) -> BoxFuture<'_, io::Result<()>> {
        Box::pin(async move { self.forward.flush().await })
    }
}
pub(crate) async fn capture(ctx: &TaskContext, cmd: ProcessCommand) -> Result<File, TaskError> {
    let mut file = tempfile::tempfile().map_err(TaskError::operation)?;
    capture_to(
        ctx,
        cmd,
        file.try_clone().map_err(TaskError::operation)?,
        false,
    )
    .await?;
    file.rewind().map_err(TaskError::operation)?;
    Ok(file)
}

/// Read Cargo's effective target directory without resolving dependencies.
pub(crate) async fn cargo_target_directory(
    ctx: &TaskContext,
    root: &Path,
) -> Result<PathBuf, TaskError> {
    #[derive(Deserialize)]
    struct Target {
        target_directory: PathBuf,
    }
    let output = capture(
        ctx,
        ProcessCommand::new("cargo").current_dir(root).args([
            "metadata",
            "--locked",
            "--no-deps",
            "--format-version",
            "1",
        ]),
    )
    .await?;
    serde_json::from_reader::<_, Target>(BufReader::new(output))
        .map(|metadata| metadata.target_directory)
        .map_err(TaskError::operation)
}

/// Write child output to an open file. Send separate diagnostics to the task output.
pub(crate) async fn capture_to(
    ctx: &TaskContext,
    cmd: ProcessCommand,
    file: File,
    combine: bool,
) -> Result<(), TaskError> {
    let output = Capture {
        file: Mutex::new(file),
        forward: ctx.require::<TaskEnv>()?.output.clone(),
        combine,
    };
    ctx.exec_with_output(cmd, Arc::new(output)).await
}
impl Metadata {
    fn workspace_packages(self) -> Result<BTreeMap<String, Package>, TaskError> {
        let by_id: HashMap<_, _> = self.packages.iter().map(|p| (p.id.as_str(), p)).collect();
        let nodes: HashMap<_, _> = self
            .resolve
            .nodes
            .iter()
            .map(|n| (n.id.as_str(), &n.deps))
            .collect();
        let members: HashSet<_> = self.workspace_members.iter().map(String::as_str).collect();
        let mut packages = BTreeMap::new();
        let mut reverse = Vec::new();
        for id in &self.workspace_members {
            let pkg = by_id
                .get(id.as_str())
                .ok_or_else(|| TaskError::operation(format!("Missing Cargo package {id}")))?;
            let mut seen = HashSet::new();
            let mut todo = vec![id.as_str()];
            let mut external = BTreeSet::new();
            let llama = |name: &str| {
                matches!(
                    name,
                    "infrastructure_llama_bindings" | "infrastructure_llama_cpp"
                )
            };
            let mut needs_llama = llama(&pkg.name);
            while let Some(next) = todo.pop() {
                for edge in *nodes.get(next).ok_or_else(|| {
                    TaskError::operation(format!("Missing dependency node {next}"))
                })? {
                    if !seen.insert(edge.pkg.as_str()) {
                        continue;
                    }
                    let dep = by_id.get(edge.pkg.as_str()).ok_or_else(|| {
                        TaskError::operation(format!("Unknown dependency {}", edge.pkg))
                    })?;
                    needs_llama |= llama(&dep.name);
                    if !members.contains(edge.pkg.as_str()) {
                        external.insert(dep.name.clone());
                    } else if dep.name != pkg.name {
                        reverse.push((dep.name.clone(), pkg.name.clone()));
                    }
                    todo.push(&edge.pkg);
                }
            }
            let dir = pkg
                .manifest_path
                .parent()
                .and_then(|p| p.strip_prefix(&self.workspace_root).ok())
                .ok_or_else(|| {
                    TaskError::operation(format!(
                        "Manifest outside workspace: {}",
                        pkg.manifest_path.display()
                    ))
                })?;
            let direct_deps = pkg
                .dependencies
                .iter()
                .flat_map(|d| std::iter::once(d.name.clone()).chain(d.rename.clone()))
                .collect();
            packages.insert(
                pkg.name.clone(),
                Package {
                    name: pkg.name.clone(),
                    recipe: None,
                    gate: None,
                    build_members: Vec::new(),
                    example_dirs: Vec::new(),
                    dir: if dir.as_os_str().is_empty() {
                        ".".into()
                    } else {
                        dir.to_string_lossy().replace('\\', "/")
                    },
                    needs_llama,
                    external,
                    direct_deps,
                    features: Some(pkg.features.clone()),
                    dependents: BTreeSet::new(),
                },
            );
        }
        for (name, dependent) in reverse {
            if let Some(p) = packages.get_mut(&name) {
                p.dependents.insert(dependent);
            }
        }
        Ok(packages)
    }
}
fn group_directory(
    packages: &BTreeMap<String, Package>,
    root: &Path,
    name: &str,
    directory: &Path,
) -> Result<String, TaskError> {
    if directory.as_os_str().is_empty()
        || !directory
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
    {
        return Err(TaskError::operation(format!(
            "Build group {name} needs a relative directory inside the checkout"
        )));
    }
    let canonical = root
        .join(directory)
        .canonicalize()
        .map_err(|e| TaskError::operation(format!("Group {name} directory: {e}")))?;
    let relative = canonical
        .strip_prefix(root)
        .ok()
        .filter(|dir| !dir.as_os_str().is_empty() && canonical.is_dir())
        .ok_or_else(|| {
            TaskError::operation(format!(
                "Group {name} directory is outside the checkout or is not a directory"
            ))
        })?;
    let dir = relative.to_string_lossy().replace('\\', "/");
    if let Some(owner) = packages
        .values()
        .find(|p| p.dir == dir || p.example_dirs.contains(&dir))
    {
        return Err(TaskError::operation(format!(
            "Group {name} directory already belongs to {}",
            owner.name
        )));
    }
    Ok(dir)
}
impl Workspace {
    fn add_groups(
        packages: &mut BTreeMap<String, Package>,
        root: &std::path::Path,
        policy: &Policy,
    ) -> Result<(), TaskError> {
        let members: BTreeSet<_> = packages.keys().cloned().collect();
        for (name, group) in &policy.groups {
            if members.contains(name) {
                return Err(TaskError::operation(format!(
                    "Build group {name} conflicts with a Cargo package"
                )));
            }
            let (dir, example_dirs) = if group.recipe == crate::GroupRecipe::ExampleApplications {
                if group.manifests.is_empty() || !group.directory.as_os_str().is_empty() {
                    return Err(TaskError::operation(format!(
                        "Group {name} requires explicit application manifests only"
                    )));
                }
                let mut dirs = Vec::new();
                for manifest in &group.manifests {
                    let parent = manifest
                        .parent()
                        .filter(|_| manifest.ends_with("Cargo.toml"))
                        .ok_or_else(|| {
                            TaskError::operation(format!("Group {name} needs a Cargo.toml path"))
                        })?;
                    let dir = group_directory(packages, root, name, parent)?;
                    let file = root.join(&dir).join("Cargo.toml");
                    if !file.is_file() || file.is_symlink() || dirs.contains(&dir) {
                        return Err(TaskError::operation(format!(
                            "Group {name} needs a unique regular manifest at {}",
                            file.display()
                        )));
                    }
                    dirs.push(dir);
                }
                (String::new(), dirs)
            } else {
                if !group.manifests.is_empty() {
                    return Err(TaskError::operation(format!(
                        "Group {name} does not use application manifests"
                    )));
                }
                (
                    group_directory(packages, root, name, &group.directory)?,
                    Vec::new(),
                )
            };
            let mut needs_llama = false;
            for dependency in &group.build_members {
                if !members.contains(dependency) {
                    return Err(TaskError::operation(format!(
                        "Build group {name} refers to unknown Cargo member {dependency}"
                    )));
                }
                needs_llama |= packages[dependency].needs_llama;
            }
            packages.insert(
                name.clone(),
                Package {
                    name: name.clone(),
                    dir,
                    needs_llama,
                    recipe: Some(group.recipe),
                    gate: None,
                    build_members: group.build_members.clone(),
                    example_dirs,
                    dependents: BTreeSet::new(),
                    external: BTreeSet::new(),
                    direct_deps: BTreeSet::new(),
                    features: None,
                },
            );
        }
        Ok(())
    }

    /// Add the gates of `[gates.*]` to the package list.
    ///
    /// A gate is selected like a package: `affected` adds it when one of its
    /// `packages` changed, or when a changed path starts with one of its
    /// `paths`. A gate has no directory, so `owner` never maps a file to it.
    fn add_gates(
        packages: &mut BTreeMap<String, Package>,
        policy: &Policy,
    ) -> Result<(), TaskError> {
        for (name, gate) in &policy.gates {
            if packages.contains_key(name) {
                return Err(TaskError::operation(format!(
                    "Gate {name} conflicts with a Cargo package or build group"
                )));
            }
            packages.insert(
                name.clone(),
                Package {
                    name: name.clone(),
                    dir: String::new(),
                    needs_llama: false,
                    recipe: None,
                    gate: Some(gate.recipe),
                    build_members: Vec::new(),
                    example_dirs: Vec::new(),
                    dependents: BTreeSet::new(),
                    external: BTreeSet::new(),
                    direct_deps: BTreeSet::new(),
                    features: None,
                },
            );
        }
        for (name, gate) in &policy.gates {
            for dependency in &gate.packages {
                if !packages.contains_key(dependency) {
                    return Err(TaskError::operation(format!(
                        "Gate {name} refers to unknown package {dependency}"
                    )));
                }
            }
            for path in &gate.paths {
                let path = std::path::Path::new(path);
                if path.as_os_str().is_empty()
                    || path.is_absolute()
                    || path
                        .components()
                        .any(|c| matches!(c, std::path::Component::ParentDir))
                {
                    return Err(TaskError::operation(format!(
                        "Gate {name} needs repository-relative path prefixes"
                    )));
                }
            }
        }
        Ok(())
    }

    /// Read package metadata and validate the build policy.
    ///
    /// # Errors
    /// Returns an error when Cargo, the group paths, or package settings are invalid.
    pub async fn load(ctx: &TaskContext) -> Result<Self, TaskError> {
        let env = ctx.require::<CiEnvironment>()?;
        let checkout = env
            .root
            .ancestors()
            .find(|p| p.join("ci/packages.toml").is_file())
            .ok_or_else(|| {
                TaskError::operation("Run this command in a checkout with ci/packages.toml")
            })?;
        let root = checkout.canonicalize().map_err(TaskError::operation)?;
        // Windows canonical paths add a verbatim prefix that breaks tools such as
        // Microsoft Visual C++ (`cl.exe`). Strip it for command paths.
        let command_root = strip_windows_verbatim_prefix(&root);
        let file = capture(
            ctx,
            ProcessCommand::new("cargo")
                .args(["metadata", "--format-version", "1"])
                .current_dir(&command_root),
        )
        .await?;
        let meta: Metadata =
            serde_json::from_reader(BufReader::new(file)).map_err(TaskError::operation)?;
        let target_directory = strip_windows_verbatim_prefix(&meta.target_directory);
        let mut packages = meta.workspace_packages()?;
        let policy: Policy = toml::from_str(
            &std::fs::read_to_string(root.join("ci/packages.toml"))
                .map_err(TaskError::operation)?,
        )
        .map_err(TaskError::operation)?;
        Self::add_groups(&mut packages, &root, &policy)?;
        Self::add_gates(&mut packages, &policy)?;
        for key in policy.packages.keys() {
            if !packages.contains_key(key) {
                return Err(TaskError::operation(format!(
                    "ci/packages.toml names unknown package {key}"
                )));
            }
        }
        let settings = packages
            .iter()
            .map(|(name, p)| Ok((name.clone(), policy.settings(name, p.features.as_ref())?)))
            .collect::<Result<_, TaskError>>()?;
        Ok(Self {
            root,
            command_root,
            target_directory,
            packages,
            settings,
            policy,
        })
    }
}

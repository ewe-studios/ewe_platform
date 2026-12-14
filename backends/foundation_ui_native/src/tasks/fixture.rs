//! Prepare native libraries and bindings for caller-selected fixtures.

use super::{android, apple, bindings, output, staging, swift, NativeBuildEnv};
use clap::{Args, ValueEnum};
use foundation_tasks::{ProcessCommand, TaskContext, TaskError};
use futures_util::lock::Mutex;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

static PREPARED: Mutex<Vec<(FixtureTarget, PathBuf, PathBuf)>> = Mutex::new(Vec::new());

/// Native platforms that can prepare a Rust-backed fixture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum FixtureTarget {
    /// Swift sources and a Rust framework for the iOS simulator.
    Ios,
    /// Kotlin sources and Android native libraries.
    Android,
}

/// One fixture preparation request that the process caches per output.
pub struct PreparedTarget<'a> {
    /// Platform to prepare.
    pub target: FixtureTarget,
    /// Cargo manifest of the fixture package.
    pub manifest: &'a Path,
    /// Cargo manifest of the package that supplies the `UniFFI` generator.
    pub generator_manifest: &'a Path,
    /// Root under which the prepared platform directory is written.
    pub output_root: &'a Path,
    /// Cargo profile for the simulator library.
    pub ios_profile: &'a str,
    /// Minimum iOS simulator version.
    pub ios_deployment: &'a str,
    /// Use cached Cargo dependencies.
    pub offline: bool,
}

/// Prepare one platform and cache the result for later calls.
///
/// The cache is process-local and keyed by the target and output root.
///
/// # Errors
/// Returns errors from configuration, tool execution, and artifact staging.
pub async fn prepare_target(
    ctx: &TaskContext,
    request: PreparedTarget<'_>,
) -> Result<PathBuf, TaskError> {
    let output = request.output_root.join(match request.target {
        FixtureTarget::Ios => "ios-application",
        FixtureTarget::Android => "android",
    });
    let mut prepared = PREPARED.lock().await;
    if let Some((_, _, cached)) = prepared
        .iter()
        .find(|(target, root, _)| *target == request.target && *root == output)
    {
        return Ok(cached.clone());
    }
    let manifest = request.manifest.to_owned();
    let generator = request.generator_manifest.to_owned();
    let artifacts = FixtureBuild {
        output: output.clone(),
        targets: vec![request.target],
        ios_manifest: Some(manifest.clone()),
        android_manifest: Some(manifest),
        binding_dependencies: vec![generator.clone()],
        ios_profile: request.ios_profile.into(),
        ios_deployment: request.ios_deployment.into(),
        ios_target: None,
        generator_manifest: Some(generator),
        generator: None,
        offline: request.offline,
    }
    .run(ctx)
    .await?;
    let path = match request.target {
        FixtureTarget::Ios => artifacts.ios,
        FixtureTarget::Android => artifacts.android,
    }
    .ok_or_else(|| {
        TaskError::operation(format!(
            "No prepared output for the {:?} fixture",
            request.target
        ))
    })?;
    prepared.push((request.target, output, path.clone()));
    Ok(path)
}

/// Artifact directories for the selected platforms.
#[derive(Debug, Default, Serialize)]
pub struct FixtureArtifacts {
    /// Swift sources and the Apple framework.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ios: Option<PathBuf>,
    /// The `kotlin` and `jniLibs` directories.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub android: Option<PathBuf>,
}

/// Prepare a fixture from its Cargo manifest and `UniFFI` configuration.
#[derive(Args, Debug)]
pub struct FixtureBuild {
    /// Root under which the task writes one directory per selected platform.
    #[arg(long)]
    pub output: PathBuf,
    /// Platform to prepare. Repeat to prepare both platforms.
    #[arg(long = "target", value_enum, required = true)]
    pub targets: Vec<FixtureTarget>,
    /// Cargo manifest of the package for the iOS simulator.
    #[arg(long)]
    pub ios_manifest: Option<PathBuf>,
    /// Cargo manifest of the package for Android.
    #[arg(long)]
    pub android_manifest: Option<PathBuf>,
    /// Cargo manifest for an additional `UniFFI` component.
    /// For iOS, the first component supplies the combined framework module name.
    #[arg(long = "binding-dependency")]
    pub binding_dependencies: Vec<PathBuf>,
    /// Cargo profile for the simulator library.
    #[arg(long, default_value = "release")]
    pub ios_profile: String,
    /// Minimum iOS simulator version.
    #[arg(long, default_value = "17.0")]
    pub ios_deployment: String,
    /// Rust simulator target. The default uses the host architecture.
    #[arg(long)]
    pub ios_target: Option<String>,
    /// Cargo manifest of the package that supplies the `UniFFI` generator.
    #[arg(long, conflicts_with = "generator")]
    pub generator_manifest: Option<PathBuf>,
    /// Path to a prebuilt `UniFFI` generator.
    #[arg(long, conflicts_with = "generator_manifest")]
    pub generator: Option<PathBuf>,
    /// Use cached Cargo dependencies.
    #[arg(long)]
    pub offline: bool,
}

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<CargoPackage>,
    target_directory: PathBuf,
}

#[derive(Deserialize)]
struct CargoPackage {
    id: String,
    name: String,
    manifest_path: PathBuf,
    targets: Vec<CargoTarget>,
}

#[derive(Deserialize)]
struct CargoTarget {
    name: String,
    crate_types: Vec<String>,
}

struct Package {
    id: String,
    manifest: PathBuf,
    directory: PathBuf,
    library: String,
    target_directory: PathBuf,
}

impl Package {
    fn directory(&self) -> &Path {
        &self.directory
    }

    async fn load(ctx: &TaskContext, manifest: PathBuf) -> Result<Self, TaskError> {
        let manifest = canonical(manifest).await?;
        let project = parent(&manifest)?.to_owned();
        let command = ProcessCommand::new("cargo")
            .current_dir(&project)
            .args([
                "metadata",
                "--offline",
                "--no-deps",
                "--format-version",
                "1",
                "--manifest-path",
            ])
            .arg(&manifest);
        let bytes = output::metadata_query(ctx, command).await?;
        let metadata: Metadata = serde_json::from_slice(&bytes).map_err(TaskError::operation)?;
        let package = metadata
            .packages
            .into_iter()
            .find(|package| package.manifest_path == manifest)
            .ok_or_else(|| {
                TaskError::operation(format!(
                    "Select a package manifest at {}",
                    manifest.display()
                ))
            })?;
        let target = package
            .targets
            .iter()
            .find(|target| {
                target.crate_types.iter().any(|kind| {
                    matches!(
                        kind.as_str(),
                        "lib" | "rlib" | "staticlib" | "cdylib" | "dylib"
                    )
                })
            })
            .ok_or_else(|| {
                TaskError::operation(format!("{} does not declare a library", package.name))
            })?;
        Ok(Self {
            id: package.id,
            manifest,
            directory: project,
            library: target.name.clone(),
            target_directory: metadata.target_directory,
        })
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct UniffiConfig {
    bindings: Languages,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Languages {
    swift: SwiftConfig,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct SwiftConfig {
    module_name: Option<String>,
    ffi_module_name: Option<String>,
    ffi_module_filename: Option<String>,
}

struct SwiftComponent<'a> {
    package: &'a Package,
    module: String,
    ffi: String,
    header: String,
}

impl<'a> SwiftComponent<'a> {
    async fn load(package: &'a Package) -> Result<Self, TaskError> {
        let path = package.directory().join("uniffi.toml");
        let config: UniffiConfig = blocking::unblock(move || match fs::read_to_string(path) {
            Ok(contents) => toml::from_str(&contents).map_err(TaskError::operation),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(UniffiConfig::default()),
            Err(error) => Err(TaskError::operation(error)),
        })
        .await?;
        let swift = config.bindings.swift;
        let module = swift.module_name.unwrap_or_else(|| package.library.clone());
        let ffi = swift
            .ffi_module_name
            .unwrap_or_else(|| format!("{module}FFI"));
        let header = swift.ffi_module_filename.unwrap_or_else(|| ffi.clone());
        Ok(Self {
            package,
            module,
            ffi,
            header,
        })
    }

    fn binding<'b>(&'b self, imports: &'b [&'b str]) -> swift::SwiftBinding<'b> {
        swift::SwiftBinding {
            crate_name: &self.package.library,
            module: &self.module,
            header: &self.header,
            imports,
        }
    }
}

impl FixtureBuild {
    /// Prepare only the requested platforms using their Cargo package metadata.
    ///
    /// Run this task after Cargo releases its build lock, or from a separate command.
    /// Build scripts can use `swift::RustSwiftFramework` with prebuilt libraries.
    ///
    /// # Errors
    /// Returns errors from configuration, tool execution, and artifact staging.
    pub async fn run(&self, ctx: &TaskContext) -> Result<FixtureArtifacts, TaskError> {
        let ios = self.targets.contains(&FixtureTarget::Ios);
        let android = self.targets.contains(&FixtureTarget::Android);
        if !ios && !android {
            return Err(TaskError::operation("Select iOS, Android, or both"));
        }
        if ios && !cfg!(target_os = "macos") {
            return Err(TaskError::operation(
                "The iOS simulator requires macOS and Xcode",
            ));
        }
        let env = ctx.require::<NativeBuildEnv>()?;
        let ios = selected(ctx, &env, ios, self.ios_manifest.as_ref(), "iOS").await?;
        let android = selected(
            ctx,
            &env,
            android,
            self.android_manifest.as_ref(),
            "Android",
        )
        .await?;
        let mut dependencies = Vec::new();
        for manifest in &self.binding_dependencies {
            dependencies.push(Package::load(ctx, env.absolute_path(manifest)).await?);
        }
        let requested = env.absolute_path(&self.output);
        let out = blocking::unblock(move || {
            fs::create_dir_all(&requested)?;
            requested.canonicalize()
        })
        .await
        .map_err(TaskError::operation)?;
        let scratch = out.clone();
        let generator_stage = blocking::unblock(move || tempfile::tempdir_in(scratch))
            .await
            .map_err(TaskError::operation)?;
        let generator = match (&self.generator, &self.generator_manifest) {
            (Some(path), None) => canonical(env.absolute_path(path)).await?,
            (None, Some(path)) => {
                bindings::fixture_generator(
                    ctx,
                    &canonical(env.absolute_path(path)).await?,
                    self.offline,
                    generator_stage.path(),
                )
                .await?
            }
            _ => {
                return Err(TaskError::operation(
                    "Supply a generator executable or its Cargo manifest",
                ));
            }
        };
        let mut artifacts = FixtureArtifacts::default();
        if let Some(ios) = ios {
            let output = out.join("ios");
            self.prepare_ios(ctx, &ios, &dependencies, &generator, &output)
                .await?;
            artifacts.ios = Some(output);
        }
        if let Some(android) = android {
            let output = out.join("android");
            if android.directory().starts_with(&output) {
                return Err(TaskError::operation(
                    "The Android output directory contains the input package",
                ));
            }
            self.prepare_android(ctx, &android, &dependencies, &generator, &output)
                .await?;
            artifacts.android = Some(output);
        }
        Ok(artifacts)
    }

    async fn prepare_ios(
        &self,
        ctx: &TaskContext,
        package: &Package,
        dependencies: &[Package],
        generator: &Path,
        output: &Path,
    ) -> Result<(), TaskError> {
        let target = self
            .ios_target
            .as_deref()
            .or(match std::env::consts::ARCH {
                "aarch64" => Some("aarch64-apple-ios-sim"),
                "x86_64" => Some("x86_64-apple-ios"),
                _ => None,
            })
            .ok_or_else(|| TaskError::operation("Specify an iOS simulator target"))?;
        let mut components = Vec::new();
        for dependency in dependencies {
            components.push(SwiftComponent::load(dependency).await?);
        }
        let application = SwiftComponent::load(package).await?;
        let module = components
            .first()
            .map_or(&application.ffi, |component| &component.ffi);
        // Generated wrappers need imports for types from other Swift modules.
        let imports = components
            .iter()
            .map(|component| component.module.as_str())
            .chain((!components.is_empty()).then_some(module.as_str()))
            .collect::<Vec<_>>();
        let entries = components
            .iter()
            .map(|component| component.binding(&[]))
            .chain([application.binding(&imports)])
            .collect::<Vec<_>>();
        let stage = fixture_stage(output).await?;
        let config = generator_config(
            stage.path(),
            components
                .iter()
                .chain([&application])
                .map(|component| component.package),
        )
        .await?;
        let app = application.package;
        let _cargo = output::lock_target_artifacts(app.target_directory.clone()).await?;
        let (archive, metadata) = apple::fixture_libraries(
            ctx,
            apple::FixtureLibrary {
                manifest: &app.manifest,
                package: &app.id,
                library: &app.library,
                target,
                deployment: &self.ios_deployment,
                profile: &self.ios_profile,
                offline: self.offline,
            },
        )
        .await?;
        swift::RustSwiftFramework {
            project: app.directory(),
            generator,
            generator_config: &config,
            metadata_library: &metadata,
            archive: &archive,
            module,
            bindings: &entries,
            output,
        }
        .run(ctx)
        .await
    }

    async fn prepare_android(
        &self,
        ctx: &TaskContext,
        package: &Package,
        dependencies: &[Package],
        generator: &Path,
        output: &Path,
    ) -> Result<(), TaskError> {
        let stage = fixture_stage(output).await?;
        let config = generator_config(stage.path(), dependencies.iter().chain([package])).await?;
        let products = stage.path().join("products");
        let libraries = products.join("jniLibs");
        let arguments: &[&str] = if self.offline { &["--offline"] } else { &[] };
        android::build_at(
            ctx,
            package.directory(),
            &[android::Library {
                package: &package.id,
                library: &package.library,
                arguments,
                destinations: vec![libraries.clone()],
            }],
        )
        .await?;
        ctx.exec(
            bindings::generate_command(
                package.directory(),
                generator,
                &libraries
                    .join("arm64-v8a")
                    .join(format!("lib{}.so", package.library)),
                "kotlin",
                &products.join("kotlin"),
            )
            .args(["--metadata-no-deps", "--crate", &package.library])
            .arg("--config")
            .arg(config),
        )
        .await?;
        let output = output.to_owned();
        let locks = parent(&output)?.to_owned();
        blocking::unblock(move || {
            staging::replace(&products, &output, &locks)?;
            stage.close()
        })
        .await
        .map_err(TaskError::operation)
    }
}

/// Hold a prepared directory stable while the caller copies its artifacts.
///
/// # Errors
/// Returns errors from the output directory or its lock file.
pub async fn lock_prepared(output: &Path) -> Result<fs::File, TaskError> {
    let directory = output.to_owned();
    let locks = parent(output)?.to_owned();
    blocking::unblock(move || staging::lock(&directory, &locks))
        .await
        .map_err(TaskError::operation)
}

/// Copy a prepared fixture into a staging directory while its output is locked.
///
/// # Errors
/// Returns errors from locking or copying files.
pub async fn copy_prepared(source: &Path, destination: &Path) -> Result<(), TaskError> {
    let _lock = lock_prepared(source).await?;
    let source = source.to_owned();
    let destination = destination.to_owned();
    blocking::unblock(move || bindings::copy_directory(&source, &destination))
        .await
        .map_err(TaskError::operation)
}

async fn generator_config<'a>(
    stage: &Path,
    packages: impl IntoIterator<Item = &'a Package>,
) -> Result<PathBuf, TaskError> {
    let mut roots = BTreeMap::new();
    for package in packages {
        if roots
            .insert(package.library.clone(), package.directory().to_owned())
            .is_some()
        {
            return Err(TaskError::operation(format!(
                "Duplicate UniFFI component {}",
                package.library
            )));
        }
    }
    let config = BTreeMap::from([("crate-roots", roots)]);
    let config = toml::to_string(&config).map_err(TaskError::operation)?;
    let path = stage.join("bindings.toml");
    let file = path.clone();
    blocking::unblock(move || fs::write(file, config))
        .await
        .map_err(TaskError::operation)?;
    Ok(path)
}

async fn canonical(path: PathBuf) -> Result<PathBuf, TaskError> {
    blocking::unblock(move || path.canonicalize())
        .await
        .map_err(TaskError::operation)
}

fn parent(path: &Path) -> Result<&Path, TaskError> {
    path.parent().ok_or_else(|| {
        TaskError::operation(format!("Missing parent directory for {}", path.display()))
    })
}

async fn selected(
    ctx: &TaskContext,
    env: &NativeBuildEnv,
    selected: bool,
    manifest: Option<&PathBuf>,
    platform: &str,
) -> Result<Option<Package>, TaskError> {
    if !selected {
        return Ok(None);
    }
    let manifest = manifest
        .ok_or_else(|| TaskError::operation(format!("Specify the {platform} package manifest")))?;
    Package::load(ctx, env.absolute_path(manifest))
        .await
        .map(Some)
}

async fn fixture_stage(output: &Path) -> Result<tempfile::TempDir, TaskError> {
    let parent = parent(output)?.to_owned();
    blocking::unblock(move || {
        fs::create_dir_all(&parent)?;
        tempfile::tempdir_in(parent)
    })
    .await
    .map_err(TaskError::operation)
}

pub(super) async fn command(ctx: TaskContext, args: FixtureBuild) -> Result<(), TaskError> {
    let artifacts = args.run(&ctx).await?;
    let json = serde_json::to_string(&artifacts).map_err(TaskError::operation)?;
    println!("{json}");
    Ok(())
}

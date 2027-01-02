//! Prepare a Worker build from a verified source directory.

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::wrangler::{
    prepare_wrangler_output, WranglerOutputLimits,
};
use foundation_deployment_cloudflare::deploy::{
    Binding, CommandRunner, CommandSpec, DeployError, DeploymentPlan, DoMigration,
    FoundationCloudflareDeployer, PreparedWorkerBundle, PreparedWorkerModule, WorkerModuleKind,
};
use foundation_nativeapis::native::vfs::{
    native_fs::{NativeFile, NativeStagingDirectory},
    NativeFs,
};
use foundation_nativeapis::shared::vfs::{AsyncVfsFile, OpenMode};
use sha2::{Digest, Sha256};

use crate::shared::error::SandboxError;
use crate::shared::guest_deploy::WorkloadMember;
use crate::shared::ids::SandboxId;
use crate::shared::sandboxfile::{BaseRef, Sandboxfile, StepKind, WorkerBase};
use crate::shared::worker_workload::{
    WorkerPublicationTarget, WorkerWorkload, WorkerWorkloadModule,
};
use crate::shared::BoxByteStream;

/// Verified modules with custody of their private directory.
pub struct PreparedWorkloadModules {
    /// Verified build output for publication.
    pub bundle: PreparedWorkerBundle,
    stage: NativeStagingDirectory,
    pub(super) tool: WorkerBase,
    pub(super) script_name: Option<String>,
    pub(super) compatibility_date: String,
    pub(super) bindings: Vec<Binding>,
    pub(super) migrations: Vec<DoMigration>,
}

/// Verified metadata for staging prepared modules.
pub struct DescribedWorkloadModules {
    /// The source and per-module digests.
    pub manifest: WorkerWorkload,
    /// The byte length and digest of the ordered module stream.
    pub archive: WorkloadMember,
}

impl PreparedWorkloadModules {
    /// Returns the explicit Cloudflare Worker script name when the recipe declares `NAME`.
    #[must_use]
    pub fn script_name(&self) -> Option<&str> {
        self.script_name.as_deref()
    }

    /// Returns the parsed Worker bindings carried by this prepared build.
    #[must_use]
    pub fn bindings(&self) -> &[Binding] {
        &self.bindings
    }

    /// Returns the parsed Durable Object migrations carried by this prepared build.
    #[must_use]
    pub fn migrations(&self) -> &[DoMigration] {
        &self.migrations
    }

    /// Open one ordered byte stream through the prepared module set.
    /// The stream retains the private build output until readers finish.
    pub fn bytes(&self, files: &NativeFs, chunk: NonZeroUsize) -> BoxByteStream {
        let files = files.with_staging_lifetime(&self.stage);
        let paths = self
            .bundle
            .modules
            .iter()
            .map(|module| module.path.clone())
            .collect::<Vec<_>>();
        let state = (files, paths.into_iter(), None::<(NativeFile, u64)>);
        Box::pin(futures::stream::try_unfold(
            state,
            move |(files, mut paths, mut current)| async move {
                loop {
                    let (file, offset) = if let Some(current) = current.take() {
                        current
                    } else {
                        let Some(path) = paths.next() else {
                            return Ok(None);
                        };
                        let file = files
                            .open_path_async(path, OpenMode::Read)
                            .await
                            .map_err(|_| SandboxError::StreamLost)?;
                        (file, 0)
                    };
                    let data = file
                        .read_at_async(chunk.get(), offset)
                        .await
                        .map_err(|_| SandboxError::StreamLost)?;
                    if !data.is_empty() {
                        let offset = offset
                            .checked_add(data.len() as u64)
                            .ok_or(SandboxError::StreamLost)?;
                        return Ok(Some((data, (files, paths, Some((file, offset))))));
                    }
                }
            },
        ))
    }

    /// Bind the module bytes to the exact source snapshot and build selector.
    ///
    /// # Errors
    /// Reports failed reads, invalid identities and limits exceeded by the output.
    pub async fn describe(
        &self,
        files: &NativeFs,
        target: WorkerPublicationTarget,
        source_sha256: String,
        recipe: &[u8],
        limits: WranglerOutputLimits,
    ) -> Result<DescribedWorkloadModules, DeployError> {
        let invalid_recipe = || DeployError::InvalidPlan {
            field: "Sandboxfile".into(),
            reason: "the source recipe does not select the prepared build tool".into(),
        };
        let source = std::str::from_utf8(recipe).map_err(|_| invalid_recipe())?;
        let parsed = Sandboxfile::parse(source).map_err(|_| invalid_recipe())?;
        if self.tool != target.tool || !parsed
            .steps
            .iter()
            .any(|step| matches!(&step.kind, StepKind::From(BaseRef::Worker(tool)) if tool == &target.tool))
        {
            return Err(invalid_recipe());
        }
        let files = files.with_staging_lifetime(&self.stage);
        let mut remaining = limits.max_artifact_bytes;
        let mut aggregate = Sha256::new();
        let mut modules = Vec::with_capacity(self.bundle.modules.len());
        for module in &self.bundle.modules {
            let artifact = describe_module(
                &files,
                &module.path,
                limits.max_part_bytes.min(remaining),
                limits.read_chunk_bytes.get(),
                &mut aggregate,
            )
            .await?;
            remaining -= artifact.length;
            modules.push(WorkerWorkloadModule {
                name: module.name.clone(),
                content_type: module.kind.content_type().into(),
                artifact,
            });
        }
        let manifest = WorkerWorkload {
            project: target.project,
            name: target.name,
            script_name: self.script_name.clone(),
            tool: target.tool,
            source_sha256,
            sandboxfile_sha256: format!("{:x}", Sha256::digest(recipe)),
            main_module: self.bundle.main_module.clone(),
            modules,
        };
        manifest
            .validate(
                limits.max_part_bytes,
                limits.max_artifact_bytes,
                limits.max_modules,
            )
            .map_err(|error| DeployError::InvalidPlan {
                field: "worker.modules".into(),
                reason: error.to_string(),
            })?;
        Ok(DescribedWorkloadModules {
            manifest,
            archive: WorkloadMember {
                length: limits.max_artifact_bytes - remaining,
                sha256: format!("{:x}", aggregate.finalize()),
            },
        })
    }
}

async fn describe_module(
    files: &NativeFs,
    path: &Path,
    maximum: u64,
    chunk: usize,
    aggregate: &mut Sha256,
) -> Result<WorkloadMember, DeployError> {
    let file = files
        .open_path_async(path.to_path_buf(), OpenMode::Read)
        .await
        .map_err(|_| file_error())?;
    let mut hash = Sha256::new();
    let mut length = 0_u64;
    loop {
        let count = usize::try_from((maximum - length).saturating_add(1))
            .unwrap_or(usize::MAX)
            .min(chunk);
        let bytes = file
            .read_at_async(count, length)
            .await
            .map_err(|_| file_error())?;
        if bytes.is_empty() {
            break;
        }
        let read = bytes.len() as u64;
        if read > maximum - length {
            return Err(DeployError::InvalidPlan {
                field: "worker.modules".into(),
                reason: "the module bytes exceed the build output limit".into(),
            });
        }
        length += read;
        hash.update(&bytes);
        aggregate.update(bytes);
    }
    Ok(WorkloadMember {
        length,
        sha256: format!("{:x}", hash.finalize()),
    })
}

/// Build a Rust Worker using the selected Ewe deployment crate.
/// The configured entry is relative to a private source snapshot.
///
/// # Errors
/// Reports unavailable tool versions, invalid entry paths and build errors.
pub async fn prepare_ewe_project(
    ctx: &Ctx,
    commands: &dyn CommandRunner,
    project: &Path,
    staging: &Path,
    plan: &DeploymentPlan,
    version: &str,
    limits: WranglerOutputLimits,
) -> Result<PreparedWorkloadModules, DeployError> {
    if version != FoundationCloudflareDeployer::VERSION {
        return Err(DeployError::Build {
            step: "select the pinned Ewe Cloudflare version".into(),
            code: None,
            message: "the project requires a different Ewe Cloudflare version".into(),
        });
    }
    let main = plan.worker.main.as_path();
    if !main.starts_with("build")
        || main
            .components()
            .any(|part| !matches!(part, std::path::Component::Normal(_)))
        || !matches!(
            main.extension().and_then(std::ffi::OsStr::to_str),
            Some("js" | "mjs")
        )
    {
        return Err(DeployError::InvalidPlan {
            field: "worker.main".into(),
            reason: "the Rust Worker must declare a JavaScript entry inside build/".into(),
        });
    }
    let mut worker = plan.worker.clone();
    worker.main = project.join(main);
    FoundationCloudflareDeployer::new()
        .prepare_worker(commands, &worker, project)
        .await?;
    let (directory, stage, files) = private_module_directory(ctx, staging).await?;
    let output = project.join("build");
    let modules = copy_rust_modules(&files, &output, &directory, limits).await?;
    let main_module = main
        .strip_prefix("build")
        .map_err(|_| file_error())?
        .to_str()
        .ok_or_else(file_error)?
        .replace('\\', "/");
    Ok(PreparedWorkloadModules {
        bundle: PreparedWorkerBundle {
            main_module,
            modules,
        },
        stage,
        tool: WorkerBase::Ewe(version.to_owned()),
        script_name: None,
        compatibility_date: plan.worker.compatibility_date.clone(),
        bindings: plan.bindings.clone(),
        migrations: plan.migrations.clone(),
    })
}

async fn copy_rust_modules(
    files: &NativeFs,
    source: &Path,
    target: &Path,
    limits: WranglerOutputLimits,
) -> Result<Vec<PreparedWorkerModule>, DeployError> {
    let mut pending = vec![source.to_path_buf()];
    let mut modules = Vec::new();
    let mut remaining = limits.max_artifact_bytes;
    while let Some(directory) = pending.pop() {
        for path in files
            .list_paths_async(directory)
            .await
            .map_err(|_| file_error())?
        {
            let metadata = files
                .inspect_path_async(path.clone())
                .await
                .map_err(|_| file_error())?;
            if metadata.is_dir() {
                pending.push(path);
                continue;
            }
            if !metadata.is_file() {
                continue;
            }
            let kind = match path.extension().and_then(std::ffi::OsStr::to_str) {
                Some("js" | "mjs") => WorkerModuleKind::EsModule,
                Some("wasm") => WorkerModuleKind::Wasm,
                _ => continue,
            };
            if modules.len() == limits.max_modules
                || metadata.len() > limits.max_part_bytes.min(remaining)
            {
                return Err(DeployError::InvalidPlan {
                    field: "worker.modules".into(),
                    reason: "the Rust Worker output exceeds the build limits".into(),
                });
            }
            remaining -= metadata.len();
            let name = path.strip_prefix(source).map_err(|_| file_error())?;
            let clone = target.join(name);
            if let Some(parent) = clone.parent() {
                files
                    .create_directory_tree_async(parent.to_path_buf(), 0o700)
                    .await
                    .map_err(|_| file_error())?;
            }
            files
                .clone_path_async(path.clone(), clone.clone())
                .await
                .map_err(|_| file_error())?;
            modules.push(PreparedWorkerModule {
                name: name.to_str().ok_or_else(file_error)?.replace('\\', "/"),
                kind,
                path: clone,
            });
        }
    }
    modules.sort_by(|first, second| first.name.cmp(&second.name));
    Ok(modules)
}

async fn private_module_directory(
    ctx: &Ctx,
    staging: &Path,
) -> Result<(PathBuf, NativeStagingDirectory, NativeFs), DeployError> {
    let files = ctx
        .get::<NativeFs>()
        .ok_or_else(|| DeployError::HostNotConfigured {
            entry: "Worker build filesystem".into(),
        })?;
    let directory = staging.join(format!("worker-build-{}", SandboxId::generate(ctx)));
    let stage = files
        .create_staging_directory_async(directory.clone(), 0o700)
        .await
        .map_err(|_| file_error())?;
    let files = files.with_staging_lifetime(&stage);
    Ok((directory, stage, files))
}

/// Use the exact local Wrangler tool to produce modules without publishing.
/// The supplied project must be the private source snapshot described in the build claim.
/// # Errors
/// Reports a missing tool version, invalid build artifact, filesystem error, or failed build.
pub async fn prepare_wrangler_project(
    ctx: &Ctx,
    commands: &dyn CommandRunner,
    project: &Path,
    staging: &Path,
    plan: &DeploymentPlan,
    version: &str,
    limits: WranglerOutputLimits,
) -> Result<PreparedWorkloadModules, DeployError> {
    let installed = commands
        .run(wrangler_command(project, vec!["--version".into()]))
        .await?;
    if installed.code != 0 || installed.stdout.trim() != version {
        return Err(DeployError::Build {
            step: "select the pinned Wrangler version".into(),
            code: Some(installed.code),
            message: "the project requires a different Wrangler version".into(),
        });
    }
    let (directory, stage, files) = private_module_directory(ctx, staging).await?;
    let upload = directory.join("worker.multipart");
    let out = directory.join("out");
    let modules = directory.join("modules");
    files
        .create_directory_tree_async(modules.clone(), 0o700)
        .await
        .map_err(|_| file_error())?;
    run_wrangler(commands, project, &out, &upload).await?;
    let bundle = prepare_wrangler_output(&upload, &modules, plan, limits).await?;
    Ok(PreparedWorkloadModules {
        bundle,
        stage,
        tool: WorkerBase::Wrangler(version.to_owned()),
        script_name: None,
        compatibility_date: plan.worker.compatibility_date.clone(),
        bindings: plan.bindings.clone(),
        migrations: plan.migrations.clone(),
    })
}

async fn run_wrangler(
    commands: &dyn CommandRunner,
    project: &Path,
    out: &Path,
    upload: &Path,
) -> Result<(), DeployError> {
    let result = commands
        .run(wrangler_command(
            project,
            vec![
                "deploy".into(),
                "--dry-run".into(),
                "--containers-rollout".into(),
                "none".into(),
                "--outdir".into(),
                path_argument(out)?,
                "--outfile".into(),
                path_argument(upload)?,
            ],
        ))
        .await?;
    if result.code != 0 {
        return Err(DeployError::Build {
            step: "prepare the Wrangler workload".into(),
            code: Some(result.code),
            message: "Wrangler could not build the project modules".into(),
        });
    }
    Ok(())
}

fn path_argument(path: &Path) -> Result<String, DeployError> {
    path.to_str().map(str::to_owned).ok_or_else(file_error)
}

fn wrangler_command(project: &Path, args: Vec<String>) -> CommandSpec {
    CommandSpec {
        program: "wrangler".into(),
        args,
        cwd: Some(PathBuf::from(project)),
        stdin: None,
    }
}

fn file_error() -> DeployError {
    DeployError::Io {
        op: "stage the Worker build".into(),
        message: "cannot use the private Worker build directory".into(),
    }
}

#[cfg(feature = "workload-client")]
mod snapshot;

#[cfg(feature = "workload-client")]
pub use snapshot::build_project_worker;

//! Build one pinned Worker from a private project snapshot.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::wrangler::WranglerOutputLimits;
use foundation_deployment_cloudflare::deploy::{
    Binding, CommandRunner, DeployError, DeploymentPlan, DoMigration, WorkerDeployment,
};
use foundation_nativeapis::native::vfs::NativeFs;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::native::workload::PreparedWorkerUpload;
use crate::shared::limits::SandboxLimits;
use crate::shared::sandboxfile::WorkerBase;
use crate::shared::worker_workload::WorkerPublicationTarget;

use super::{
    describe_module, file_error, prepare_ewe_project, prepare_wrangler_project,
    private_module_directory,
};

#[derive(Deserialize)]
struct WorkerSettings {
    main: PathBuf,
    compatibility_date: String,
    #[serde(default)]
    durable_objects: Option<DurableObjectsSettings>,
    #[serde(default)]
    migrations: Vec<MigrationSettings>,
}

#[derive(Deserialize)]
struct DurableObjectsSettings {
    #[serde(default)]
    bindings: Vec<DurableObjectBindingSettings>,
}

#[derive(Deserialize)]
struct DurableObjectBindingSettings {
    name: String,
    class_name: String,
    #[serde(default)]
    script_name: Option<String>,
}

#[derive(Deserialize)]
struct MigrationSettings {
    tag: String,
    #[serde(default)]
    new_classes: Vec<String>,
    #[serde(default)]
    new_sqlite_classes: Vec<String>,
    #[serde(default)]
    deleted_classes: Vec<String>,
    #[serde(default)]
    renamed_classes: Vec<RenamedClassSettings>,
}

#[derive(Deserialize)]
struct RenamedClassSettings {
    from: String,
    to: String,
}

fn parse_durable_object_bindings(
    settings: Option<DurableObjectsSettings>,
) -> Result<Vec<Binding>, DeployError> {
    let Some(durable_objects) = settings else {
        return Ok(Vec::new());
    };
    let mut bindings = Vec::with_capacity(durable_objects.bindings.len());
    for entry in durable_objects.bindings {
        if entry
            .script_name
            .as_deref()
            .is_some_and(|name| !name.trim().is_empty())
        {
            return Err(DeployError::InvalidPlan {
                field: "durable_objects.bindings.script_name".into(),
                reason: "cross-script Durable Object bindings are not supported".into(),
            });
        }
        bindings.push(Binding::DurableObject {
            name: entry.name,
            class_name: entry.class_name,
        });
    }
    Ok(bindings)
}

fn parse_migrations(entries: Vec<MigrationSettings>) -> Result<Vec<DoMigration>, DeployError> {
    let mut migrations = Vec::with_capacity(entries.len());
    for entry in entries {
        if !entry.new_classes.is_empty() {
            return Err(DeployError::InvalidPlan {
                field: "migrations.new_classes".into(),
                reason: "use new_sqlite_classes for Durable Object migrations".into(),
            });
        }
        if !entry.deleted_classes.is_empty() {
            return Err(DeployError::InvalidPlan {
                field: "migrations.deleted_classes".into(),
                reason: "deleted_classes migrations are not supported".into(),
            });
        }
        let renamed_classes = entry
            .renamed_classes
            .into_iter()
            .map(|item| (item.from, item.to))
            .collect();
        migrations.push(DoMigration {
            tag: entry.tag,
            new_sqlite_classes: entry.new_sqlite_classes,
            renamed_classes,
        });
    }
    Ok(migrations)
}

/// Copy the authored project and build the exact selected Worker modules.
///
/// # Errors
/// Reports a missing file, invalid source, limit failure or failed build.
pub async fn build_project_worker(
    ctx: &Ctx,
    commands: Arc<dyn CommandRunner>,
    project: &Path,
    staging: &Path,
    target: WorkerPublicationTarget,
    limits: SandboxLimits,
) -> Result<PreparedWorkerUpload, DeployError> {
    let (snapshot, custody, files) = private_module_directory(ctx, staging).await?;
    let build_limits = WranglerOutputLimits::default();
    let source_sha256 = copy_project(&files, project, &snapshot, &limits, build_limits).await?;
    let recipe = read_small(
        &files,
        snapshot.join("Sandboxfile"),
        limits.max_message_bytes,
    )
    .await?;
    let settings = read_small(
        &files,
        snapshot.join("wrangler.toml"),
        limits.max_message_bytes,
    )
    .await?;
    let settings = std::str::from_utf8(&settings).map_err(|_| invalid_configuration())?;
    let settings: WorkerSettings = toml::from_str(settings).map_err(|_| invalid_configuration())?;
    let main = match &target.tool {
        WorkerBase::Ewe(_) => settings.main,
        WorkerBase::Wrangler(_) => settings
            .main
            .file_name()
            .map(PathBuf::from)
            .ok_or_else(invalid_configuration)?,
    };
    let bindings = parse_durable_object_bindings(settings.durable_objects)?;
    let migrations = parse_migrations(settings.migrations)?;
    let plan = DeploymentPlan {
        worker: WorkerDeployment {
            name: target.name.to_string(),
            main,
            compatibility_date: settings.compatibility_date,
            cpu_ms: None,
        },
        bindings,
        migrations,
        containers: Vec::new(),
        routes: Vec::new(),
        secrets: Vec::new(),
    };
    let prepared = match &target.tool {
        WorkerBase::Ewe(version) => {
            prepare_ewe_project(
                ctx,
                &*commands,
                &snapshot,
                staging,
                &plan,
                version,
                build_limits,
            )
            .await?
        }
        WorkerBase::Wrangler(version) => {
            prepare_wrangler_project(
                ctx,
                &*commands,
                &snapshot,
                staging,
                &plan,
                version,
                build_limits,
            )
            .await?
        }
    };
    let described = prepared
        .describe(&files, target, source_sha256, &recipe, build_limits)
        .await?;
    let bytes = prepared.bytes(&files, build_limits.read_chunk_bytes);
    drop(custody);
    Ok(PreparedWorkerUpload {
        manifest: described.manifest,
        archive: described.archive,
        bytes,
        modules: prepared,
    })
}

async fn read_small(files: &NativeFs, path: PathBuf, limit: usize) -> Result<Vec<u8>, DeployError> {
    let limit = limit as u64;
    let data = files
        .read_file_prefix_async(path, limit.saturating_add(1))
        .await
        .map_err(|_| file_error())?;
    if data.len() as u64 > limit {
        return Err(invalid_configuration());
    }
    Ok(data)
}

async fn copy_project(
    files: &NativeFs,
    project: &Path,
    destination: &Path,
    limits: &SandboxLimits,
    io_limits: WranglerOutputLimits,
) -> Result<String, DeployError> {
    let mut pending = vec![project.to_path_buf()];
    let mut hash = Sha256::new();
    let mut entries = limits.max_unpack_entries;
    let mut bytes = limits.max_unpack_bytes;
    while let Some(directory) = pending.pop() {
        let mut paths = files
            .list_paths_async(directory)
            .await
            .map_err(|_| file_error())?;
        paths.sort();
        for path in paths {
            let relative = path.strip_prefix(project).map_err(|_| file_error())?;
            if relative.components().count() == 1
                && relative.to_str().is_some_and(|name| {
                    matches!(
                        name,
                        ".git" | "build" | "dist" | "target" | "node_modules" | ".wrangler"
                    )
                })
            {
                continue;
            }
            let name = relative
                .to_str()
                .ok_or_else(invalid_configuration)?
                .replace('\\', "/");
            if entries == 0 || name.len() > limits.max_unpack_path_bytes {
                return Err(invalid_configuration());
            }
            entries -= 1;
            let metadata = files
                .inspect_path_async(path.clone())
                .await
                .map_err(|_| file_error())?;
            let target = destination.join(relative);
            hash.update((name.len() as u64).to_le_bytes());
            hash.update(name.as_bytes());
            if metadata.is_dir() {
                hash.update([0]);
                files
                    .create_directory_tree_async(target, 0o700)
                    .await
                    .map_err(|_| file_error())?;
                pending.push(path);
            } else if metadata.is_file() && metadata.len() <= bytes {
                files
                    .clone_path_async(path, target.clone())
                    .await
                    .map_err(|_| file_error())?;
                let signed = describe_module(
                    files,
                    &target,
                    bytes,
                    io_limits.read_chunk_bytes.get(),
                    &mut Sha256::new(),
                )
                .await?;
                bytes -= signed.length;
                hash.update([1]);
                hash.update(signed.length.to_le_bytes());
                hash.update(signed.sha256);
            } else {
                return Err(invalid_configuration());
            }
        }
    }
    Ok(format!("{:x}", hash.finalize()))
}

fn invalid_configuration() -> DeployError {
    DeployError::InvalidPlan {
        field: "Worker project".into(),
        reason: "the source snapshot or Wrangler configuration is invalid".into(),
    }
}

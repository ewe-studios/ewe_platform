//! Build one pinned Worker from a private project snapshot.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::wrangler::WranglerOutputLimits;
use foundation_deployment_cloudflare::deploy::{
    validate, Binding, CommandRunner, DeployError, DeploymentPlan, DoMigration, WorkerDeployment,
};
use foundation_nativeapis::native::vfs::NativeFs;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::native::workload::PreparedWorkerUpload;
use crate::shared::limits::SandboxLimits;
use crate::shared::sandboxfile::{
    is_valid_worker_script_name, D1Bind, DurableObjectBind, DurableObjectMigrate,
    EweCloudflareConfig, EweCloudflareInlineConfig, MigrationKind, Sandboxfile, SendEmailBind,
    ServiceBind, WorkerBase,
};
use crate::shared::worker_workload::WorkerPublicationTarget;

use super::{
    describe_module, file_error, prepare_ewe_project, prepare_wrangler_project,
    private_module_directory,
};

#[derive(Deserialize)]
struct CloudflareWorkerConfig {
    #[serde(default)]
    name: Option<String>,
    main: PathBuf,
    compatibility_date: String,
    #[serde(default)]
    cpu_ms: Option<u32>,
    #[serde(default)]
    vars: BTreeMap<String, toml::Value>,
    #[serde(default)]
    bindings: Vec<Binding>,
    #[serde(default)]
    d1_databases: Vec<D1DatabaseBindingSettings>,
    #[serde(default)]
    services: Vec<ServiceBindingSettings>,
    #[serde(default)]
    send_email: Vec<SendEmailBindingSettings>,
    #[serde(default)]
    migrations: Vec<MigrationSettings>,
}

#[derive(Deserialize)]
struct WorkerSettings {
    main: PathBuf,
    compatibility_date: String,
    #[serde(default)]
    vars: BTreeMap<String, toml::Value>,
    #[serde(default)]
    durable_objects: Option<DurableObjectsSettings>,
    #[serde(default)]
    d1_databases: Vec<D1DatabaseBindingSettings>,
    #[serde(default)]
    services: Vec<ServiceBindingSettings>,
    #[serde(default)]
    send_email: Vec<SendEmailBindingSettings>,
    #[serde(default)]
    migrations: Vec<MigrationSettings>,
}

#[derive(Deserialize)]
struct D1DatabaseBindingSettings {
    binding: String,
    #[serde(default)]
    database_name: Option<String>,
    database_id: String,
}

#[derive(Deserialize)]
struct ServiceBindingSettings {
    binding: String,
    service: String,
    #[serde(default)]
    environment: Option<String>,
}

#[derive(Deserialize)]
struct SendEmailBindingSettings {
    name: String,
    #[serde(default)]
    destination_address: Option<String>,
    #[serde(default)]
    allowed_destination_addresses: Vec<String>,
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

fn parse_var_bindings(vars: BTreeMap<String, toml::Value>) -> Result<Vec<Binding>, DeployError> {
    let mut bindings = Vec::with_capacity(vars.len());
    for (name, raw) in vars {
        if name.trim().is_empty() || name != name.trim() {
            return Err(DeployError::InvalidPlan {
                field: "vars".into(),
                reason: "each Worker variable name must be non-empty without outer whitespace"
                    .into(),
            });
        }
        let value = match raw {
            toml::Value::String(text) => text,
            toml::Value::Integer(number) => number.to_string(),
            toml::Value::Float(number) => number.to_string(),
            toml::Value::Boolean(flag) => flag.to_string(),
            _ => {
                return Err(DeployError::InvalidPlan {
                    field: format!("vars.{name}"),
                    reason:
                        "Worker [vars] entries must be string, integer, float, or boolean values"
                            .into(),
                });
            }
        };
        bindings.push(Binding::PlainText { name, value });
    }
    Ok(bindings)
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

fn parse_d1_bindings(entries: Vec<D1DatabaseBindingSettings>) -> Result<Vec<Binding>, DeployError> {
    let mut bindings = Vec::with_capacity(entries.len());
    for entry in entries {
        if entry.binding.trim().is_empty() || entry.binding != entry.binding.trim() {
            return Err(DeployError::InvalidPlan {
                field: "d1_databases.binding".into(),
                reason: "each D1 binding name must be non-empty without outer whitespace".into(),
            });
        }
        if entry.database_id.trim().is_empty() || entry.database_id != entry.database_id.trim() {
            return Err(DeployError::InvalidPlan {
                field: "d1_databases.database_id".into(),
                reason: "each D1 database_id must be non-empty without outer whitespace".into(),
            });
        }
        if let Some(name) = entry.database_name.as_deref() {
            if name.trim().is_empty() {
                return Err(DeployError::InvalidPlan {
                    field: "d1_databases.database_name".into(),
                    reason: "D1 database_name cannot be empty when set".into(),
                });
            }
            tracing::debug!(
                binding = %entry.binding,
                database_name = %name,
                "parsed Cloudflare D1 database binding"
            );
        }
        bindings.push(Binding::D1 {
            name: entry.binding,
            database_id: entry.database_id,
        });
    }
    Ok(bindings)
}

fn parse_service_bindings(entries: Vec<ServiceBindingSettings>) -> Result<Vec<Binding>, DeployError> {
    let mut bindings = Vec::with_capacity(entries.len());
    for entry in entries {
        if entry.binding.trim().is_empty() || entry.binding != entry.binding.trim() {
            return Err(DeployError::InvalidPlan {
                field: "services.binding".into(),
                reason: "each service binding name must be non-empty without outer whitespace"
                    .into(),
            });
        }
        if entry.service.trim().is_empty() || entry.service != entry.service.trim() {
            return Err(DeployError::InvalidPlan {
                field: "services.service".into(),
                reason: "each service target name must be non-empty without outer whitespace"
                    .into(),
            });
        }
        if let Some(environment) = entry.environment.as_deref() {
            if environment.trim().is_empty() {
                return Err(DeployError::InvalidPlan {
                    field: "services.environment".into(),
                    reason: "service binding environment cannot be empty when set".into(),
                });
            }
            tracing::debug!(
                binding = %entry.binding,
                service = %entry.service,
                environment = %environment,
                "parsed Cloudflare Worker service binding"
            );
        }
        bindings.push(Binding::Service {
            name: entry.binding,
            service: entry.service,
        });
    }
    Ok(bindings)
}

fn parse_inline_d1_bindings(entries: Vec<D1Bind>) -> Result<Vec<Binding>, DeployError> {
    let mut bindings = Vec::with_capacity(entries.len());
    for entry in entries {
        if entry.name.trim().is_empty() || entry.database_id.trim().is_empty() {
            return Err(DeployError::InvalidPlan {
                field: "d1_databases".into(),
                reason: "each inline D1 binding requires a non-empty name and database_id".into(),
            });
        }
        bindings.push(Binding::D1 {
            name: entry.name,
            database_id: entry.database_id,
        });
    }
    Ok(bindings)
}

fn parse_inline_service_bindings(entries: Vec<ServiceBind>) -> Result<Vec<Binding>, DeployError> {
    let mut bindings = Vec::with_capacity(entries.len());
    for entry in entries {
        if entry.name.trim().is_empty() || entry.service.trim().is_empty() {
            return Err(DeployError::InvalidPlan {
                field: "services".into(),
                reason: "each inline service binding requires a non-empty name and service".into(),
            });
        }
        bindings.push(Binding::Service {
            name: entry.name,
            service: entry.service,
        });
    }
    Ok(bindings)
}

fn parse_send_email_bindings(entries: Vec<SendEmailBindingSettings>) -> Vec<Binding> {
    entries
        .into_iter()
        .map(|entry| Binding::SendEmail {
            name: entry.name,
            destination_address: entry.destination_address,
            allowed_destination_addresses: entry.allowed_destination_addresses,
        })
        .collect()
}

fn parse_inline_send_email_bindings(entries: Vec<SendEmailBind>) -> Vec<Binding> {
    entries
        .into_iter()
        .map(|entry| Binding::SendEmail {
            name: entry.name,
            destination_address: entry.destination_address,
            allowed_destination_addresses: entry.allowed_destination_addresses,
        })
        .collect()
}

fn parse_inline_var_bindings(
    vars: BTreeMap<String, String>,
) -> Result<Vec<Binding>, DeployError> {
    let mut bindings = Vec::with_capacity(vars.len());
    for (name, value) in vars {
        if name.trim().is_empty() || name != name.trim() {
            return Err(DeployError::InvalidPlan {
                field: "vars".into(),
                reason: "each Worker variable name must be non-empty without outer whitespace"
                    .into(),
            });
        }
        bindings.push(Binding::PlainText { name, value });
    }
    Ok(bindings)
}

fn parse_inline_bindings(entries: Vec<DurableObjectBind>) -> Result<Vec<Binding>, DeployError> {
    let mut bindings = Vec::with_capacity(entries.len());
    for entry in entries {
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

fn parse_inline_migrations(
    entries: Vec<DurableObjectMigrate>,
) -> Result<Vec<DoMigration>, DeployError> {
    let mut migrations = Vec::with_capacity(entries.len());
    for entry in entries {
        match entry.kind {
            MigrationKind::Sqlite => {
                migrations.push(DoMigration {
                    tag: entry.tag,
                    new_sqlite_classes: entry.classes,
                    renamed_classes: Vec::new(),
                });
            }
            MigrationKind::Class => {
                return Err(DeployError::InvalidPlan {
                    field: "migrations.new_classes".into(),
                    reason: "use new_sqlite_classes for Durable Object migrations".into(),
                });
            }
        }
    }
    Ok(migrations)
}

async fn load_wrangler_plan(
    files: &NativeFs,
    snapshot: &Path,
    target: &WorkerPublicationTarget,
    limit: usize,
) -> Result<DeploymentPlan, DeployError> {
    let settings = read_small(files, snapshot.join("wrangler.toml"), limit).await?;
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
    let mut bindings = parse_durable_object_bindings(settings.durable_objects)?;
    bindings.extend(parse_d1_bindings(settings.d1_databases)?);
    bindings.extend(parse_service_bindings(settings.services)?);
    bindings.extend(parse_send_email_bindings(settings.send_email));
    bindings.extend(parse_var_bindings(settings.vars)?);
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
    validate(&plan)?;
    Ok(plan)
}

async fn load_ewe_config_file_plan(
    files: &NativeFs,
    snapshot: &Path,
    config_path: &Path,
    target: &WorkerPublicationTarget,
    limit: usize,
) -> Result<(DeploymentPlan, Option<String>), DeployError> {
    let bytes = read_small(files, snapshot.join(config_path), limit)
        .await
        .map_err(|_| DeployError::InvalidPlan {
            field: config_path.display().to_string(),
            reason: "cannot read the Cloudflare configuration file".into(),
        })?;
    let text = std::str::from_utf8(&bytes).map_err(|_| DeployError::InvalidPlan {
        field: config_path.display().to_string(),
        reason: "the Cloudflare configuration file is not valid UTF-8".into(),
    })?;
    let config: CloudflareWorkerConfig =
        toml::from_str(text).map_err(|error| DeployError::InvalidPlan {
            field: config_path.display().to_string(),
            reason: format!("the Cloudflare configuration file is invalid: {error}"),
        })?;
    let explicit_name = match config.name {
        Some(name) => {
            if !is_valid_worker_script_name(&name) {
                return Err(DeployError::InvalidPlan {
                    field: "name".into(),
                    reason: "Worker script name must use 1 to 63 lowercase letters, digits, or hyphens without outer hyphens".into(),
                });
            }
            Some(name)
        }
        None => None,
    };
    let mut bindings = config.bindings;
    bindings.extend(parse_d1_bindings(config.d1_databases)?);
    bindings.extend(parse_service_bindings(config.services)?);
    bindings.extend(parse_send_email_bindings(config.send_email));
    bindings.extend(parse_var_bindings(config.vars)?);
    let migrations = parse_migrations(config.migrations)?;
    let plan = DeploymentPlan {
        worker: WorkerDeployment {
            name: explicit_name
                .clone()
                .unwrap_or_else(|| target.name.to_string()),
            main: config.main,
            compatibility_date: config.compatibility_date,
            cpu_ms: config.cpu_ms,
        },
        bindings,
        migrations,
        containers: Vec::new(),
        routes: Vec::new(),
        secrets: Vec::new(),
    };
    validate(&plan)?;
    Ok((plan, explicit_name))
}

fn build_ewe_inline_plan(
    inline: EweCloudflareInlineConfig,
    target: &WorkerPublicationTarget,
) -> Result<(DeploymentPlan, Option<String>), DeployError> {
    let explicit_name = match inline.name {
        Some(name) => {
            if !is_valid_worker_script_name(&name) {
                return Err(DeployError::InvalidPlan {
                    field: "Sandboxfile".into(),
                    reason: "Worker script name must use 1 to 63 lowercase letters, digits, or hyphens without outer hyphens".into(),
                });
            }
            Some(name)
        }
        None => None,
    };
    let main = inline.main.ok_or_else(|| DeployError::InvalidPlan {
        field: "Sandboxfile".into(),
        reason: "inline ewe/Cloudflare configuration requires MAIN <relative-path>".into(),
    })?;
    let compatibility_date = inline
        .compatibility_date
        .ok_or_else(|| DeployError::InvalidPlan {
            field: "Sandboxfile".into(),
            reason: "inline ewe/Cloudflare configuration requires COMPATIBILITY_DATE <YYYY-MM-DD>"
                .into(),
        })?;
    let mut bindings = parse_inline_bindings(inline.bindings)?;
    bindings.extend(parse_inline_d1_bindings(inline.d1_bindings)?);
    bindings.extend(parse_inline_service_bindings(inline.service_bindings)?);
    bindings.extend(parse_inline_send_email_bindings(inline.send_email_bindings));
    bindings.extend(parse_inline_var_bindings(inline.vars)?);
    let migrations = parse_inline_migrations(inline.migrations)?;
    let plan = DeploymentPlan {
        worker: WorkerDeployment {
            name: explicit_name
                .clone()
                .unwrap_or_else(|| target.name.to_string()),
            main,
            compatibility_date,
            cpu_ms: None,
        },
        bindings,
        migrations,
        containers: Vec::new(),
        routes: Vec::new(),
        secrets: Vec::new(),
    };
    validate(&plan)?;
    Ok((plan, explicit_name))
}

async fn load_ewe_plan(
    files: &NativeFs,
    snapshot: &Path,
    recipe: &[u8],
    target: &WorkerPublicationTarget,
    limit: usize,
) -> Result<(DeploymentPlan, Option<String>), DeployError> {
    let text = std::str::from_utf8(recipe).map_err(|_| DeployError::InvalidPlan {
        field: "Sandboxfile".into(),
        reason: "the Sandboxfile is not valid UTF-8".into(),
    })?;
    let parsed = Sandboxfile::parse(text).map_err(|error| DeployError::InvalidPlan {
        field: "Sandboxfile".into(),
        reason: error.to_string(),
    })?;
    match parsed.ewe_cloudflare_config() {
        Some(EweCloudflareConfig::ConfigFile(path)) => {
            load_ewe_config_file_plan(files, snapshot, &path, target, limit).await
        }
        Some(EweCloudflareConfig::Inline(inline)) => build_ewe_inline_plan(inline, target),
        None => {
            if files
                .inspect_path_async(snapshot.join("wrangler.toml"))
                .await
                .is_ok()
            {
                let plan = load_wrangler_plan(files, snapshot, target, limit).await?;
                Ok((plan, None))
            } else {
                Err(DeployError::InvalidPlan {
                    field: "Sandboxfile".into(),
                    reason:
                        "ewe/Cloudflare requires CONFIG <path> or inline MAIN and COMPATIBILITY_DATE"
                            .into(),
                })
            }
        }
    }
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
    let (plan, explicit_name) = match &target.tool {
        WorkerBase::Ewe(_) => {
            load_ewe_plan(
                &files,
                &snapshot,
                &recipe,
                &target,
                limits.max_message_bytes,
            )
            .await?
        }
        WorkerBase::Wrangler(_) => (
            load_wrangler_plan(&files, &snapshot, &target, limits.max_message_bytes).await?,
            None,
        ),
    };
    let mut prepared = match &target.tool {
        WorkerBase::Ewe(version) => {
            resolve_relative_cargo_paths(&files, project, &snapshot, limits.max_message_bytes)
                .await?;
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
    prepared.script_name = explicit_name;
    let described = prepared
        .describe(&files, target, source_sha256, &recipe, build_limits)
        .await?;
    let chunk =
        std::num::NonZeroUsize::new(limits.chunk_bytes).unwrap_or(build_limits.read_chunk_bytes);
    let bytes = prepared.bytes(&files, chunk);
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

async fn resolve_relative_cargo_paths(
    files: &NativeFs,
    project: &Path,
    snapshot: &Path,
    limit: usize,
) -> Result<(), DeployError> {
    let manifest_path = snapshot.join("Cargo.toml");
    let Ok(bytes) = read_small(files, manifest_path.clone(), limit).await else {
        return Ok(());
    };
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return Ok(());
    };
    let Ok(mut doc) = toml::from_str::<toml::Value>(text) else {
        return Ok(());
    };
    let mut changed = false;
    let Some(root) = doc.as_table_mut() else {
        return Ok(());
    };
    let project_root = files
        .canonicalize_path_async(project.to_path_buf())
        .await
        .unwrap_or_else(|_| project.to_path_buf());
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        if let Some(table) = root.get_mut(section).and_then(toml::Value::as_table_mut) {
            rewrite_dep_table(files, &project_root, table, &mut changed).await;
        }
    }
    if let Some(targets) = root.get_mut("target").and_then(toml::Value::as_table_mut) {
        for (_, target_cfg) in targets.iter_mut() {
            if let Some(target_table) = target_cfg.as_table_mut() {
                for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
                    if let Some(table) = target_table
                        .get_mut(section)
                        .and_then(toml::Value::as_table_mut)
                    {
                        rewrite_dep_table(files, &project_root, table, &mut changed).await;
                    }
                }
            }
        }
    }
    if changed {
        let encoded = toml::to_string(&doc).map_err(|_| file_error())?;
        files
            .write_path_async(manifest_path, encoded.into_bytes())
            .await
            .map_err(|_| file_error())?;
    }
    Ok(())
}

async fn rewrite_dep_table(
    files: &NativeFs,
    project_root: &Path,
    table: &mut toml::map::Map<String, toml::Value>,
    changed: &mut bool,
) {
    for (_, spec) in table.iter_mut() {
        let Some(entry) = spec.as_table_mut() else {
            continue;
        };
        let Some(path_value) = entry.get_mut("path") else {
            continue;
        };
        let Some(raw) = path_value.as_str() else {
            continue;
        };
        let rel = Path::new(raw);
        if !rel.is_relative() {
            continue;
        }
        let candidate = project_root.join(rel);
        if let Ok(resolved) = files.canonicalize_path_async(candidate).await {
            if let Some(resolved_str) = resolved.to_str() {
                *path_value = toml::Value::String(resolved_str.to_owned());
                *changed = true;
            }
        }
    }
}

fn invalid_configuration() -> DeployError {
    DeployError::InvalidPlan {
        field: "Worker project".into(),
        reason: "the source snapshot or Wrangler configuration is invalid".into(),
    }
}

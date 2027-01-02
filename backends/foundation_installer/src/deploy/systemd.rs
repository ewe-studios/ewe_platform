//! The `systemd` deploy target: a unit file under
//! `<systemd_unit_dir>/ewe-<name>.service`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use foundation_packager::FileContent;
use serde::Serialize;

use crate::context::{CommandOutput, InstallContext};
use crate::deploy::{DeployTargetAdapter, Deployed};
use crate::error::InstallError;
use crate::manifest::{DeploySpec, Entry, SystemdRestart};
use crate::source::Artifact;

/// The unit template. It is rendered with `foundation_packager`.
const SYSTEMD_TEMPLATE: &str = include_str!("../../templates/systemd.service.j2");

/// The template name inside the Jinja environment.
const SYSTEMD_TEMPLATE_NAME: &str = "systemd.service.j2";

/// The default OS user that runs a systemd entry.
const DEFAULT_USER: &str = "ewe";

/// The `systemd` deploy adapter.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemdDeploy;

#[async_trait]
impl DeployTargetAdapter for SystemdDeploy {
    fn kind(&self) -> &'static str {
        "systemd"
    }

    async fn apply(
        &self,
        entry: &Entry,
        artifact: &Artifact,
        previous: Option<&Deployed>,
        ctx: &InstallContext,
    ) -> Result<Deployed, InstallError> {
        let DeploySpec::Systemd {
            args,
            env,
            user,
            restart,
            working_dir,
            supplementary_groups,
            kill_mode,
            create_home,
            environment_file,
        } = &entry.deploy
        else {
            return Err(InstallError::Incompatible {
                entry: entry.name.to_string(),
                deploy: entry.deploy.kind().to_string(),
                artifact: artifact.class().to_string(),
            });
        };

        validate_unit_options(
            entry,
            working_dir.as_deref(),
            environment_file.as_deref(),
            kill_mode.as_deref(),
            supplementary_groups,
        )?;

        let (program, exec_path) = match artifact {
            Artifact::File { path, .. } => install_file(entry, path, ctx)?,
            Artifact::Tool { path, .. } => (path.clone(), path.clone()),
            Artifact::Image(_) => {
                return Err(InstallError::Incompatible {
                    entry: entry.name.to_string(),
                    deploy: self.kind().to_string(),
                    artifact: artifact.class().to_string(),
                });
            }
        };
        let exec_start = command_line(&program, args);

        let user = user.clone().unwrap_or_else(|| DEFAULT_USER.to_string());
        let restart = restart.unwrap_or(SystemdRestart::OnFailure);
        ensure_user(entry, &user, *create_home, ctx).await?;

        let unit = unit_name(entry);
        let unit_path = ctx.config().systemd_unit_dir.join(&unit);
        std::fs::create_dir_all(&ctx.config().systemd_unit_dir).map_err(|err| {
            InstallError::Apply {
                entry: entry.name.to_string(),
                reason: format!(
                    "cannot make {}: {err}",
                    ctx.config().systemd_unit_dir.display()
                ),
            }
        })?;
        let previous_unit_text = match std::fs::read_to_string(&unit_path) {
            Ok(text) => Some(text),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
            Err(err) => {
                return Err(InstallError::Apply {
                    entry: entry.name.to_string(),
                    reason: format!("cannot read existing unit {}: {err}", unit_path.display()),
                });
            }
        };
        let options = UnitOptions {
            exec_start: &exec_start,
            user: &user,
            restart,
            env,
            working_dir: working_dir.as_deref(),
            supplementary_groups,
            kill_mode: kill_mode.as_deref(),
            environment_file: environment_file.as_deref(),
        };
        render_unit(entry, &unit_path, &options, ctx)?;

        if let Err(err) = run_systemctl(entry, ctx, &["daemon-reload"]).await {
            rollback(entry, previous, previous_unit_text.as_deref(), ctx).await;
            return Err(err);
        }

        let start = if previous.is_some() {
            run_systemctl(entry, ctx, &["restart", &unit]).await
        } else {
            run_systemctl(entry, ctx, &["enable", "--now", &unit]).await
        };
        if let Err(err) = start {
            rollback(entry, previous, previous_unit_text.as_deref(), ctx).await;
            return Err(err);
        }

        if !wait_active(entry, &unit, ctx).await? {
            rollback(entry, previous, previous_unit_text.as_deref(), ctx).await;
            return Err(InstallError::StartTimeout {
                entry: entry.name.to_string(),
                timeout: ctx.config().start_timeout,
            });
        }

        Ok(Deployed::Systemd {
            unit,
            exec_path,
            version: entry.version.clone(),
        })
    }

    async fn exists(
        &self,
        _entry: &Entry,
        deployed: &Deployed,
        ctx: &InstallContext,
    ) -> Result<bool, InstallError> {
        match deployed {
            Deployed::Systemd { unit, .. } => {
                Ok(ctx.config().systemd_unit_dir.join(unit).is_file())
            }
            _ => Ok(false),
        }
    }
}

fn unit_name(entry: &Entry) -> String {
    format!("ewe-{}.service", entry.name)
}

/// The quoted `ExecStart` line: the program and each argument as one systemd
/// argument.
fn command_line(program: &Path, args: &[String]) -> String {
    let mut line = quote(&program.display().to_string());
    for arg in args {
        line.push(' ');
        line.push_str(&quote(arg));
    }
    line
}

/// Copy a downloaded file into its version directory and point `current` at
/// it. It gives the path for `ExecStart` and the versioned path for rollback.
fn install_file(
    entry: &Entry,
    source: &Path,
    ctx: &InstallContext,
) -> Result<(PathBuf, PathBuf), InstallError> {
    let version_directory = ctx
        .config()
        .install_root
        .join(entry.name.as_str())
        .join(&entry.version);
    std::fs::create_dir_all(&version_directory).map_err(|err| InstallError::Apply {
        entry: entry.name.to_string(),
        reason: format!("cannot make {}: {err}", version_directory.display()),
    })?;
    let installed = version_directory.join(entry.name.as_str());
    std::fs::copy(source, &installed).map_err(|err| InstallError::Apply {
        entry: entry.name.to_string(),
        reason: format!(
            "cannot copy {} to {}: {err}",
            source.display(),
            installed.display()
        ),
    })?;
    make_executable(&installed).map_err(|err| InstallError::Apply {
        entry: entry.name.to_string(),
        reason: format!("cannot set the mode of {}: {err}", installed.display()),
    })?;

    let current = ctx
        .config()
        .install_root
        .join(entry.name.as_str())
        .join("current");
    point_current(&current, &version_directory).map_err(|err| InstallError::Apply {
        entry: entry.name.to_string(),
        reason: format!(
            "cannot point {} at {}: {err}",
            current.display(),
            version_directory.display()
        ),
    })?;

    Ok((current.join(entry.name.as_str()), installed))
}

#[cfg(unix)]
fn make_executable(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
fn make_executable(_path: &Path) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "systemd needs a Unix host",
    ))
}

/// Point the `current` link at `target` in one rename.
#[cfg(unix)]
fn point_current(link: &Path, target: &Path) -> std::io::Result<()> {
    let temporary = link.with_extension("tmp");
    if temporary.exists() {
        std::fs::remove_file(&temporary)?;
    }
    std::os::unix::fs::symlink(target, &temporary)?;
    std::fs::rename(&temporary, link)
}

#[cfg(not(unix))]
fn point_current(_link: &Path, _target: &Path) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "systemd needs a Unix host",
    ))
}

struct UnitOptions<'a> {
    exec_start: &'a str,
    user: &'a str,
    restart: SystemdRestart,
    env: &'a std::collections::BTreeMap<String, String>,
    working_dir: Option<&'a Path>,
    supplementary_groups: &'a [String],
    kill_mode: Option<&'a str>,
    environment_file: Option<&'a Path>,
}

fn validate_unit_options(
    entry: &Entry,
    working_dir: Option<&Path>,
    environment_file: Option<&Path>,
    kill_mode: Option<&str>,
    supplementary_groups: &[String],
) -> Result<(), InstallError> {
    if let Some(dir) = working_dir {
        let text = dir.to_string_lossy();
        if !text.starts_with('/') || text.contains(['\0', '\n', '\r']) {
            return Err(InstallError::Apply {
                entry: entry.name.to_string(),
                reason: "working_dir must be an absolute path without newlines".to_string(),
            });
        }
    }
    if let Some(path) = environment_file {
        let text = path.to_string_lossy();
        if !text.starts_with('/') || text.contains(['\0', '\n', '\r']) {
            return Err(InstallError::Apply {
                entry: entry.name.to_string(),
                reason: "environment_file must be an absolute path without newlines".to_string(),
            });
        }
    }
    if let Some(mode) = kill_mode {
        if !matches!(mode, "control-group" | "mixed" | "process" | "none") {
            return Err(InstallError::Apply {
                entry: entry.name.to_string(),
                reason: "kill_mode must be control-group, mixed, process or none".to_string(),
            });
        }
    }
    for group in supplementary_groups {
        if group.is_empty() || group.chars().any(char::is_whitespace) {
            return Err(InstallError::Apply {
                entry: entry.name.to_string(),
                reason: format!(
                    "supplementary_groups entry {group:?} must be non-empty and contain no whitespace"
                ),
            });
        }
    }
    Ok(())
}

#[derive(Debug, Serialize)]
struct UnitParams {
    name: String,
    version: String,
    user: String,
    supplementary_groups: Option<String>,
    working_dir: Option<String>,
    environment_file: Option<String>,
    exec_start: String,
    env: Vec<String>,
    kill_mode: Option<String>,
    restart: String,
    start_timeout_secs: u64,
}

fn render_unit(
    entry: &Entry,
    unit_path: &Path,
    options: &UnitOptions<'_>,
    ctx: &InstallContext,
) -> Result<(), InstallError> {
    let rendered_version = escape(&entry.version);
    let mut environment = minijinja::Environment::new();
    environment
        .add_template(SYSTEMD_TEMPLATE_NAME, SYSTEMD_TEMPLATE)
        .map_err(|err| InstallError::Apply {
            entry: entry.name.to_string(),
            reason: format!("cannot load the systemd unit template: {err}"),
        })?;
    let content = FileContent::Jinja(SYSTEMD_TEMPLATE_NAME.to_string(), Arc::new(environment));
    let supplementary_groups = if options.supplementary_groups.is_empty() {
        None
    } else {
        Some(
            options
                .supplementary_groups
                .iter()
                .map(|group| escape(group))
                .collect::<Vec<_>>()
                .join(" "),
        )
    };
    let params = UnitParams {
        name: entry.name.to_string(),
        version: rendered_version,
        user: escape(options.user),
        supplementary_groups,
        working_dir: options
            .working_dir
            .map(|dir| escape(&dir.display().to_string())),
        environment_file: options
            .environment_file
            .map(|path| escape(&path.display().to_string())),
        exec_start: options.exec_start.to_string(),
        env: options
            .env
            .iter()
            .map(|(key, value)| quote(&format!("{key}={value}")))
            .collect(),
        kill_mode: options.kill_mode.map(escape),
        restart: options.restart.as_str().to_string(),
        start_timeout_secs: ctx.config().start_timeout.as_secs(),
    };
    content
        .run(unit_path, Some(&params))
        .map_err(|err| InstallError::Apply {
            entry: entry.name.to_string(),
            reason: format!("cannot render {}: {err:?}", unit_path.display()),
        })
}

/// Escape a value for a systemd unit file. `%` starts a specifier, and a
/// newline would break the line.
fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '%' => out.push_str("%%"),
            other => out.push(other),
        }
    }
    out
}

fn quote(value: &str) -> String {
    format!("\"{}\"", escape(value))
}

async fn ensure_user(
    entry: &Entry,
    user: &str,
    create_home: bool,
    ctx: &InstallContext,
) -> Result<(), InstallError> {
    if user == "root" {
        return Ok(());
    }
    let exists = ctx
        .commands()?
        .run("id", &["-u".to_string(), user.to_string()])
        .await;
    match exists {
        Ok(output) if output.success() => Ok(()),
        _ => {
            let home_flag = if create_home {
                "--create-home"
            } else {
                "--no-create-home"
            };
            let output = ctx
                .commands()?
                .run(
                    "useradd",
                    &[
                        "--system".to_string(),
                        home_flag.to_string(),
                        "--shell".to_string(),
                        "/usr/sbin/nologin".to_string(),
                        user.to_string(),
                    ],
                )
                .await
                .map_err(|err| InstallError::Apply {
                    entry: entry.name.to_string(),
                    reason: err.to_string(),
                })?;
            if output.success() {
                Ok(())
            } else {
                Err(InstallError::Apply {
                    entry: entry.name.to_string(),
                    reason: format!("cannot make the user {user}: {}", output.stderr.trim()),
                })
            }
        }
    }
}

async fn run_systemctl(
    entry: &Entry,
    ctx: &InstallContext,
    args: &[&str],
) -> Result<CommandOutput, InstallError> {
    let is_probe = args.first().copied() == Some("is-active");
    let owned_args: Vec<String> = args.iter().map(|value| (*value).to_string()).collect();
    let output = ctx
        .commands()?
        .run("systemctl", &owned_args)
        .await
        .map_err(|err| InstallError::Apply {
            entry: entry.name.to_string(),
            reason: err.to_string(),
        })?;
    if !is_probe && !output.success() {
        let stderr = output.stderr.trim();
        let detail = if stderr.is_empty() {
            format!("systemctl {} exited with status {}", args.join(" "), output.status)
        } else {
            format!(
                "systemctl {} exited with status {}: {stderr}",
                args.join(" "),
                output.status
            )
        };
        return Err(InstallError::Apply {
            entry: entry.name.to_string(),
            reason: detail,
        });
    }
    Ok(output)
}

async fn wait_active(
    entry: &Entry,
    unit: &str,
    ctx: &InstallContext,
) -> Result<bool, InstallError> {
    let deadline = ctx.context().clock().now() + ctx.config().start_timeout;
    loop {
        let output = run_systemctl(entry, ctx, &["is-active", unit]).await?;
        if output.success() && output.stdout.trim() == "active" {
            return Ok(true);
        }
        if ctx.context().clock().now() >= deadline {
            return Ok(false);
        }
        ctx.sleep(ctx.config().start_poll_interval).await;
    }
}

/// Put the previous version back after a failed start. A first install stops
/// the unit and removes its file.
async fn rollback(
    entry: &Entry,
    previous: Option<&Deployed>,
    previous_unit_text: Option<&str>,
    ctx: &InstallContext,
) {
    let unit_path = ctx.config().systemd_unit_dir.join(unit_name(entry));
    let Some(Deployed::Systemd {
        unit,
        exec_path,
        ..
    }) = previous
    else {
        let _ = run_systemctl(entry, ctx, &["disable", "--now", &unit_name(entry)]).await;
        if let Some(old_text) = previous_unit_text {
            if let Err(err) = std::fs::write(&unit_path, old_text) {
                tracing::error!(entry = %entry.name, error = %err, "cannot restore the old unit file");
            }
        } else if let Err(err) = std::fs::remove_file(&unit_path) {
            if err.kind() != std::io::ErrorKind::NotFound {
                tracing::error!(entry = %entry.name, error = %err, "cannot remove the new unit file");
            }
        }
        return;
    };

    if let Some(version_directory) = exec_path.parent() {
        let name_root = ctx.config().install_root.join(entry.name.as_str());
        if version_directory.parent() == Some(name_root.as_path()) {
            let current = name_root.join("current");
            if let Err(err) = point_current(&current, version_directory) {
                tracing::error!(
                    entry = %entry.name,
                    error = %err,
                    "cannot point the current link back"
                );
            }
        }
    }

    let previous_unit_path = ctx.config().systemd_unit_dir.join(unit);
    match previous_unit_text {
        Some(old_text) => {
            if let Err(err) = std::fs::write(&previous_unit_path, old_text) {
                tracing::error!(entry = %entry.name, error = %err, "cannot restore the old unit file");
            }
        }
        None => {
            if let Err(err) = std::fs::remove_file(&previous_unit_path) {
                if err.kind() != std::io::ErrorKind::NotFound {
                    tracing::error!(entry = %entry.name, error = %err, "cannot remove the new unit file");
                }
            }
        }
    }
    let _ = run_systemctl(entry, ctx, &["daemon-reload"]).await;
    if let Err(err) = run_systemctl(entry, ctx, &["restart", unit.as_str()]).await {
        tracing::error!(entry = %entry.name, error = %err, "cannot restart the old unit");
    }
}

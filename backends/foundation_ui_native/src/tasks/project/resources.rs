//! Build resource inputs before the native packaging tool starts.
use foundation_tasks::{ProcessCommand, TaskContext, TaskError};
use foundation_ui_project::application::Target;
use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

pub(super) async fn supports_handoff(root: &Path) -> Result<bool, TaskError> {
    #[derive(serde::Deserialize)]
    struct Manifest {
        #[serde(default)]
        native_resource_handoff: bool,
    }

    let manifest = root.join("ewe-ui.toml");
    blocking::unblock(move || {
        let data = match fs::read_to_string(&manifest) {
            Ok(data) => data,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(error) => {
                return Err(TaskError::operation(format!(
                    "Read {}: {error}",
                    manifest.display()
                )))
            }
        };
        let declaration = toml::from_str::<Manifest>(&data).map_err(TaskError::operation)?;
        Ok(declaration.native_resource_handoff)
    })
    .await
}

/// Resource inputs ready for a native packaging command.
pub struct PreparedResources {
    payload: PathBuf,
    launch: PathBuf,
}

impl PreparedResources {
    /// Supply the resolved input paths to the native tool.
    #[must_use]
    pub fn apply(&self, command: ProcessCommand) -> ProcessCommand {
        command
            .env("EWE_PREPARED_RESOURCE_DIRECTORY", &self.payload)
            .env("EWE_PREPARED_LAUNCH_DIRECTORY", &self.launch)
    }
}

/// Invoke the application's resource build script for a native target.
///
/// # Errors
/// Returns a Cargo error or an error if the resource receipt is missing or invalid.
pub async fn prepare(
    ctx: &TaskContext,
    package: &Path,
    output: &Path,
    target: Target,
    release: bool,
) -> Result<PreparedResources, TaskError> {
    let target = match target {
        Target::Android => "android",
        Target::Ios => "apple",
        Target::Web => return Err(TaskError::operation("Select a native resource target")),
    };
    let mode = if release { "release" } else { "debug" };
    let env = ctx.require::<super::super::NativeBuildEnv>()?;
    let profile =
        env.resource_cargo_profile
            .as_deref()
            .unwrap_or(if release { "release" } else { "dev" });
    if profile.is_empty()
        || !profile
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
    {
        return Err(TaskError::operation(format!(
            "Invalid Cargo profile {profile}"
        )));
    }
    let output = output.join(mode).join(profile);
    let output = blocking::unblock(move || {
        fs::create_dir_all(&output)?;
        std::path::absolute(output)
    })
    .await
    .map_err(TaskError::operation)?;
    let receipt = output.join("payload-path");
    let destination = env
        .resource_destination
        .clone()
        .unwrap_or_else(|| output.join("stage"));
    let payload = env
        .resource_payload
        .as_deref()
        .unwrap_or_else(|| OsStr::new("EweResources"));
    let launch = output.join("launch");
    ctx.exec(
        ProcessCommand::new("cargo")
            .current_dir(package)
            .env_remove("SDKROOT")
            .env_remove("IPHONEOS_DEPLOYMENT_TARGET")
            .env("EWE_RESOURCE_TARGET", target)
            .env("EWE_RESOURCE_DEST", destination)
            .env("EWE_RESOURCE_PAYLOAD", payload)
            .env("EWE_RESOURCE_RECEIPT", &receipt)
            .env("EWE_LAUNCH_DEST", &launch)
            .args([
                "check",
                "--profile",
                profile,
                "--manifest-path",
                "Cargo.toml",
                "--no-default-features",
                "--lib",
            ]),
    )
    .await?;
    let payload = blocking::unblock(move || {
        let payload = fs::read_to_string(&receipt)
            .map(PathBuf::from)
            .map_err(|error| {
                TaskError::operation(format!("Read {}: {error}", receipt.display()))
            })?;
        if !payload.is_absolute() || !payload.is_dir() {
            return Err(TaskError::operation(format!(
                "Invalid resource directory {} in {}",
                payload.display(),
                receipt.display()
            )));
        }
        Ok(payload)
    })
    .await?;
    Ok(PreparedResources { payload, launch })
}

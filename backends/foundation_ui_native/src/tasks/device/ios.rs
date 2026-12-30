//! Run and supervise an iOS simulator user-interface test.
use super::{cleanup, TaskContext, TaskEnv, TaskError, TaskResult};
use crate::tasks::NativeBuildEnv;
use foundation_tasks::{Cancellation, ProcessCommand};
use futures_util::future::{select, Either};
use std::{
    fs,
    future::Future,
    path::{Path, PathBuf},
    process::Command,
};

/// Controls one simulator destination for a test session.
#[derive(Clone)]
pub struct Simulator {
    ctx: TaskContext,
    destination: String,
}

struct StopOnDrop(Cancellation);

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

impl Simulator {
    /// Bind simulator operations to the supplied task context and destination.
    #[must_use]
    pub fn new(ctx: TaskContext, destination: impl Into<String>) -> Self {
        Self {
            ctx,
            destination: destination.into(),
        }
    }

    /// Build an `xcodebuild test` command for one named test and result bundle.
    ///
    /// # Errors
    /// Returns an error when the native build environment is missing.
    pub fn test_command(
        &self,
        project: &Path,
        scheme: &str,
        test: &str,
        derived_data: &Path,
        result_bundle: &Path,
    ) -> Result<ProcessCommand, TaskError> {
        Ok(self
            .apple_command("xcodebuild")?
            .args(["-quiet", "-project"])
            .arg(project)
            .args(["-scheme", scheme, "-destination"])
            .arg(&self.destination)
            .arg(format!("-only-testing:{test}"))
            .args(["-parallel-testing-enabled", "NO", "-derivedDataPath"])
            .arg(derived_data)
            .arg("-resultBundlePath")
            .arg(result_bundle)
            .args(["CODE_SIGN_IDENTITY=-", "test"]))
    }

    /// Find the newest prebuilt `.xctestrun` manifest for `scheme` inside `derived_data`.
    ///
    /// Returns `None` when `Build/Products` does not exist or contains no matching manifest.
    #[must_use]
    pub fn find_prebuilt_xctestrun(derived_data: &Path, scheme: &str) -> Option<PathBuf> {
        let products = derived_data.join("Build/Products");
        let entries = fs::read_dir(products).ok()?;
        let prefix = format!("{scheme}_");
        let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("xctestrun") {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if name.ends_with(".keepnever.xctestrun") || name.contains(".keepnever.") {
                continue;
            }
            if !name.starts_with(&prefix) && name != format!("{scheme}.xctestrun") {
                continue;
            }
            let modified = entry
                .metadata()
                .and_then(|meta| meta.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
            if best
                .as_ref()
                .is_none_or(|(best_time, _)| modified > *best_time)
            {
                best = Some((modified, path));
            }
        }
        best.map(|(_, path)| path)
    }

    /// Build an `xcodebuild test-without-building` command using a prebuilt `.xctestrun` file.
    ///
    /// Skips Xcode build-graph resolution when the test bundle is already compiled.
    ///
    /// # Errors
    /// Returns an error when the native build environment is missing.
    pub fn test_without_building_command(
        &self,
        xctestrun: &Path,
        test: &str,
        result_bundle: &Path,
    ) -> Result<ProcessCommand, TaskError> {
        Ok(self
            .apple_command("xcodebuild")?
            .args(["-quiet", "test-without-building", "-xctestrun"])
            .arg(xctestrun)
            .args(["-destination"])
            .arg(&self.destination)
            .arg(format!("-only-testing:{test}"))
            .args(["-parallel-testing-enabled", "NO", "-resultBundlePath"])
            .arg(result_bundle))
    }

    /// Run a simulator test while the supplied observations complete.
    ///
    /// The task process stops if the observation future fails or is cancelled.
    /// The result bundle remains at the path given to `test_command`.
    ///
    /// # Errors
    /// Returns an error when the task environment is missing, the process fails,
    /// the observation future fails, or the task is cancelled.
    pub async fn supervise<F>(self, command: ProcessCommand, work: F) -> TaskResult
    where
        F: Future<Output = TaskResult> + Send,
    {
        let env = self.ctx.require::<TaskEnv>()?;
        let process = env.process.clone();
        let output = env.output.clone();
        drop(env);
        let stop = Cancellation::new();
        let _stop_on_drop = StopOnDrop(stop.clone());
        let child = process.run(command, output, stop.clone());
        let context_cancel = self.ctx.cancellation();
        let observation = async move {
            futures_lite::future::race(work, async move {
                context_cancel.cancelled().await;
                Err(TaskError::Cancelled)
            })
            .await
        };
        let result = match select(Box::pin(child), Box::pin(observation)).await {
            Either::Left((result, _observation)) => {
                let result = result.and_then(|()| {
                    Err(TaskError::operation(
                        "The iOS simulator test exited before observation work completed",
                    ))
                });
                cleanup(result, Ok(()))
            }
            Either::Right((result, child)) => {
                if result.is_ok() {
                    cleanup(result, child.await)
                } else {
                    stop.cancel();
                    let ended = match child.await {
                        Err(TaskError::Cancelled) | Ok(()) => Ok(()),
                        other => other,
                    };
                    cleanup(result, ended)
                }
            }
        };
        result
    }

    /// Run a simulator test and wait for its exit status.
    ///
    /// # Errors
    /// Returns an error when the process cannot start or exits unsuccessfully.
    pub async fn run(&self, command: ProcessCommand) -> TaskResult {
        self.ctx.exec(command).await
    }

    /// Export matching test attachments to a directory.
    ///
    /// # Errors
    /// Returns a directory or tool error.
    pub async fn export_attachments(
        &self,
        directory: &Path,
        result: &Path,
        filter: &str,
    ) -> TaskResult {
        let command = self
            .apple_command("xcrun")?
            .args(["xcresulttool", "export", "attachments", "--path"])
            .arg(result)
            .arg("--output-path")
            .arg(directory)
            .args(["--filter", filter]);
        let directory = directory.to_path_buf();
        blocking::unblock(move || fs::create_dir_all(directory))
            .await
            .map_err(TaskError::operation)?;
        self.run(command).await
    }

    /// Export one attachment that matches `filter` from an Xcode result bundle.
    ///
    /// # Errors
    /// Returns a tool error, an unreadable export directory, or a count mismatch.
    pub async fn export_attachment(
        &self,
        directory: &Path,
        result: &Path,
        filter: &str,
    ) -> Result<PathBuf, TaskError> {
        self.export_attachments(directory, result, filter).await?;
        let directory = directory.to_path_buf();
        let exported = blocking::unblock(move || {
            let mut exported = Vec::new();
            for entry in fs::read_dir(directory)? {
                let entry = entry?;
                if entry.file_name() != "manifest.json" {
                    exported.push(entry.path());
                }
            }
            Ok::<_, std::io::Error>(exported)
        })
        .await
        .map_err(TaskError::operation)?;
        let [attachment] = exported.as_slice() else {
            return Err(TaskError::operation(format!(
                "expected one attachment matching {filter}, got {exported:?}"
            )));
        };
        Ok(attachment.clone())
    }

    /// Export each named attachment from an Xcode result bundle into `output`.
    ///
    /// Each entry maps one destination file name to one attachment filter.
    /// Every filter must match one attachment.
    ///
    /// # Errors
    /// Returns a directory, tool, copy, or attachment count error.
    pub async fn export_named_attachments(
        &self,
        staging: &Path,
        result: &Path,
        output: &Path,
        exports: &[(&str, &str)],
    ) -> Result<Vec<PathBuf>, TaskError> {
        let output_dir = output.to_path_buf();
        blocking::unblock(move || fs::create_dir_all(output_dir))
            .await
            .map_err(TaskError::operation)?;
        let mut retained = Vec::with_capacity(exports.len());
        for &(name, filter) in exports {
            let directory = staging.join(format!("export-{name}"));
            let attachment = self.export_attachment(&directory, result, filter).await?;
            let destination = output.join(name);
            let copy_target = destination.clone();
            blocking::unblock(move || fs::copy(attachment, copy_target))
                .await
                .map_err(TaskError::operation)?;
            retained.push(destination);
        }
        Ok(retained)
    }

    fn apple_command(&self, program: &str) -> Result<ProcessCommand, TaskError> {
        let environment = self.ctx.require::<NativeBuildEnv>()?;
        Ok(environment.with_apple_environment(ProcessCommand::new(program)))
    }
}

/// Parse a simulator identifier from an Xcode destination string.
///
/// # Errors
/// Returns an error when the destination does not name a simulator identifier.
pub fn destination_id(destination: &str) -> Result<&str, TaskError> {
    destination
        .split(',')
        .map(str::trim)
        .find_map(|part| part.strip_prefix("id="))
        .filter(|id| !id.is_empty())
        .ok_or_else(|| TaskError::operation("iOS simulator destination must include id=<UDID>"))
}

/// The shared files that every simulator fixture stages.
#[derive(Clone, Copy)]
pub struct SimulatorApplication<'a> {
    /// Repository root.
    pub workspace: &'a Path,
    /// Directory of prepared fixture artifacts.
    pub artifacts: &'a Path,
    /// Fixture project root.
    pub root: &'a Path,
    /// File name of the generated Swift core source.
    pub core_source: &'a str,
    /// Directory name of the generated framework.
    pub framework: &'a str,
}

/// Copy the shared Swift package and prepared simulator framework into a fixture.
///
/// # Errors
/// Returns a missing artifact, copy, or tool error.
pub fn stage_application(application: SimulatorApplication<'_>) -> Result<(), TaskError> {
    let core = application.artifacts.join(application.core_source);
    let framework = application.artifacts.join(application.framework);
    if !core.is_file() || !framework.is_dir() {
        return Err(TaskError::operation(format!(
            "Missing {} or {} in {}",
            application.core_source,
            application.framework,
            application.artifacts.display()
        )));
    }
    let package = application.root.join("EwePackage");
    fs::create_dir_all(package.join(".build-inputs")).map_err(TaskError::operation)?;
    fs::copy(
        application.workspace.join("Package.swift"),
        package.join("Package.swift"),
    )
    .map_err(TaskError::operation)?;
    fs::copy(core, application.root.join(application.core_source)).map_err(TaskError::operation)?;
    let status = Command::new("/usr/bin/ditto")
        .arg(application.workspace.join("mobile/ios"))
        .arg(package.join("mobile/ios"))
        .status()
        .map_err(TaskError::operation)?;
    if !status.success() {
        return Err(TaskError::operation(format!(
            "stage the Swift package sources and fixtures: {status}"
        )));
    }
    let framework = framework.canonicalize().map_err(TaskError::operation)?;
    let status = Command::new("/usr/bin/ditto")
        .arg(framework)
        .arg(package.join(".build-inputs").join(application.framework))
        .status()
        .map_err(TaskError::operation)?;
    if !status.success() {
        return Err(TaskError::operation(format!(
            "copy the prepared simulator framework: {status}"
        )));
    }
    Ok(())
}

/// Write fixture project files under `root`.
///
/// # Errors
/// Returns a directory or file write error.
pub fn stage_project(root: &Path, files: &[(&str, &[u8])]) -> Result<(), TaskError> {
    for (relative, bytes) in files {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(TaskError::operation)?;
        }
        fs::write(path, bytes).map_err(TaskError::operation)?;
    }
    Ok(())
}

//! Run and supervise an iOS simulator user-interface test.
use super::{cleanup, TaskContext, TaskEnv, TaskError, TaskResult};
use foundation_tasks::{Cancellation, ProcessCommand};
use futures_util::future::{select, Either};
use std::{future::Future, path::Path};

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
    #[must_use]
    pub fn test_command(
        &self,
        project: &Path,
        scheme: &str,
        test: &str,
        derived_data: &Path,
        result_bundle: &Path,
    ) -> ProcessCommand {
        ProcessCommand::new("xcodebuild")
            .args(["-quiet", "-project"])
            .arg(project)
            .args(["-scheme", scheme, "-destination"])
            .arg(&self.destination)
            .arg(format!("-only-testing:{test}"))
            .args(["-parallel-testing-enabled", "NO", "-derivedDataPath"])
            .arg(derived_data)
            .arg("-resultBundlePath")
            .arg(result_bundle)
            .args(["CODE_SIGN_IDENTITY=-", "test"])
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

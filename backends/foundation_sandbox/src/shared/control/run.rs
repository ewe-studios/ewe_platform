//! Run one command in a sandbox that belongs to this invocation.

use foundation_errstacks::ErrorTrace;

use super::{ExitReport, SandboxHandle, SandboxProvider};
use crate::shared::command::Command;
use crate::shared::driver::CreateProgress;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::handles::ExecHandle;
use crate::shared::spec::SandboxSpec;

/// How to release the sandbox when the caller finishes reading the command.
pub enum RunEnd<T> {
    /// The stream delivered the command exit. Stop the sandbox.
    Exited(T),
    /// The command did not deliver an exit. Kill the sandbox.
    Aborted(T),
}

/// The command result and the outcome of sandbox cleanup.
pub struct RunReport<T> {
    /// The caller's result and the selected cleanup action.
    pub end: RunEnd<T>,
    /// The result of the selected cleanup operation.
    pub cleanup: SandboxResult<ExitReport>,
}

/// The sandbox starts but the command fails to open its stream.
#[derive(Debug)]
pub struct RunExecError {
    /// The error that prevents the command from starting.
    pub cause: ErrorTrace<SandboxError>,
    /// The result of killing the new sandbox.
    pub cleanup: SandboxResult<ExitReport>,
}

/// A sandbox that runs one command and then stops.
#[must_use = "execute a command or cancel the new sandbox"]
pub struct SandboxRun(SandboxHandle);

impl SandboxRun {
    /// Create a sandbox and report its progress.
    ///
    /// # Errors
    /// Returns the create error or reports that its stream ended early.
    pub async fn create(
        provider: &dyn SandboxProvider,
        spec: SandboxSpec,
        progress: impl Fn(CreateProgress) + Send + 'static,
    ) -> SandboxResult<Self> {
        provider
            .create_with_progress(spec)
            .finish(progress)
            .await
            .map(Self)
    }

    /// Execute a command and let the caller drive its live stream.
    ///
    /// Await this operation until it returns the cleanup result.
    /// The caller can signal the command and return `RunEnd::Aborted` to kill the sandbox.
    ///
    /// # Errors
    /// Returns the command startup error and the result of killing the sandbox.
    pub async fn execute<T>(
        self,
        command: Command,
        drive: impl AsyncFnOnce(ExecHandle) -> RunEnd<T>,
    ) -> Result<RunReport<T>, RunExecError> {
        self.execute_resolved(Ok(command), drive).await
    }

    #[cfg(feature = "cli")]
    pub(crate) async fn execute_image<T>(
        self,
        stdin: crate::shared::command::StdinMode,
        drive: impl AsyncFnOnce(ExecHandle) -> RunEnd<T>,
    ) -> Result<RunReport<T>, RunExecError> {
        let command = self.0.image_command().map(|mut command| {
            command.stdin = stdin;
            command
        });
        self.execute_resolved(command, drive).await
    }

    async fn execute_resolved<T>(
        self,
        command: SandboxResult<Command>,
        drive: impl AsyncFnOnce(ExecHandle) -> RunEnd<T>,
    ) -> Result<RunReport<T>, RunExecError> {
        let opened = match command {
            Ok(command) => self.0.exec(command).await,
            Err(error) => Err(error),
        };
        let handle = match opened {
            Ok(handle) => handle,
            Err(cause) => {
                return Err(RunExecError {
                    cause,
                    cleanup: self.cancel().await,
                });
            }
        };
        let end = drive(handle).await;
        let cleanup = match &end {
            RunEnd::Exited(_) => self.0.stop().await,
            RunEnd::Aborted(_) => self.cancel().await,
        };
        Ok(RunReport { end, cleanup })
    }

    /// Kill a sandbox without starting its command.
    ///
    /// # Errors
    /// Returns the error of the kill operation.
    pub async fn cancel(self) -> SandboxResult<ExitReport> {
        self.0.kill().await
    }
}

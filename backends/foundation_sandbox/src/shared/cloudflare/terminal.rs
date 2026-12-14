//! Interactive commands on a provider that owns a pseudo-terminal.

use std::num::NonZeroU16;
use std::sync::Arc;

use futures::StreamExt;

use crate::shared::command::{Command, ExecEvent, StdinMode};
use crate::shared::container::ContainerHandle;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::handles::{ExecEvents, ExecHandle, ExecStdin};
use crate::shared::ids::ExecId;
use crate::shared::BoxFuture;

/// Terminal dimensions in character cells.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TerminalSize {
    /// Visible lines.
    pub rows: NonZeroU16,
    /// Visible columns.
    pub columns: NonZeroU16,
}

/// Action on loss of the client before the process exits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DisconnectPolicy {
    /// End the process.
    Terminate,
    /// Return ownership to the provider.
    Continue,
}

/// A provider that can allocate and resize a pseudo-terminal.
/// It must retain the process and its streams when a client detaches.
pub trait TerminalProvider: Send + Sync {
    /// Allocate a terminal for the command with piped input.
    fn open(
        &self,
        container: ContainerHandle,
        command: Command,
        size: TerminalSize,
    ) -> BoxFuture<'_, SandboxResult<ExecHandle>>;
    /// Change the terminal dimensions for a running process.
    fn resize(&self, id: ExecId, size: TerminalSize) -> BoxFuture<'_, SandboxResult<()>>;
    /// Cancel a running process when the client disconnects.
    fn terminate(&self, id: &ExecId);
    /// Take over a live session when the client disconnects.
    fn detach(&self, process: ExecHandle, input: ExecStdin, events: ExecEvents);
}

/// One interactive command. Dropping it applies the disconnect policy.
pub struct TerminalSession {
    provider: Arc<dyn TerminalProvider>,
    policy: DisconnectPolicy,
    active: Option<(ExecHandle, ExecStdin, ExecEvents)>,
}

impl TerminalSession {
    /// Open a terminal only when the host supplies the required operations.
    ///
    /// # Errors
    /// Returns a capability error before execution if the provider is absent.
    /// Returns the provider error if allocation fails.
    pub async fn open(
        container: ContainerHandle,
        provider: Option<Arc<dyn TerminalProvider>>,
        mut command: Command,
        size: TerminalSize,
        policy: DisconnectPolicy,
    ) -> SandboxResult<Self> {
        let provider = provider.ok_or_else(unsupported)?;
        if matches!(command.stdin, StdinMode::Bytes(_)) {
            return Err(SandboxError::InvalidSpec {
                field: "stdin".into(),
                reason: "an interactive terminal needs writable input".into(),
            }
            .into());
        }
        command.stdin = StdinMode::Piped;
        let mut process = provider.open(container, command, size).await?;
        let Some(input) = process.stdin() else {
            provider.terminate(process.exec_id());
            return Err(unsupported().into());
        };
        let events = process.events();
        Ok(Self {
            provider,
            policy,
            active: Some((process, input, events)),
        })
    }

    /// Write one input chunk.
    ///
    /// # Errors
    /// Returns the input error or a missing session error after exit.
    pub async fn write(&mut self, bytes: &[u8]) -> SandboxResult<()> {
        let (_, input, _) = self.active.as_mut().ok_or_else(closed)?;
        input.write(bytes).await
    }

    /// Apply new dimensions.
    ///
    /// # Errors
    /// Returns the resize error or a missing session error after exit.
    pub async fn resize(&mut self, size: TerminalSize) -> SandboxResult<()> {
        let (process, _, _) = self.active.as_ref().ok_or_else(closed)?;
        self.provider.resize(process.exec_id().clone(), size).await
    }

    /// Read one output or exit event. Exit ends the session.
    ///
    /// # Errors
    /// Returns a stream error if the provider fails or omits the exit event.
    pub async fn next_event(&mut self) -> SandboxResult<Option<ExecEvent>> {
        let Some((_, _, events)) = self.active.as_mut() else {
            return Ok(None);
        };
        let event = events.next().await.ok_or(SandboxError::StreamLost)??;
        if matches!(event, ExecEvent::Exit(_)) {
            self.active = None;
        }
        Ok(Some(event))
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        if let Some((process, input, events)) = self.active.take() {
            match self.policy {
                DisconnectPolicy::Terminate => self.provider.terminate(process.exec_id()),
                DisconnectPolicy::Continue => self.provider.detach(process, input, events),
            }
        }
    }
}

fn unsupported() -> SandboxError {
    SandboxError::UnsupportedCapability {
        capability: "pty".into(),
    }
}

fn closed() -> SandboxError {
    SandboxError::NotFound {
        what: "terminal".into(),
    }
}

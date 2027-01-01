//! Injected Secure Shell (SSH) transport service stored in `foundation_context::Ctx`.

use std::sync::Arc;

use foundation_context::Ctx;
use foundation_sshkit::{Backend, Command, CommandResult, Host};

use crate::error::{BaremetalError, BaremetalResult};

/// Context service that provides a swappable `foundation_sshkit::Backend`.
#[derive(Clone)]
pub struct BaremetalSshService(pub Arc<dyn Backend>);

impl BaremetalSshService {
    /// Wrap a `foundation_sshkit::Backend` for storage in `Ctx`.
    #[must_use]
    pub fn new(backend: Arc<dyn Backend>) -> Self {
        Self(backend)
    }

    /// Return the underlying SSH transport backend.
    #[must_use]
    pub fn backend(&self) -> &dyn Backend {
        self.0.as_ref()
    }

    /// Retrieve the registered SSH service from `Ctx`.
    ///
    /// # Errors
    /// Returns [`BaremetalError::MissingSshService`] when `Ctx` has no SSH service.
    pub fn from_ctx(ctx: &Ctx) -> BaremetalResult<Arc<Self>> {
        ctx.get::<Self>().ok_or(BaremetalError::MissingSshService)
    }

    /// Execute a command on `host` and return the raw [`CommandResult`].
    ///
    /// # Errors
    /// Returns [`BaremetalError::SshTransport`] when the backend fails to execute.
    pub fn execute(
        &self,
        step: &'static str,
        host: &Host,
        cmd: &Command,
    ) -> BaremetalResult<CommandResult> {
        self.0
            .execute(host, cmd)
            .map_err(|err| BaremetalError::SshTransport {
                step,
                host: host.hostname.clone(),
                message: err.to_string(),
            })
    }

    /// Execute a command on `host` and fail when the exit code is non-zero.
    ///
    /// # Errors
    /// Returns [`BaremetalError::SshTransport`] on transport errors or
    /// [`BaremetalError::SshCommandFailed`] on a non-zero exit code.
    pub fn execute_checked(
        &self,
        step: &'static str,
        host: &Host,
        cmd: &Command,
        max_stderr_bytes: usize,
    ) -> BaremetalResult<CommandResult> {
        let result = self.execute(step, host, cmd)?;
        if result.is_success() {
            return Ok(result);
        }
        Err(BaremetalError::SshCommandFailed {
            step,
            host: host.hostname.clone(),
            command: cmd.to_shell_command(),
            exit_code: result.exit_code,
            stderr: truncate_bytes(result.stderr.trim(), max_stderr_bytes),
        })
    }
}

/// Truncate UTF-8 text to at most `max_bytes` bytes on a character boundary.
#[must_use]
pub(crate) fn truncate_bytes(input: &str, max_bytes: usize) -> String {
    if input.len() <= max_bytes {
        return input.to_owned();
    }
    let mut end = max_bytes;
    while end > 0 && !input.is_char_boundary(end) {
        end -= 1;
    }
    input[..end].to_owned()
}

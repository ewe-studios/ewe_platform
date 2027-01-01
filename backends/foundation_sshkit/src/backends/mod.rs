//! SSH transport backends — swappable implementation.

use std::path::Path;

use crate::command::{Command, CommandResult};
use crate::error::SshKitResult;
use crate::host::Host;

/// SSH transport backend.
pub trait Backend: Send + Sync {
    /// Execute a command on the target host.
    ///
    /// # Errors
    ///
    /// Returns [`crate::SshKitError`] when the connection or command fails.
    fn execute(&self, host: &Host, cmd: &Command) -> SshKitResult<CommandResult>;

    /// Upload a local file to a remote path on the target host.
    ///
    /// # Errors
    ///
    /// Returns [`crate::SshKitError`] when the connection or transfer fails.
    fn upload(&self, host: &Host, local: &Path, remote: &Path) -> SshKitResult<()>;

    /// Download a remote file from the target host to a local path.
    ///
    /// # Errors
    ///
    /// Returns [`crate::SshKitError`] when the connection or transfer fails.
    fn download(&self, host: &Host, remote: &Path, local: &Path) -> SshKitResult<()>;
}

#[cfg(feature = "cli")]
pub mod cli;
#[cfg(feature = "ssh2")]
pub mod ssh2;

#[cfg(feature = "cli")]
pub use cli::{
    CliBackend, CliBackendConfig, CliOutput, CliProcessRunner, HostKeyChecking, SystemProcessRunner,
};
#[cfg(feature = "ssh2")]
pub use ssh2::{ChannelStream, Dialer, Ssh2Backend};

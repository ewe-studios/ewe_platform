//! SSH transport backends — swappable implementation.

use std::path::Path;

use crate::command::{Command, CommandResult};
use crate::error::SshKitResult;
use crate::host::Host;

/// Policy for Secure Shell (SSH) host key verification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HostKeyChecking {
    /// Trust a new host key on first connection and reject a changed key.
    #[default]
    AcceptNew,
    /// Require an existing entry in the known hosts file.
    Yes,
    /// Disable host key verification.
    No,
}

impl HostKeyChecking {
    /// Return the OpenSSH `StrictHostKeyChecking` option value.
    #[must_use]
    pub const fn as_ssh_option(self) -> &'static str {
        match self {
            Self::AcceptNew => "accept-new",
            Self::Yes => "yes",
            Self::No => "no",
        }
    }
}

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

#[cfg(any(feature = "cli", feature = "sunset"))]
/// Quote a string safely with single quotes for Portable Operating System Interface (POSIX) shells.
pub(crate) fn shell_quote(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('\'');
    for ch in value.chars() {
        if ch == '\'' {
            out.push_str("'\\''");
        } else {
            out.push(ch);
        }
    }
    out.push('\'');
    out
}

#[cfg(feature = "cli")]
pub mod cli;
#[cfg(feature = "ssh2")]
pub mod ssh2;
#[cfg(feature = "sunset")]
pub mod sunset;

#[cfg(feature = "cli")]
pub use cli::{
    CliBackend, CliBackendConfig, CliOutput, CliProcessRunner, SystemProcessRunner,
};
#[cfg(feature = "ssh2")]
pub use ssh2::{ChannelStream, Dialer, Ssh2Backend};
#[cfg(feature = "sunset")]
pub use sunset::{SunsetBackend, SunsetBackendConfig};

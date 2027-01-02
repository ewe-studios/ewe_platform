//! `foundation_sshkit` — SSH orchestration toolkit.
//!
//! **WHAT:** Modeled on `SSHKit` (Basecamp's Ruby library). Provides `Host`,
//! `Command`, `CommandResult`, the `Backend` trait, `ConnectionPool`, and
//! `Runner` strategies.
//!
//! **HOW:** Uses `ssh2` (libssh2) as the backend, already proven in
//! `foundation_testbed`. The `Backend` trait keeps the transport swappable.

pub mod backends;
pub mod command;
pub mod error;
pub mod host;
#[cfg(feature = "ssh2")]
pub mod pool;
#[cfg(feature = "ssh2")]
pub mod powershell;
pub mod runner;
pub mod shell;

pub use backends::{Backend, HostKeyChecking};
pub use command::{Command, CommandResult};
pub use error::{SshKitError, SshKitResult};
pub use host::Host;
#[cfg(feature = "ssh2")]
pub use pool::ConnectionPool;
pub use runner::Runner;

#[cfg(feature = "cli")]
pub use backends::cli::{
    CliBackend, CliBackendConfig, CliOutput, CliProcessRunner, SystemProcessRunner,
};
#[cfg(feature = "ssh2")]
pub use backends::ssh2::{ChannelStream, Dialer, Ssh2Backend};
#[cfg(feature = "ssh2")]
pub use pool::connect_session;
#[cfg(feature = "sunset")]
pub use backends::sunset::{SunsetBackend, SunsetBackendConfig};

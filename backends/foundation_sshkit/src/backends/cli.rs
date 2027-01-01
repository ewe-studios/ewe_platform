//! Command-line interface (CLI) backend for Secure Shell (SSH) and Secure Copy (SCP).
//!
//! This module executes commands and transfers files through the system `ssh`
//! and `scp` binaries. It does not link `libssh2` or OpenSSL.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use foundation_context::{Clock, Ctx};

use crate::backends::Backend;
use crate::command::{Command, CommandResult};
use crate::error::{SshKitError, SshKitResult};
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

/// Configuration for [`CliBackend`].
///
/// Defaults match standard OpenSSH and server behavior:
/// - `ssh_binary`: `"ssh"`
/// - `scp_binary`: `"scp"`
/// - `connect_timeout`: 30 seconds (matches common OpenSSH and server defaults)
/// - `batch_mode`: `true` (prevents interactive prompts)
/// - `host_key_checking`: [`HostKeyChecking::AcceptNew`]
/// - `known_hosts_file`: `None` (uses the default OpenSSH known hosts file)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliBackendConfig {
    /// Path or name of the `ssh` binary.
    pub ssh_binary: PathBuf,
    /// Path or name of the `scp` binary.
    pub scp_binary: PathBuf,
    /// Maximum time to wait for a TCP and SSH connection.
    pub connect_timeout: Duration,
    /// Enable OpenSSH batch mode to prevent interactive password prompts.
    pub batch_mode: bool,
    /// Policy for OpenSSH `StrictHostKeyChecking`.
    pub host_key_checking: HostKeyChecking,
    /// Optional path to a custom `UserKnownHostsFile`.
    pub known_hosts_file: Option<PathBuf>,
}

impl Default for CliBackendConfig {
    fn default() -> Self {
        Self {
            ssh_binary: PathBuf::from("ssh"),
            scp_binary: PathBuf::from("scp"),
            connect_timeout: Duration::from_secs(30),
            batch_mode: true,
            host_key_checking: HostKeyChecking::AcceptNew,
            known_hosts_file: None,
        }
    }
}

impl CliBackendConfig {
    /// Create a configuration with default settings.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the `ssh` binary path.
    #[must_use]
    pub fn with_ssh_binary(mut self, path: impl Into<PathBuf>) -> Self {
        self.ssh_binary = path.into();
        self
    }

    /// Set the `scp` binary path.
    #[must_use]
    pub fn with_scp_binary(mut self, path: impl Into<PathBuf>) -> Self {
        self.scp_binary = path.into();
        self
    }

    /// Set the connection timeout duration.
    #[must_use]
    pub fn with_connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = timeout;
        self
    }

    /// Enable or disable OpenSSH batch mode.
    #[must_use]
    pub fn with_batch_mode(mut self, enabled: bool) -> Self {
        self.batch_mode = enabled;
        self
    }

    /// Set the host key verification policy.
    #[must_use]
    pub fn with_host_key_checking(mut self, policy: HostKeyChecking) -> Self {
        self.host_key_checking = policy;
        self
    }

    /// Set a custom known hosts file path.
    #[must_use]
    pub fn with_known_hosts_file(mut self, path: impl Into<PathBuf>) -> Self {
        self.known_hosts_file = Some(path.into());
        self
    }
}

/// Captured output from one command-line interface (CLI) process execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliOutput {
    /// Process exit code, or `-1` when a signal terminates the process.
    pub exit_code: i32,
    /// Captured standard output text.
    pub stdout: String,
    /// Captured standard error text.
    pub stderr: String,
}

/// Runner that executes external `ssh` and `scp` processes.
///
/// Inject a mock implementation in tests to avoid spawning real processes.
pub trait CliProcessRunner: Send + Sync {
    /// Execute `program` with `args` and return the captured output.
    ///
    /// # Errors
    ///
    /// Returns [`SshKitError::Operation`] when the process fails to start or finish.
    fn run(&self, program: &Path, args: &[String]) -> SshKitResult<CliOutput>;
}

/// Default process runner that executes operating system binaries.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemProcessRunner;

impl SystemProcessRunner {
    /// Create a system process runner.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl CliProcessRunner for SystemProcessRunner {
    fn run(&self, program: &Path, args: &[String]) -> SshKitResult<CliOutput> {
        let output = std::process::Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .map_err(|err| {
                SshKitError::Operation(format!("failed to run {}: {err}", program.display()))
            })?;

        Ok(CliOutput {
            exit_code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

/// Secure Shell (SSH) backend that runs system `ssh` and `scp` binaries.
pub struct CliBackend {
    config: CliBackendConfig,
    clock: Arc<dyn Clock>,
    runner: Arc<dyn CliProcessRunner>,
}

impl CliBackend {
    /// Create a backend with an explicit configuration, clock, and process runner.
    #[must_use]
    pub fn new(
        config: CliBackendConfig,
        clock: Arc<dyn Clock>,
        runner: Arc<dyn CliProcessRunner>,
    ) -> Self {
        Self {
            config,
            clock,
            runner,
        }
    }

    /// Create a backend from a context using default configuration and the system runner.
    ///
    /// # Errors
    ///
    /// Returns [`SshKitError::MissingClock`] when the context has no clock.
    pub fn from_ctx(ctx: &Ctx) -> SshKitResult<Self> {
        Self::from_ctx_with_config(ctx, CliBackendConfig::default())
    }

    /// Create a backend from a context with custom configuration and the system runner.
    ///
    /// # Errors
    ///
    /// Returns [`SshKitError::MissingClock`] when the context has no clock.
    pub fn from_ctx_with_config(ctx: &Ctx, config: CliBackendConfig) -> SshKitResult<Self> {
        Self::from_ctx_with_runner(ctx, config, Arc::new(SystemProcessRunner::new()))
    }

    /// Create a backend from a context with custom configuration and process runner.
    ///
    /// # Errors
    ///
    /// Returns [`SshKitError::MissingClock`] when the context has no clock.
    pub fn from_ctx_with_runner(
        ctx: &Ctx,
        config: CliBackendConfig,
        runner: Arc<dyn CliProcessRunner>,
    ) -> SshKitResult<Self> {
        let clock = ctx.try_clock().ok_or(SshKitError::MissingClock)?;
        Ok(Self::new(config, clock, runner))
    }

    /// Return the active backend configuration.
    #[must_use]
    pub fn config(&self) -> &CliBackendConfig {
        &self.config
    }

    /// Reject password-only hosts in batch mode before invoking `ssh` or `scp`.
    fn validate_auth(&self, host: &Host) -> SshKitResult<()> {
        if self.config.batch_mode && host.password.is_some() && host.key_paths.is_empty() {
            return Err(SshKitError::Operation(
                "CliBackend requires key-based or ssh-agent authentication in batch mode; password-only authentication is not supported"
                    .to_string(),
            )
            .into());
        }
        Ok(())
    }

    /// Append options shared by `ssh` and `scp`.
    fn push_common_options(&self, host: &Host, args: &mut Vec<String>) {
        if self.config.batch_mode {
            args.push("-o".to_string());
            args.push("BatchMode=yes".to_string());
        }

        args.push("-o".to_string());
        args.push(format!(
            "StrictHostKeyChecking={}",
            self.config.host_key_checking.as_ssh_option()
        ));

        let timeout_secs = self.config.connect_timeout.as_secs().max(1);
        args.push("-o".to_string());
        args.push(format!("ConnectTimeout={timeout_secs}"));

        if let Some(ref known_hosts) = self.config.known_hosts_file {
            args.push("-o".to_string());
            args.push(format!("UserKnownHostsFile={}", known_hosts.display()));
        }

        for key_path in &host.key_paths {
            args.push("-i".to_string());
            args.push(key_path.display().to_string());
        }
    }

    /// Build the argument list for an `ssh` command execution.
    fn build_ssh_args(&self, host: &Host, cmd: &Command) -> Vec<String> {
        let mut args = Vec::new();
        self.push_common_options(host, &mut args);

        args.push("-p".to_string());
        args.push(host.port.to_string());

        if let Some(ref proxy) = host.proxy {
            args.push("-J".to_string());
            args.push(format_jump_spec(proxy));
        }

        if cmd.pty {
            args.push("-tt".to_string());
        }

        args.push(format!("{}@{}", host.user, host.hostname));
        args.push(cmd.to_shell_command());
        args
    }

    /// Build the base argument list for an `scp` file transfer.
    fn build_scp_base_args(&self, host: &Host) -> Vec<String> {
        let mut args = Vec::new();
        self.push_common_options(host, &mut args);

        args.push("-P".to_string());
        args.push(host.port.to_string());

        if let Some(ref proxy) = host.proxy {
            args.push("-o".to_string());
            args.push(format!("ProxyJump={}", format_jump_spec(proxy)));
        }

        args
    }
}

/// Format a jump host chain as an OpenSSH jump specification.
fn format_jump_spec(proxy: &Host) -> String {
    let mut hops = Vec::new();
    let mut current = Some(proxy);
    while let Some(hop) = current {
        if hop.port == 22 {
            hops.push(format!("{}@{}", hop.user, hop.hostname));
        } else {
            hops.push(format!("{}@{}:{}", hop.user, hop.hostname, hop.port));
        }
        current = hop.proxy.as_deref();
    }
    hops.join(",")
}

impl Backend for CliBackend {
    fn execute(&self, host: &Host, cmd: &Command) -> SshKitResult<CommandResult> {
        self.validate_auth(host)?;
        let args = self.build_ssh_args(host, cmd);
        let start = self.clock.now();
        let output = self.runner.run(&self.config.ssh_binary, &args)?;
        let runtime = self.clock.now().saturating_duration_since(start);

        Ok(CommandResult {
            exit_code: output.exit_code,
            stdout: output.stdout,
            stderr: output.stderr,
            runtime,
            host: format!("{}@{}", host.user, host.hostname),
        })
    }

    fn upload(&self, host: &Host, local: &Path, remote: &Path) -> SshKitResult<()> {
        self.validate_auth(host)?;
        let mut args = self.build_scp_base_args(host);
        args.push(local.display().to_string());
        args.push(format!(
            "{}@{}:{}",
            host.user,
            host.hostname,
            remote.display()
        ));

        let output = self.runner.run(&self.config.scp_binary, &args)?;
        if output.exit_code != 0 {
            return Err(SshKitError::Operation(format!(
                "scp upload failed with exit code {}: {}",
                output.exit_code,
                output.stderr.trim()
            ))
            .into());
        }
        Ok(())
    }

    fn download(&self, host: &Host, remote: &Path, local: &Path) -> SshKitResult<()> {
        self.validate_auth(host)?;
        let mut args = self.build_scp_base_args(host);
        args.push(format!(
            "{}@{}:{}",
            host.user,
            host.hostname,
            remote.display()
        ));
        args.push(local.display().to_string());

        let output = self.runner.run(&self.config.scp_binary, &args)?;
        if output.exit_code != 0 {
            return Err(SshKitError::Operation(format!(
                "scp download failed with exit code {}: {}",
                output.exit_code,
                output.stderr.trim()
            ))
            .into());
        }
        Ok(())
    }
}

//! Typed errors for bare-metal Linux host provisioning operations.

use thiserror::Error;

/// Result type for bare-metal provisioning operations.
pub type BaremetalResult<T> = Result<T, BaremetalError>;

/// Errors returned by bare-metal provisioning, hardening, firewall, and audit steps.
#[derive(Debug, Error)]
pub enum BaremetalError {
    /// The caller context does not contain a registered Secure Shell (SSH) service.
    #[error("missing BaremetalSshService in context")]
    MissingSshService,

    /// A configuration field contains an invalid value.
    #[error("invalid bare-metal configuration: {reason}")]
    InvalidConfig {
        /// Plain explanation of the invalid field.
        reason: String,
    },

    /// A remote SSH command exited with a non-zero status code.
    #[error("ssh command failed in step '{step}' on host '{host}' (exit {exit_code}): {stderr}")]
    SshCommandFailed {
        /// Provisioning step name.
        step: &'static str,
        /// Target host name or address.
        host: String,
        /// Rendered shell command string.
        command: String,
        /// Non-zero process exit code.
        exit_code: i32,
        /// Bounded standard error output from the remote host.
        stderr: String,
    },

    /// The SSH transport backend failed to connect or run a command.
    #[error("ssh transport failed in step '{step}' on host '{host}': {message}")]
    SshTransport {
        /// Provisioning step name.
        step: &'static str,
        /// Target host name or address.
        host: String,
        /// Underlying transport error text.
        message: String,
    },

    /// Key-based SSH login verification failed before lockdown.
    #[error("key-based ssh login verification failed on host '{host}': {details}")]
    KeyBootstrapVerificationFailed {
        /// Target host name or address.
        host: String,
        /// Failure details from the verification command.
        details: String,
    },

    /// OpenSSH daemon configuration validation (`sshd -t`) failed.
    #[error("sshd configuration validation failed on host '{host}' (rolled_back={rolled_back}): {details}")]
    SshdValidationFailed {
        /// Target host name or address.
        host: String,
        /// Validation error output from `sshd -t`.
        details: String,
        /// Indicates whether the managed drop-in file was removed.
        rolled_back: bool,
    },

    /// Firewall rule application or activation failed.
    #[error("firewall setup failed for backend '{backend}' on host '{host}': {details}")]
    FirewallFailed {
        /// Target host name or address.
        host: String,
        /// Selected firewall backend name.
        backend: String,
        /// Failure details from the firewall command.
        details: String,
    },

    /// Read-only host verification found one or more unmet requirements.
    #[error("host verification failed on '{host}': {issues:?}")]
    VerificationFailed {
        /// Target host name or address.
        host: String,
        /// List of failed audit checks.
        issues: Vec<String>,
    },

    /// The caller cancelled the operation.
    #[error("bare-metal operation cancelled during step '{step}'")]
    Cancelled {
        /// Provisioning step active when cancellation occurred.
        step: &'static str,
    },
}

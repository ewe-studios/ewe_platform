//! Check which native operations this execution host supports.

use crate::shared::error::{SandboxError, SandboxResult};

/// A local operation exposed by the operator command.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LocalOperation {
    /// Build a Linux kernel.
    Kernel,
    /// Create or manage a local image.
    Image,
}

impl LocalOperation {
    /// Identify the host required when this operation has no native adapter.
    #[must_use]
    pub fn unavailable(self) -> SandboxError {
        let required = match self {
            Self::Kernel => "kernel build requires a Linux build host",
            Self::Image => "local image operations require a Linux or macOS host",
        };
        SandboxError::UnsupportedCapability {
            capability: required.to_string(),
        }
    }
}

/// Check that an operation has a native adapter on the current host.
///
/// # Errors
/// Returns the execution host required for an unavailable operation.
pub fn require_local_operation(operation: LocalOperation) -> SandboxResult<()> {
    match operation {
        LocalOperation::Kernel if cfg!(target_os = "linux") => Ok(()),
        LocalOperation::Image if cfg!(all(unix, feature = "images")) => Ok(()),
        _ => Err(operation.unavailable().into()),
    }
}

#[cfg(all(
    feature = "control",
    any(feature = "libkrun-runner", feature = "installer-runtime"),
    any(target_os = "linux", target_os = "macos")
))]
pub(crate) mod package;

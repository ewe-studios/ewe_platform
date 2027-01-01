//! Modular bare-metal host provisioning, hardening, firewall, and audit steps.

use foundation_sshkit::Command;
use foundation_tasks::Cancellation;

use crate::error::{BaremetalError, BaremetalResult};

pub mod firewall;
pub mod prereqs;
pub mod provision;
pub mod ssh_bootstrap;
pub mod sshd_hardening;
pub mod verify;

/// Return a cancellation error when the caller cancelled the operation.
///
/// # Errors
/// Returns [`BaremetalError::Cancelled`] when `cancellation.is_cancelled()` is `true`.
pub(crate) fn check_cancelled(
    step: &'static str,
    cancellation: &Cancellation,
) -> BaremetalResult<()> {
    if cancellation.is_cancelled() {
        return Err(BaremetalError::Cancelled { step });
    }
    Ok(())
}

/// Wrap `value` in single quotes for safe POSIX shell evaluation.
#[must_use]
pub(crate) fn shell_quote(value: &str) -> String {
    let escaped = value.replace('\'', "'\\''");
    format!("'{escaped}'")
}

/// Build a remote [`Command`], wrapping with `sudo -n sh -c` when `use_sudo` is `true`.
#[must_use]
pub(crate) fn privileged_command(use_sudo: bool, script: &str) -> Command {
    if use_sudo {
        Command::new(format!("sudo -n sh -c {}", shell_quote(script)))
    } else {
        Command::new(script)
    }
}

/// Return the parent directory of an absolute Unix path, or `fallback` if none exists.
#[must_use]
pub(crate) fn parent_dir_of<'a>(path: &'a str, fallback: &'a str) -> &'a str {
    path.rsplit_once('/').map_or(fallback, |(dir, _)| {
        if dir.is_empty() {
            "/"
        } else {
            dir
        }
    })
}

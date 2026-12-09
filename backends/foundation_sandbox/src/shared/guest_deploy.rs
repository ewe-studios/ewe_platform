//! Check the host requirements of a custom guest before artifact transfer.

use serde::{Deserialize, Serialize};

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::ids::DriverId;
use crate::shared::rpc::messages::ProbeResponse;
use crate::shared::spec::GuestArch;

/// The target of an ext4 guest disk and its Linux kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuestBundleTarget {
    /// The driver that must load the disk and kernel.
    pub driver: DriverId,
    /// The architecture of both files.
    pub arch: GuestArch,
}

impl GuestBundleTarget {
    /// Confirm support for an ext4 disk and a custom kernel before sending them.
    /// # Errors
    /// Returns an error when the host does not report the required capabilities.
    pub fn confirm(self, probe: &ProbeResponse) -> SandboxResult<()> {
        if probe.guest_arch != Some(self.arch) {
            return Err(SandboxError::UnsupportedCapability {
                capability: format!("guest architecture {}", self.arch.as_str()),
            }
            .into());
        }

        if self.driver != DriverId::Firecracker {
            return Err(SandboxError::UnsupportedCapability {
                capability: format!("load a custom kernel with {}", self.driver),
            }
            .into());
        }
        if !probe.reports.iter().any(|report| {
            report.driver == self.driver && report.usable && report.capabilities.rootfs_ext4
        }) {
            return Err(SandboxError::UnsupportedCapability {
                capability: format!("boot an ext4 guest with {}", self.driver),
            }
            .into());
        }
        Ok(())
    }
}

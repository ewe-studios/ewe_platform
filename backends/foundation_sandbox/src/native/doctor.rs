//! Read-only checks for native virtualization drivers.

use foundation_context::Ctx;

use crate::shared::driver::{HostCheck, HostReport};
#[cfg(not(all(target_os = "linux", feature = "firecracker", feature = "libkrun")))]
use crate::shared::ids::DriverId;
use crate::shared::limits::SandboxLimits;

/// Select the virtualization drivers to check on this host.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DoctorSelection {
    /// Check Firecracker.
    Firecracker,
    /// Check libkrun.
    Libkrun,
    /// Check Firecracker and libkrun separately.
    All,
}

/// Return one report for each selected driver, including unavailable drivers.
///
/// A report can contain informational checks. Read `HostReport::usable` to
/// determine whether the driver passed the required checks.
pub async fn diagnose(
    ctx: Ctx,
    selection: DoctorSelection,
    limits: SandboxLimits,
) -> Vec<HostReport> {
    let mut reports = Vec::new();
    if selection != DoctorSelection::Libkrun {
        reports.push(firecracker::diagnose(ctx.clone(), &limits).await);
    }
    if selection != DoctorSelection::Firecracker {
        reports.push(libkrun(ctx).await);
    }
    reports
}

#[cfg(all(feature = "libkrun", any(target_os = "linux", target_os = "macos")))]
async fn libkrun(ctx: Ctx) -> HostReport {
    use crate::native::libkrun::driver::LibkrunDriver;
    use crate::shared::driver::SandboxDriver;

    LibkrunDriver::new().probe(ctx).await
}

#[cfg(not(all(feature = "libkrun", any(target_os = "linux", target_os = "macos"))))]
fn libkrun(_ctx: Ctx) -> std::future::Ready<HostReport> {
    std::future::ready(unavailable(
        DriverId::Libkrun,
        "libkrun requires a Linux or macOS build with libkrun support",
    ))
}

#[cfg(not(all(target_os = "linux", feature = "firecracker")))]
mod firecracker {
    use super::{unavailable, Ctx, DriverId, HostReport, SandboxLimits};

    pub(super) fn diagnose(_ctx: Ctx, _limits: &SandboxLimits) -> std::future::Ready<HostReport> {
        std::future::ready(unavailable(
            DriverId::Firecracker,
            "Firecracker requires a Linux build with Firecracker support",
        ))
    }
}

#[cfg(not(all(target_os = "linux", feature = "firecracker", feature = "libkrun")))]
fn unavailable(driver: DriverId, reason: &str) -> HostReport {
    HostReport {
        driver,
        usable: false,
        checks: vec![check("platform", false, reason)],
        capabilities: crate::shared::driver::Capabilities::default(),
    }
}

fn check(name: &str, ok: bool, message: impl Into<String>) -> HostCheck {
    HostCheck {
        name: name.to_string(),
        ok,
        message: message.into(),
    }
}

#[cfg(all(target_os = "linux", feature = "firecracker"))]
mod firecracker;

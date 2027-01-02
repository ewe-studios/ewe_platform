//! Reusable bare-metal Linux host provisioning, OpenSSH hardening, firewall
//! lockdown, prerequisite setup, and read-only auditing.
//!
//! This crate executes remote commands through an injected Secure Shell (SSH)
//! backend from `foundation_sshkit` stored in `foundation_context::Ctx`.

pub mod config;
pub mod error;
pub mod service;
pub mod steps;
pub mod tasks;

pub use config::{
    BaremetalProvisionConfig, BaremetalTarget, FirewallBackend, FirewallConfig, FirewallDefault,
    FirewallRule, HostPrereqsConfig, RootLoginPolicy, SshHardeningConfig, TransportProtocol,
    DEFAULT_BUILD_TOOLCHAIN_PACKAGES,
};
pub use error::{BaremetalError, BaremetalResult};
pub use service::BaremetalSshService;
pub use steps::prereqs::{
    KVM_UDEV_RULE, SCCACHE_CACHE_DIR, USERNS_SYSCTL_CONTENT, USERNS_SYSCTL_PATH,
};
pub use steps::verify::{BaremetalAuditExpectations, BaremetalAuditReport};
pub use tasks::task_set;

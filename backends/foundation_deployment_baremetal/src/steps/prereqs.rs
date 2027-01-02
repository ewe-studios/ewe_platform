//! Bare-metal host prerequisites: Kernel-based Virtual Machine (KVM) udev rule,
//! device checks, Debian packages, Docker Engine, and unattended upgrades.

use foundation_context::Ctx;
use foundation_tasks::Cancellation;
use tracing::info;

use crate::config::{BaremetalTarget, HostPrereqsConfig};
use crate::error::BaremetalResult;
use crate::service::BaremetalSshService;
use crate::steps::{check_cancelled, parent_dir_of, privileged_command, shell_quote};

const STEP_NAME: &str = "prereqs";

/// Shared `sccache` compiler cache directory created when build toolchain setup runs.
pub const SCCACHE_CACHE_DIR: &str = "/var/cache/ewe-sccache";

/// Default managed udev rule granting `kvm` group access to `/dev/kvm`.
pub const KVM_UDEV_RULE: &str =
    r#"KERNEL=="kvm", GROUP="kvm", MODE="0660", OPTIONS+="static_node=kvm""#;

/// Managed system control (`sysctl`) drop-in path that allows unprivileged user namespaces.
pub const USERNS_SYSCTL_PATH: &str = "/etc/sysctl.d/99-ewe-userns.conf";

/// Managed `sysctl` drop-in contents enabling unprivileged user namespaces on Ubuntu 24.04+.
pub const USERNS_SYSCTL_CONTENT: &str =
    "kernel.apparmor_restrict_unprivileged_userns = 0\nkernel.unprivileged_userns_clone = 1\n";

/// Render the managed udev rule for `/dev/kvm` with `GROUP="kvm"` and `mode`.
#[must_use]
pub fn render_kvm_udev_rule(mode: &str) -> String {
    format!(
        r#"KERNEL=="kvm", GROUP="kvm", MODE="{}", OPTIONS+="static_node=kvm""#,
        mode.trim()
    )
}

/// Configure KVM udev rules, verify devices, install packages, Docker, and unattended upgrades.
///
/// # Errors
/// Returns an error when configuration is invalid, the SSH service is missing,
/// a prerequisite check or package command fails, or the task is cancelled.
#[allow(clippy::unused_async)]
pub async fn run(
    ctx: &Ctx,
    target: &BaremetalTarget,
    config: &HostPrereqsConfig,
    cancellation: &Cancellation,
) -> BaremetalResult<()> {
    check_cancelled(STEP_NAME, cancellation)?;
    target.validate()?;
    config.validate()?;
    let service = BaremetalSshService::from_ctx(ctx)?;
    let host = target.to_key_only_ssh_host();

    let use_sudo = target.should_use_sudo();

    if config.configure_kvm_udev {
        info!(host = %target.host, path = %config.kvm_udev_rule_path, mode = %config.kvm_udev_mode, "configuring kvm udev rule");
        let rule_line = format!("{}\n", render_kvm_udev_rule(&config.kvm_udev_mode));
        let parent_dir = parent_dir_of(&config.kvm_udev_rule_path, "/etc/udev/rules.d");
        let path = shell_quote(&config.kvm_udev_rule_path);
        let write_script = format!(
            "mkdir -p {} && printf '%s' {} > {path} && chmod 644 {path}",
            shell_quote(parent_dir),
            shell_quote(&rule_line)
        );
        service.execute_checked(
            STEP_NAME,
            &host,
            &privileged_command(use_sudo, &write_script),
            target.max_error_stderr_bytes,
        )?;

        check_cancelled(STEP_NAME, cancellation)?;
        service.execute_checked(
            STEP_NAME,
            &host,
            &privileged_command(
                use_sudo,
                "udevadm control --reload-rules && udevadm trigger",
            ),
            target.max_error_stderr_bytes,
        )?;
    }

    if config.allow_unprivileged_userns {
        configure_unprivileged_userns(
            service.as_ref(),
            target,
            &host,
            use_sudo,
            cancellation,
        )?;
    }

    if config.require_kvm {
        check_cancelled(STEP_NAME, cancellation)?;
        service.execute_checked(
            STEP_NAME,
            &host,
            &privileged_command(use_sudo, "test -e /dev/kvm"),
            target.max_error_stderr_bytes,
        )?;
    }

    if config.require_tun {
        check_cancelled(STEP_NAME, cancellation)?;
        service.execute_checked(
            STEP_NAME,
            &host,
            &privileged_command(use_sudo, "test -e /dev/net/tun"),
            target.max_error_stderr_bytes,
        )?;
    }

    let packages = collect_apt_packages(config);
    if !packages.is_empty() {
        check_cancelled(STEP_NAME, cancellation)?;
        info!(host = %target.host, packages = ?packages, "installing apt packages");
        let pkg_list = packages.join(" ");
        let apt_script = format!(
            "DEBIAN_FRONTEND=noninteractive apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y {pkg_list}"
        );
        service.execute_checked(
            STEP_NAME,
            &host,
            &privileged_command(use_sudo, &apt_script),
            target.max_error_stderr_bytes,
        )?;
    }

    if config.install_build_toolchain {
        ensure_sccache_cache_dir(
            service.as_ref(),
            target,
            &host,
            use_sudo,
            config,
            cancellation,
        )?;
    }

    enable_host_services(service.as_ref(), target, &host, use_sudo, config, cancellation)?;

    Ok(())
}

fn configure_unprivileged_userns(
    service: &BaremetalSshService,
    target: &BaremetalTarget,
    host: &foundation_sshkit::Host,
    use_sudo: bool,
    cancellation: &Cancellation,
) -> BaremetalResult<()> {
    check_cancelled(STEP_NAME, cancellation)?;
    info!(
        host = %target.host,
        path = USERNS_SYSCTL_PATH,
        "configuring unprivileged user namespaces sysctl"
    );
    let parent_dir = parent_dir_of(USERNS_SYSCTL_PATH, "/etc/sysctl.d");
    let path = shell_quote(USERNS_SYSCTL_PATH);
    let write_script = format!(
        "mkdir -p {} && printf '%s' {} > {path} && chmod 644 {path}",
        shell_quote(parent_dir),
        shell_quote(USERNS_SYSCTL_CONTENT)
    );
    service.execute_checked(
        STEP_NAME,
        host,
        &privileged_command(use_sudo, &write_script),
        target.max_error_stderr_bytes,
    )?;

    for cmd in [
        "sysctl -w kernel.apparmor_restrict_unprivileged_userns=0 || true",
        "sysctl -w kernel.unprivileged_userns_clone=1 || true",
    ] {
        check_cancelled(STEP_NAME, cancellation)?;
        service.execute_checked(
            STEP_NAME,
            host,
            &privileged_command(use_sudo, cmd),
            target.max_error_stderr_bytes,
        )?;
    }

    Ok(())
}

fn ensure_sccache_cache_dir(
    service: &BaremetalSshService,
    target: &BaremetalTarget,
    host: &foundation_sshkit::Host,
    use_sudo: bool,
    config: &HostPrereqsConfig,
    cancellation: &Cancellation,
) -> BaremetalResult<()> {
    check_cancelled(STEP_NAME, cancellation)?;
    let cache_dir = shell_quote(SCCACHE_CACHE_DIR);
    let script = if let Some(user) = &config.install_rustup_for_user {
        info!(
            host = %target.host,
            dir = SCCACHE_CACHE_DIR,
            user = %user,
            "ensuring sccache cache directory for user"
        );
        let owner = shell_quote(&format!("{user}:{user}"));
        format!("mkdir -p {cache_dir} && chown -R {owner} {cache_dir}")
    } else {
        info!(
            host = %target.host,
            dir = SCCACHE_CACHE_DIR,
            "ensuring shared sccache cache directory"
        );
        format!("mkdir -p {cache_dir} && chmod 1777 {cache_dir}")
    };
    service.execute_checked(
        STEP_NAME,
        host,
        &privileged_command(use_sudo, &script),
        target.max_error_stderr_bytes,
    )?;
    Ok(())
}

fn collect_apt_packages(config: &HostPrereqsConfig) -> Vec<String> {
    let mut packages = config.apt_packages.clone();
    if config.install_build_toolchain {
        for pkg in &config.build_toolchain_packages {
            if !packages.iter().any(|existing| existing == pkg) {
                packages.push(pkg.clone());
            }
        }
    }
    if config.enable_unattended_upgrades && !packages.iter().any(|p| p == "unattended-upgrades") {
        packages.push("unattended-upgrades".to_owned());
    }
    if config.install_docker {
        for pkg in ["docker.io", "docker-compose-v2", "docker-buildx"] {
            if !packages.iter().any(|existing| existing == pkg) {
                packages.push(pkg.to_owned());
            }
        }
    }
    packages
}

fn enable_host_services(
    service: &BaremetalSshService,
    target: &BaremetalTarget,
    host: &foundation_sshkit::Host,
    use_sudo: bool,
    config: &HostPrereqsConfig,
    cancellation: &Cancellation,
) -> BaremetalResult<()> {
    if config.install_docker {
        check_cancelled(STEP_NAME, cancellation)?;
        info!(host = %target.host, "enabling docker service");
        service.execute_checked(
            STEP_NAME,
            host,
            &privileged_command(use_sudo, "systemctl enable --now docker"),
            target.max_error_stderr_bytes,
        )?;
    }

    if config.enable_unattended_upgrades {
        check_cancelled(STEP_NAME, cancellation)?;
        info!(host = %target.host, "enabling unattended-upgrades");
        service.execute_checked(
            STEP_NAME,
            host,
            &privileged_command(
                use_sudo,
                "dpkg-reconfigure -f noninteractive unattended-upgrades && systemctl enable --now unattended-upgrades",
            ),
            target.max_error_stderr_bytes,
        )?;
    }

    if let Some(user) = &config.install_rustup_for_user {
        check_cancelled(STEP_NAME, cancellation)?;
        info!(host = %target.host, user = %user, "ensuring rustup minimal profile for user");
        let rustup_script = format!(
            "if [ ! -x ~{user}/.cargo/bin/rustup ]; then su - {} -c 'curl --proto \"=https\" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal'; fi",
            shell_quote(user),
        );
        service.execute_checked(
            STEP_NAME,
            host,
            &privileged_command(use_sudo, &rustup_script),
            target.max_error_stderr_bytes,
        )?;
    }

    Ok(())
}

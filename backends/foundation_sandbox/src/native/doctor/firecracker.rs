use std::path::{Path, PathBuf};

use foundation_compact::rng::Rng as _;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{AsyncVfsFile as _, OpenMode};
use futures::future::{select, Either};
use futures::FutureExt as _;

use super::{check, Ctx, HostReport, SandboxLimits};
use crate::native::driver_files::{device_is_openable, files};
use crate::native::firecracker::driver::FirecrackerDriver;
use crate::native::firecracker_network::{PROBE_NAMESPACE_OK, PROBE_TAP_OK};
use crate::shared::driver::SandboxDriver;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::{ProcessExit, ProcessSpec, SandboxHost};

pub(super) async fn diagnose(ctx: Ctx, limits: &SandboxLimits) -> HostReport {
    let mut report = FirecrackerDriver::new().probe(ctx.clone()).await;
    details(&ctx, limits, &mut report).await;
    report
}

pub(super) async fn details(ctx: &Ctx, limits: &SandboxLimits, report: &mut HostReport) {
    let Ok(host) = SandboxHost::from_ctx(ctx) else {
        return;
    };
    let tun = match files(ctx) {
        Ok(files) => device_is_openable(&files, "/dev/net/tun").await,
        Err(_) => false,
    };
    report.checks.push(check(
        "tun",
        tun,
        if tun {
            "/dev/net/tun can be opened for reading and writing"
        } else {
            "cannot open /dev/net/tun for reading and writing. Load the tun module and grant access"
        },
    ));

    let utility = run_probe(
        ctx,
        &host,
        limits,
        "unshare".into(),
        vec!["--version".into()],
    )
    .await;
    let unshare_ok = utility
        .as_ref()
        .is_ok_and(|result| result.exit.code == Some(0));
    report.checks.push(check(
        "unshare",
        unshare_ok,
        if unshare_ok {
            "the unshare utility is available"
        } else {
            "the unshare utility is unavailable. The network helper calls the kernel directly"
        },
    ));

    let network = run_network_probe(ctx, &host, limits).await;
    let (namespace_ok, tap_ok, network_ok, details) = match network {
        Ok(result) => (
            result.stdout.lines().any(|line| line == PROBE_NAMESPACE_OK),
            result.stdout.lines().any(|line| line == PROBE_TAP_OK),
            result.exit.code == Some(0),
            result.stderr,
        ),
        Err(error) => (false, false, false, error),
    };
    report.checks.push(check(
        "namespace",
        namespace_ok,
        if namespace_ok {
            "can create private user and network namespaces".to_string()
        } else {
            format!("cannot create private user and network namespaces. {details}")
        },
    ));
    report.checks.push(check(
        "tap",
        tap_ok,
        if tap_ok {
            "can attach a virtual Ethernet interface (TAP)".to_string()
        } else if namespace_ok {
            format!("cannot attach a virtual Ethernet interface (TAP). {details}")
        } else {
            "cannot check TAP because the namespace probe failed".to_string()
        },
    ));
    if namespace_ok && tap_ok {
        report.checks.push(check(
            "packet_socket",
            network_ok,
            if network_ok {
                "can open the packet socket".to_string()
            } else {
                details
            },
        ));
    }

    report.capabilities.network_host = tun && namespace_ok && tap_ok && network_ok;
    #[cfg(feature = "cli")]
    check_jail(ctx, &host, report).await;
}

#[cfg(feature = "cli")]
#[cfg_attr(
    not(feature = "installer-runtime"),
    allow(
        clippy::unused_async,
        reason = "the installer-runtime feature awaits the jailer check"
    )
)]
async fn check_jail(ctx: &Ctx, host: &SandboxHost, report: &mut HostReport) {
    #[cfg(not(feature = "installer-runtime"))]
    let _ = host;
    match crate::native::firecracker::jailer::policy(
        ctx,
        crate::shared::spec::FirecrackerLaunch::HostDefault,
    ) {
        Err(error) => {
            report.usable = false;
            report.checks.push(check(
                "jail",
                false,
                format!(
                    "Ask an administrator to configure the Firecracker jail. {}",
                    error.current_context()
                ),
            ));
        }
        Ok(Some(policy)) => {
            match policy.check_host() {
                Ok(()) => report.checks.push(check(
                    "jail",
                    true,
                    "The account and jail directories meet the host requirements.",
                )),
                Err(error) => {
                    report.usable = false;
                    report.checks.push(check(
                        "jail",
                        false,
                        format!(
                            "Ask an administrator to check jail permissions and mounts. {error}"
                        ),
                    ));
                }
            }
            #[cfg(feature = "installer-runtime")]
            {
                use crate::native::install::artifact;
                let path = host.config.cache_dir.join("tools/jailer");
                let release = artifact::firecracker_release(crate::shared::spec::GuestArch::host());
                let result = match files(ctx) {
                    Ok(fs) => artifact::matches_executable(&fs, &path, release.jailer_sha256).await,
                    Err(error) => Err(error),
                };
                let (ok, message) = match result {
                    Ok(true) => (true, "The jailer matches the release.".to_string()),
                    Ok(false) => (
                        false,
                        "Run ewe_sandbox install to restore the jailer.".to_string(),
                    ),
                    Err(error) => (
                        false,
                        format!("Cannot verify the jailer. {}", error.current_context()),
                    ),
                };
                report.usable &= ok;
                report.checks.push(check("jailer", ok, message));
            }
        }
        Ok(None) => {}
    }
}

async fn run_network_probe(
    ctx: &Ctx,
    host: &SandboxHost,
    limits: &SandboxLimits,
) -> Result<ProbeResult, String> {
    let program = host.config.firecracker_net_path.clone().ok_or_else(|| {
        "cannot find the Firecracker network helper. Install the matching host package".to_string()
    })?;
    run_probe(
        ctx,
        host,
        limits,
        program,
        vec!["fc_net".into(), "--probe".into()],
    )
    .await
    .map_err(|error| error.to_string())
}

struct ProbeResult {
    exit: ProcessExit,
    stdout: String,
    stderr: String,
}

async fn run_probe(
    ctx: &Ctx,
    host: &SandboxHost,
    limits: &SandboxLimits,
    program: PathBuf,
    args: Vec<String>,
) -> SandboxResult<ProbeResult> {
    let nonce = ctx
        .rng()
        .lock()
        .map_err(|_| io_error("random source is locked"))?
        .next_u64();
    let dir = host.config.state_dir.join(format!("doctor-{nonce:016x}"));
    let files = files(ctx)?;
    files
        .create_directory_tree_async(host.config.state_dir.clone(), 0o700)
        .await
        .map_err(|error| io_error(error.to_string()))?;
    let staged = files
        .create_staging_directory_async(dir.clone(), 0o700)
        .await
        .map_err(|error| io_error(error.to_string()))?;
    let files = files.with_staging_lifetime(&staged);
    probe_in_directory(ctx, host, limits, &files, &dir, program, args).await
}

async fn probe_in_directory(
    ctx: &Ctx,
    host: &SandboxHost,
    limits: &SandboxLimits,
    files: &NativeFs,
    dir: &Path,
    program: PathBuf,
    args: Vec<String>,
) -> SandboxResult<ProbeResult> {
    let timer = ctx
        .require_env()
        .map_err(|error| io_error(error.to_string()))?
        .timer()
        .ok_or(SandboxError::HostNotConfigured)?;
    let deadline = ctx.clock().now() + limits.rpc_timeout;
    let stdout = dir.join("stdout");
    let stderr = dir.join("stderr");
    let child = host
        .processes
        .spawn(ProcessSpec {
            program,
            args,
            env: Vec::new(),
            cwd: dir.to_path_buf(),
            stdout: stdout.clone(),
            stderr: stderr.clone(),
            kill_with_parent: true,
            extra_fds: Vec::new(),
        })
        .await?;
    let exit = match select(
        child.wait(),
        timer.sleep_until(ctx.clone(), deadline).boxed(),
    )
    .await
    {
        Either::Left((exit, _)) => exit?,
        Either::Right(((), pending)) => {
            drop(pending);
            child.signal(libc::SIGKILL)?;
            child.wait().await?;
            return Err(io_error("host process timed out").into());
        }
    };
    Ok(ProbeResult {
        exit,
        stdout: String::from_utf8_lossy(
            &read_probe(files, stdout, limits.max_error_message).await?,
        )
        .into_owned(),
        stderr: String::from_utf8_lossy(
            &read_probe(files, stderr, limits.max_error_message).await?,
        )
        .trim()
        .to_string(),
    })
}

async fn read_probe(files: &NativeFs, path: PathBuf, maximum: usize) -> SandboxResult<Vec<u8>> {
    let file = files
        .open_path_async(path, OpenMode::Read)
        .await
        .map_err(|error| io_error(error.to_string()))?;
    file.read_at_async(maximum, 0)
        .await
        .map_err(|error| io_error(error.to_string()).into())
}

fn io_error(message: impl Into<String>) -> SandboxError {
    SandboxError::Io {
        op: "doctor probe".to_string(),
        message: message.into(),
    }
}

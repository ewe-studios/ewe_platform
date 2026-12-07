//! Install and check the local tools, or check a remote execution host.

#[cfg(unix)]
pub mod artifact;
#[cfg(unix)]
mod system;

use std::path::{Path, PathBuf};

use foundation_context::Ctx;

use crate::cli::install::InstallArgs;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use crate::cli::install::InstallDriver;
use crate::shared::control::{SandboxProvider, SandboxRpcClient};
use crate::shared::driver::HostReport;
#[cfg(unix)]
use crate::shared::host::SandboxHost;
use crate::shared::spec::GuestArch;

type InstallResult<T = ()> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

/// Default location of the installed Firecracker executable.
#[must_use]
pub fn managed_firecracker(cache: &Path) -> PathBuf {
    cache.join("tools/firecracker")
}

/// Default location of the installed Linux guest executable.
#[must_use]
pub fn managed_guest(cache: &Path, arch: GuestArch) -> PathBuf {
    cache
        .join("tools/guest")
        .join(arch.as_str())
        .join("agent_sandbox")
}

/// Install local tools or report the capabilities of a remote execution host.
///
/// # Errors
/// Returns an error if acquisition, verification or a required capability check fails.
pub async fn run(ctx: &Ctx, args: InstallArgs) -> InstallResult {
    let remote = args
        .remote
        .connect
        .clone()
        .or_else(|| std::env::var("EWE_SANDBOX_CONNECT").ok());
    if let Some(endpoint) = remote {
        if args.driver.is_some() || args.demo {
            return Err(failure(
                "omit --driver and --demo when you check a remote execution host",
            ));
        }
        return check_remote(ctx, args, &endpoint).await;
    }
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        local(ctx, &args).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        Err(failure(format!(
            "{} {} requires a configured execution host. Run `agent_sandbox install` on a Linux host. \
             On that host, start `agent_sandbox serve --listen tcp:<host>:<port> --token-file <file>`. \
             Then run `agent_sandbox install --connect tcp:<host>:<port> --token-file <file>` here.",
            std::env::consts::OS,
            std::env::consts::ARCH
        )))
    }
}

async fn check_remote(ctx: &Ctx, args: InstallArgs, endpoint: &str) -> InstallResult {
    use crate::shared::{host::SandboxHost, Secret};

    let mut client = SandboxRpcClient::connect(
        ctx.clone(),
        crate::cli::parse_connect(endpoint).map_err(failure)?,
        crate::shared::limits::SandboxLimits::default(),
    )?;
    let token = if let Some(path) = args.remote.token_file {
        let host = SandboxHost::from_ctx(ctx)?;
        let bytes = host
            .fs
            .read(&path, host.config.artifact_limits.max_error_message)?;
        let text = std::str::from_utf8(&bytes)?;
        let first = text.lines().next().unwrap_or_default().trim();
        if first.is_empty() {
            return Err(failure("the token file is empty"));
        }
        Some(Secret::new(first))
    } else {
        std::env::var("EWE_SANDBOX_TOKEN")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .map(|value| Secret::new(value.trim()))
    };
    if let Some(token) = token {
        client = client.with_token(token);
    }
    let reports = client.probe().await?;
    println!("Execution host {endpoint}");
    let mut usable = false;
    for report in &reports {
        usable |= report.usable;
        print_report(report);
    }
    if usable {
        return Ok(());
    }
    Err(failure(
        "install the runtime on the remote execution host and retry",
    ))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
async fn local(ctx: &Ctx, args: &InstallArgs) -> InstallResult {
    use crate::shared::driver::SandboxDriver;
    use std::sync::Arc;

    let arch = match std::env::consts::ARCH {
        "aarch64" => GuestArch::Aarch64,
        "x86_64" if cfg!(target_os = "linux") => GuestArch::X86_64,
        other => {
            return Err(failure(format!(
                "no native runtime package for {} {other}",
                std::env::consts::OS
            )));
        }
    };
    let selected = args.driver.unwrap_or(if cfg!(target_os = "macos") {
        InstallDriver::Krun
    } else {
        InstallDriver::Firecracker
    });
    if args.demo && (selected != InstallDriver::Firecracker || arch != GuestArch::X86_64) {
        return Err(failure("the Firecracker example builds on x86-64 Linux"));
    }
    let driver: Box<dyn SandboxDriver> = match selected {
        #[cfg(all(target_os = "linux", feature = "firecracker"))]
        InstallDriver::Firecracker => {
            Box::new(crate::native::firecracker::driver::FirecrackerDriver::new())
        }
        #[cfg(feature = "libkrun")]
        InstallDriver::Krun => Box::new(crate::native::libkrun::LibkrunDriver::new()),
        #[allow(
            unreachable_patterns,
            reason = "release builds can include both drivers"
        )]
        _ => {
            return Err(failure(format!(
                "this {} build has no {selected:?} driver",
                std::env::consts::OS
            )));
        }
    };
    println!("Execution host {} {}", std::env::consts::OS, arch.as_str());
    let mut host = SandboxHost::from_ctx(ctx)?;
    let tools_dir = host.config.cache_dir.join("tools");
    host.fs.create_dir_all(&tools_dir, 0o700)?;
    let lock_path = tools_dir.join(".lock");
    if !host.fs.exists(&lock_path) {
        host.fs.write(&lock_path, b"")?;
    }
    let lock = host.fs.lock_exclusive(&lock_path)?;
    let stage = host.fs.canonicalize(&tools_dir)?.join(".install");
    host.fs.remove_dir_all(&stage)?;
    host.fs.create_dir_all(&stage, 0o700)?;
    let tools = system::SystemTools::discover();

    let result = async {
        let scoped = ctx.fork();
        let mut config = (*host.config).clone();
        let mut errors = Vec::new();
        #[cfg(target_os = "macos")]
        let allow_guest_update = true;
        #[cfg(target_os = "linux")]
        let mut allow_guest_update = true;
        #[cfg(target_os = "linux")]
        if selected == InstallDriver::Firecracker {
            if !args.check {
                match install_firecracker(ctx, &host, &stage, arch).await {
                    Ok(path) => config.firecracker_path = Some(path),
                    Err(error) => {
                        errors.push(error.to_string());
                        allow_guest_update = false;
                    }
                }
            }
            if let Err(error) = system::linux_dependencies(&host, &stage, &tools, args.demo, args.check).await {
                errors.push(error.to_string());
            }
        }
        if !args.check && allow_guest_update {
            match install_guest(&host, &stage, arch) {
                Ok(Some(path)) => config.slave_path = Some(path),
                Ok(None) => {}
                Err(error) => errors.push(error.to_string()),
            }
        }
        host.config = Arc::new(config);
        scoped.store(host.clone());
        #[cfg(target_os = "macos")]
        if selected == InstallDriver::Krun && !args.check {
            let before = driver.probe(scoped.clone()).await;
            if before.checks.iter().any(|check| check.name == "libkrun" && !check.ok) {
                let result = if let Some(brew) = tools.find("brew") {
                    tools.run(&host, &stage, brew, vec!["install".into(), "libkrun".into()]).await.map(|_| ())
                } else {
                    Err(failure("install Homebrew, then retry to install its libkrun package"))
                };
                if let Err(error) = result {
                    errors.push(error.to_string());
                }
            }
        }
        #[cfg(target_os = "macos")]
        if let Some(path) = &host.config.krun_runner_path {
            let args = vec!["--verify".into(), "--strict".into(), path.display().to_string()];
            if let Err(error) = tools.run(&host, &stage, "/usr/bin/codesign".into(), args).await {
                errors.push(format!("the libkrun runner signature is invalid. Install the signed package. {error}"));
            }
        }
        let report = driver.probe(scoped).await;
        print_report(&report);
        #[cfg(target_os = "linux")]
        if selected == InstallDriver::Firecracker {
            let tun = host.fs.is_openable_read_write(Path::new("/dev/net/tun"));
            if tun {
                println!("ok: can open /dev/net/tun");
            } else {
                errors.push("cannot open /dev/net/tun for reading and writing. Load the tun module and grant this user access.".to_string());
            }
            if let Some(program) = &host.config.firecracker_net_path {
                let mut argv = vec!["--probe".to_string()];
                if crate::shared::host::is_unified_program(program) {
                    argv.insert(0, "fc_net".to_string());
                }
                if let Err(error) = tools.run(&host, &stage, program.clone(), argv).await {
                    errors.push(format!("private user and network namespace check failed. Check the host namespace policy. {error}"));
                } else {
                    println!("ok: can create a private network and attach a TAP device");
                }
            } else {
                errors.push("cannot find the Firecracker network helper. Install the matching Linux host package.".to_string());
            }
        }
        if !report.usable {
            errors.push(format!("the {} driver has missing requirements", report.driver));
        }
        if errors.is_empty() {
            return Ok(());
        }
        Err(failure(errors.join("\n")))
    }.await;
    let cleanup = host.fs.remove_dir_all(&stage);
    drop(lock);
    result?;
    cleanup?;
    Ok(())
}

#[cfg(target_os = "linux")]
async fn install_firecracker(
    ctx: &Ctx,
    host: &SandboxHost,
    stage: &Path,
    arch: GuestArch,
) -> InstallResult<PathBuf> {
    use crate::native::artifacts::{ArtifactKind, ArtifactSpec, ArtifactStore};
    use flate2::read::GzDecoder;

    let selected = artifact::firecracker_release(arch);
    let path = managed_firecracker(&host.config.cache_dir);
    if artifact::matches_executable(host.fs.as_ref(), &path, selected.executable_sha256)? {
        println!("ok: verified Firecracker at {}", path.display());
        return Ok(path);
    }
    let version = selected.version;
    let binary = format!("firecracker-v{version}-{}", arch.as_str());
    let member = PathBuf::from(format!("release-v{version}-{}", arch.as_str())).join(&binary);
    let spec = ArtifactSpec {
        name: binary.clone(),
        url: format!(
            "https://github.com/firecracker-microvm/firecracker/releases/download/v{version}/{binary}.tgz"
        ),
        sha256: selected.archive_sha256.to_string(),
        kind: ArtifactKind::File,
    };
    let store = ArtifactStore::new(ctx.clone(), host.fs.clone(), stage.join("downloads"));
    let archive = store.ensure(&spec).await?;
    let mut archive = tar::Archive::new(GzDecoder::new(host.fs.open_read(&archive)?));
    for entry in archive.entries()? {
        let mut entry = entry?;
        if entry.path()?.as_ref() == member.as_path() && entry.header().entry_type().is_file() {
            artifact::activate_executable(
                host.fs.as_ref(),
                &mut entry,
                &stage.join("firecracker"),
                &path,
                selected.executable_sha256,
            )?;
            println!("ok: installed Firecracker at {}", path.display());
            return Ok(path);
        }
    }
    Err(failure(format!(
        "the pinned archive contains no {}",
        member.display()
    )))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn install_guest(
    host: &SandboxHost,
    stage: &Path,
    arch: GuestArch,
) -> InstallResult<Option<PathBuf>> {
    #[cfg(sandbox_embedded_guest)]
    let packaged = Some((
        include_bytes!(env!("FOUNDATION_SANDBOX_EMBED_GUEST")).as_slice(),
        env!("FOUNDATION_SANDBOX_GUEST_SHA256"),
    ));
    #[cfg(not(sandbox_embedded_guest))]
    let packaged: Option<(&[u8], &str)> = None;

    let Some((mut bytes, digest)) = packaged else {
        if host
            .config
            .slave_path
            .as_ref()
            .is_some_and(|path| host.fs.exists(path))
        {
            return Ok(None);
        }
        return Err(failure(
            "this build has no bundled Linux guest. Install the matching release package.",
        ));
    };
    let path = managed_guest(&host.config.cache_dir, arch);
    if artifact::matches_executable(host.fs.as_ref(), &path, digest)? {
        println!(
            "ok: verified Linux {} guest at {}",
            arch.as_str(),
            path.display()
        );
        return Ok(Some(path));
    }
    host.fs
        .create_dir_all(path.parent().expect("managed guest has a parent"), 0o700)?;
    artifact::activate_executable(
        host.fs.as_ref(),
        &mut bytes,
        &stage.join("guest"),
        &path,
        digest,
    )?;
    println!(
        "ok: installed Linux {} guest at {}",
        arch.as_str(),
        path.display()
    );
    Ok(Some(path))
}

fn print_report(report: &HostReport) {
    println!(
        "{} {}",
        report.driver,
        if report.usable {
            "ready"
        } else {
            "unavailable"
        }
    );
    for check in &report.checks {
        println!(
            "{}: {}: {}",
            if check.ok { "ok" } else { "missing" },
            check.name,
            check.message
        );
    }
}

fn failure(message: impl Into<String>) -> Box<dyn std::error::Error + Send + Sync> {
    std::io::Error::other(message.into()).into()
}

//! Resolve the private runtime of an installed linked Linux package.

#[derive(Clone)]
pub(crate) struct LinkedPackage {
    pub(crate) executable: std::path::PathBuf,
    pub(crate) runner_override: bool,
}

pub(crate) async fn use_packaged_runner(ctx: &foundation_context::Ctx) -> Result<(), String> {
    use crate::shared::host::SandboxHost;
    use foundation_nativeapis::native::vfs::NativeFs;
    use std::{os::unix::fs::MetadataExt as _, path::Path};

    let Some(package) = ctx.get::<LinkedPackage>() else {
        return Ok(());
    };
    let required = option_env!("EWE_SANDBOX_FULL_LINUX_PACKAGE") == Some("1");
    let missing = || {
        if required {
            Err("the linked operator must run from its verified Linux package".to_string())
        } else {
            Ok(())
        }
    };
    let Some(bin) = package.executable.parent() else {
        return missing();
    };
    let Some(version) = bin.parent() else {
        return missing();
    };
    if bin.file_name() != Some(std::ffi::OsStr::new("bin")) {
        return missing();
    }
    let files = ctx
        .get::<NativeFs>()
        .ok_or("the host file system is unavailable")?;
    let manifest = version.join("SHA256SUMS");
    // Standalone development operators do not supply a package manifest.
    if let Err(error) = files.inspect_path_async(manifest.clone()).await {
        use foundation_nativeapis::shared::vfs::VfsError;
        return match error.current_context() {
            VfsError::NotFound { .. } => missing(),
            VfsError::Io { source } if source.kind() == std::io::ErrorKind::NotFound => missing(),
            _ => Err(error.to_string()),
        };
    }

    // The installed version stays at a stable path, including across upgrades.
    let privileged = is_host_root(&files).await?;
    let check = async |path: &Path, directory: bool| {
        let metadata = files
            .inspect_path_async(path.to_path_buf())
            .await
            .map_err(|error| format!("inspect package path {}: {error}", path.display()))?;
        if metadata.is_dir() != directory
            || (!directory && !metadata.is_file())
            || metadata.mode() & 0o022 != 0
            || (privileged && metadata.uid() != 0)
        {
            return Err(format!("unsafe sandbox package path {}", path.display()));
        }
        Ok(())
    };
    let runner = bin.join("agent-sandbox-krun");
    let libraries = version.join("lib/ewe-sandbox");
    for path in [
        &package.executable,
        &manifest,
        &runner,
        &libraries.join("libkrun.so.1"),
        &libraries.join("libkrunfw.so.5"),
    ] {
        check(path, false).await?;
    }
    for path in [bin, &version.join("lib"), &libraries] {
        check(path, true).await?;
    }
    check(version, true).await?;
    if privileged {
        for parent in version.ancestors().skip(1) {
            check(parent, true).await?;
        }
    }

    let mut host = SandboxHost::from_ctx(ctx).map_err(|error| error.to_string())?;
    let config = std::sync::Arc::make_mut(&mut host.config);
    if !package.runner_override {
        config.krun_runner_path = Some(runner);
    }
    if config.libkrun_path.is_none() {
        config.libkrun_path = Some(libraries.join("libkrun.so.1"));
    }
    ctx.store(host);
    Ok(())
}
/// Root inside an unprivileged user namespace cannot modify host-owned files.
async fn is_host_root(
    files: &foundation_nativeapis::native::vfs::NativeFs,
) -> Result<bool, String> {
    // SAFETY: Reading the effective identity does not change the process.
    if unsafe { libc::geteuid() } != 0 {
        return Ok(false);
    }
    // The Linux kernel allows at most 340 user ID ranges. The read budget
    // covers every range, even with three full-width 32-bit values.
    let mapping = files
        .read_file_prefix_async("/proc/self/uid_map".into(), 16 * 1024)
        .await
        .map_err(|error| format!("read the Linux user namespace identity: {error}"))?;
    let identity = std::str::from_utf8(&mapping)
        .map_err(|_| "invalid Linux user namespace identity")?
        .lines()
        .find_map(|range| {
            let mut columns = range.split_ascii_whitespace();
            (columns.next()? == "0").then_some(columns.next()?)
        })
        .ok_or("missing Linux root user namespace identity")?;
    Ok(identity == "0")
}

//! Native package and program calls.

use std::path::{Path, PathBuf};

use crate::shared::host::{ProcessSpec, SandboxHost};

use super::{failure, InstallResult};

/// The environment passed to external package tools.
pub(super) struct SystemTools {
    env: Vec<(String, String)>,
}

impl SystemTools {
    pub(super) fn discover() -> Self {
        let env = [
            "HOME",
            "PATH",
            "TMPDIR",
            "http_proxy",
            "https_proxy",
            "no_proxy",
            "HTTP_PROXY",
            "HTTPS_PROXY",
            "NO_PROXY",
        ]
        .into_iter()
        .filter_map(|name| {
            std::env::var(name)
                .ok()
                .map(|value| (name.to_string(), value))
        })
        .collect();
        Self { env }
    }

    pub(super) fn find(&self, name: &str) -> Option<PathBuf> {
        self.env
            .iter()
            .find(|(key, _)| key == "PATH")
            .into_iter()
            .flat_map(|(_, path)| std::env::split_paths(path))
            .chain(
                ["/usr/sbin", "/sbin", "/opt/homebrew/bin"]
                    .into_iter()
                    .map(PathBuf::from),
            )
            .map(|directory| directory.join(name))
            .find(|candidate| candidate.is_file())
    }

    pub(super) async fn run(
        &self,
        host: &SandboxHost,
        stage: &Path,
        program: PathBuf,
        args: Vec<String>,
    ) -> InstallResult<String> {
        let stdout = stage.join("stdout");
        let stderr = stage.join("stderr");
        host.fs.remove_file(&stdout)?;
        host.fs.remove_file(&stderr)?;
        let child = host.processes.spawn(ProcessSpec {
            program: program.clone(),
            args,
            env: self.env.clone(),
            cwd: stage.to_path_buf(),
            stdout: stdout.clone(),
            stderr: stderr.clone(),
            kill_with_parent: true,
            extra_fds: vec![],
        })?;
        let status = child.wait().await?;
        if status.code == Some(0) {
            let max = host.config.artifact_limits.max_error_message;
            return Ok(String::from_utf8_lossy(&host.fs.tail(&stdout, max)?)
                .trim()
                .to_string());
        }
        let max = host.config.artifact_limits.max_error_message;
        let mut output = host.fs.tail(&stderr, max)?;
        if output.is_empty() {
            output = host.fs.tail(&stdout, max)?;
        }
        Err(failure(format!(
            "{} failed ({status:?}): {}",
            program.display(),
            String::from_utf8_lossy(&output).trim()
        )))
    }
}

#[cfg(target_os = "linux")]
pub(super) async fn linux_dependencies(
    host: &SandboxHost,
    stage: &Path,
    tools: &SystemTools,
    demo: bool,
    check: bool,
) -> InstallResult {
    // These tools are installed from the distribution's signed package index.
    let mut required = vec![("mkfs.ext4", "e2fsprogs", "e2fsprogs")];
    if demo {
        required.extend([
            ("debugfs", "e2fsprogs", "e2fsprogs"),
            ("debootstrap", "debootstrap", "debootstrap"),
            ("python3", "python3", "python3"),
            ("curl", "curl", "curl"),
            ("tar", "tar", "tar"),
            ("xz", "xz-utils", "xz"),
            ("make", "make", "make"),
            ("gcc", "build-essential", "gcc"),
            ("g++", "build-essential", "gcc-c++"),
            ("protoc", "protobuf-compiler", "protobuf-compiler"),
            ("bison", "bison", "bison"),
            ("flex", "flex", "flex"),
            ("bc", "bc", "bc"),
            ("readelf", "binutils", "binutils"),
            ("pkg-config", "pkg-config", "pkgconf-pkg-config"),
            ("sha256sum", "coreutils", "coreutils"),
            ("sudo", "sudo", "sudo"),
        ]);
    }
    let apt = Path::new("/usr/bin/apt-get").is_file();
    let dnf = Path::new("/usr/bin/dnf").is_file();
    let mut packages = std::collections::BTreeSet::new();
    for (program, deb, rpm) in required {
        if tools.find(program).is_none() {
            packages.insert(if apt { deb } else { rpm });
        }
    }
    if demo && !apt {
        return Err(failure(
            "the example requires an Ubuntu host with its archive keyring",
        ));
    }
    // No command represents these development headers or the Ubuntu keyring.
    if demo {
        for name in [
            "libelf-dev",
            "libssl-dev",
            "ubuntu-keyring",
            "ca-certificates",
        ] {
            let args = ["-W", "-f=${db:Status-Status}", name]
                .into_iter()
                .map(ToString::to_string)
                .collect();
            let status = tools
                .run(host, stage, "/usr/bin/dpkg-query".into(), args)
                .await;
            if !status.is_ok_and(|value| value == "installed") {
                packages.insert(name);
            }
        }
        for program in ["cargo", "rustup"] {
            if tools.find(program).is_none() {
                return Err(failure(format!(
                    "the example needs {program}. Install the Rust toolchain with rustup and retry."
                )));
            }
        }
    }
    if packages.is_empty() {
        return Ok(());
    }
    if check || (!apt && !dnf) {
        return Err(failure(format!(
            "install these packages with the host package manager: {}",
            packages.into_iter().collect::<Vec<_>>().join(" ")
        )));
    }
    let manager = if apt {
        "/usr/bin/apt-get"
    } else {
        "/usr/bin/dnf"
    };
    let mut args = vec!["install".to_string(), "-y".to_string()];
    args.extend(packages.into_iter().map(ToString::to_string));
    // SAFETY: geteuid reads the process credential.
    let root = unsafe { libc::geteuid() == 0 };
    let command = format!("{manager} {}", args.join(" "));
    let program = if root {
        manager
    } else {
        args.insert(0, manager.to_string());
        args.insert(0, "-n".to_string());
        "/usr/bin/sudo"
    };
    tools
        .run(host, stage, program.into(), args)
        .await
        .map(|_| ())
        .map_err(|error| {
            failure(format!(
                "{error}. Run `sudo {command}` with a package administrator and retry."
            ))
        })
}

//! Native package and program calls.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use foundation_tasks::{OutputStream, ProcessCommand, TaskContext, TaskOutput};

use crate::shared::host::SandboxHost;
use crate::shared::BoxFuture;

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
        task: &TaskContext,
        host: &SandboxHost,
        stage: &Path,
        program: PathBuf,
        args: Vec<String>,
    ) -> InstallResult<String> {
        let output = Arc::new(ProcessTail {
            limit: host.config.artifact_limits.max_error_message,
            stdout: Mutex::new(Vec::new()),
            stderr: Mutex::new(Vec::new()),
        });
        let mut command = ProcessCommand::new(program.clone())
            .args(args)
            .current_dir(stage)
            .env_clear();
        for (key, value) in &self.env {
            command = command.env(key, value);
        }
        match task.exec_with_output(command, output.clone()).await {
            Ok(()) => Ok(output.text(OutputStream::Stdout)?),
            Err(error) => {
                let stderr = output.text(OutputStream::Stderr)?;
                let text = if stderr.is_empty() {
                    output.text(OutputStream::Stdout)?
                } else {
                    stderr
                };
                Err(failure(format!(
                    "{} failed ({error}): {text}",
                    program.display()
                )))
            }
        }
    }
}

/// Keep only the bounded end of each process stream.
struct ProcessTail {
    limit: usize,
    stdout: Mutex<Vec<u8>>,
    stderr: Mutex<Vec<u8>>,
}

impl ProcessTail {
    fn stream(&self, stream: OutputStream) -> &Mutex<Vec<u8>> {
        match stream {
            OutputStream::Stdout => &self.stdout,
            OutputStream::Stderr => &self.stderr,
        }
    }

    fn text(&self, stream: OutputStream) -> io::Result<String> {
        let bytes = self
            .stream(stream)
            .lock()
            .map_err(|_| io::Error::other("process output is unavailable"))?;
        Ok(String::from_utf8_lossy(&bytes).trim().to_string())
    }
}

impl TaskOutput for ProcessTail {
    fn write<'a>(&'a self, stream: OutputStream, bytes: &'a [u8]) -> BoxFuture<'a, io::Result<()>> {
        Box::pin(async move {
            let mut buffer = self
                .stream(stream)
                .lock()
                .map_err(|_| io::Error::other("process output is unavailable"))?;
            let take = bytes.len().min(self.limit);
            let discard = buffer.len().saturating_sub(self.limit - take);
            buffer.drain(..discard);
            buffer.extend_from_slice(&bytes[bytes.len() - take..]);
            Ok(())
        })
    }

    fn flush(&self) -> BoxFuture<'_, io::Result<()>> {
        Box::pin(async { Ok(()) })
    }
}

#[cfg(target_os = "linux")]
pub(super) async fn linux_dependencies(
    task: &TaskContext,
    host: &SandboxHost,
    stage: &Path,
    tools: &SystemTools,
    build_tools: bool,
    check: bool,
) -> InstallResult {
    // These tools are installed from the distribution's signed package index.
    let mut required = vec![("mkfs.ext4", "e2fsprogs", "e2fsprogs")];
    if build_tools {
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
    if build_tools && !apt {
        return Err(failure(
            "the example requires an Ubuntu host with its archive keyring",
        ));
    }
    // No command represents these development headers or the Ubuntu keyring.
    if build_tools {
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
                .run(task, host, stage, "/usr/bin/dpkg-query".into(), args)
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
        .run(task, host, stage, program.into(), args)
        .await
        .map(|_| ())
        .map_err(|error| {
            failure(format!(
                "{error}. Run `sudo {command}` with a package administrator and retry."
            ))
        })
}

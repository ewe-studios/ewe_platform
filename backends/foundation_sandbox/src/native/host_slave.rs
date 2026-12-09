//! Manage a named Linux slave as a local child process.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use foundation_compact::Instant;
use foundation_context::env::EntropySourceExt as _;
use foundation_context::Ctx;
use foundation_core::valtron::Stream;

use crate::shared::control::SlaveClient;
use crate::shared::driver::{
    Capabilities, HostReport, LaunchStream, SandboxDriver, SlaveEndpoint, StoredRecord, Substrate,
    SubstrateExit, SubstrateHandle,
};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::{ChildProcess, HostFs, ProcessSpec, SandboxHost};
use crate::shared::ids::{check_socket_path, DriverId, SandboxId};
use crate::shared::spec::{NetworkMode, RootFs, RootMode, RootSetup, RootSource, SandboxSpec};
use crate::shared::{BoxFuture, Secret};

/// Execute the native Linux agent command as a managed host slave.
#[derive(Clone, Debug)]
pub struct HostSlaveDriver {
    program: PathBuf,
}

impl HostSlaveDriver {
    /// Use the given native Linux agent executable for managed host slaves.
    #[must_use]
    pub fn new(program: PathBuf) -> Self {
        Self { program }
    }

    fn start(
        ctx: &Ctx,
        program: PathBuf,
        id: &SandboxId,
        spec: SandboxSpec,
    ) -> SandboxResult<Substrate> {
        let name = spec.host_slave_name()?;
        validate_host_spec(&spec)?;
        let host = SandboxHost::from_ctx(ctx)?;
        let dir = run_dir(&host, id)?;
        let socket = dir.join("slave.sock");
        check_socket_path(&socket)?;
        let endpoint = SlaveEndpoint::Unix {
            path: socket.clone(),
        };
        let bytes: [u8; 32] = ctx
            .require_env()
            .map_err(|_| SandboxError::HostNotConfigured)?
            .entropy()
            .fill_new()
            .map_err(|error| SandboxError::Io {
                op: "generate host slave credential".to_string(),
                message: error.to_string(),
            })?;
        let token = Secret::new(
            bytes
                .iter()
                .fold(String::with_capacity(64), |mut text, byte| {
                    use std::fmt::Write as _;
                    let _ = write!(text, "{byte:02x}");
                    text
                }),
        );
        let transport = host.connector.connect(ctx, &endpoint, &spec.limits)?;
        let client = Arc::new(SlaveClient::authenticated(
            ctx.clone(),
            transport,
            "http://localhost",
            spec.limits,
            &token,
            Some(&name),
        )?);
        host.fs.create_dir_all(&dir, 0o700)?;
        let token_file = dir.join("credential");
        let log = dir.join("slave.log");
        let child = host
            .fs
            .write(&token_file, token.expose().as_bytes())
            .and_then(|()| {
                host.processes.spawn(ProcessSpec {
                    program,
                    args: vec![
                        "slave".to_string(),
                        "--log-level".to_string(),
                        super::SlaveLogLevel::from_ctx(ctx).0.to_string(),
                        "--name".to_string(),
                        name.to_string(),
                        "--listen".to_string(),
                        format!("unix:{}", socket.display()),
                        "--token-file".to_string(),
                        token_file.display().to_string(),
                    ],
                    env: Vec::new(),
                    cwd: dir.clone(),
                    stdout: log.clone(),
                    stderr: log,
                    kill_with_parent: true,
                    extra_fds: Vec::new(),
                })
            });
        let child = match child {
            Ok(child) => child,
            Err(error) => {
                if let Err(cleanup) = host.fs.remove_dir_all(&dir) {
                    tracing::warn!(error = %cleanup, "could not remove a failed host slave run directory");
                }
                return Err(error);
            }
        };
        Ok(Substrate {
            endpoint,
            root: RootSetup {
                source: RootSource::Plain,
                mode: RootMode::Overlay,
            },
            mounts: Vec::new(),
            handle: Box::new(HostSlaveProcess {
                child,
                fs: host.fs,
                dir,
                client,
            }),
            calls: None,
            slave: None,
        })
    }
}

impl SandboxDriver for HostSlaveDriver {
    fn id(&self) -> DriverId {
        DriverId::Host
    }

    fn probe(&self, ctx: Ctx) -> BoxFuture<'static, HostReport> {
        let program = self.program.clone();
        Box::pin(async move {
            let usable = SandboxHost::from_ctx(&ctx).is_ok_and(|host| host.fs.exists(&program));
            HostReport {
                driver: DriverId::Host,
                usable,
                checks: Vec::new(),
                capabilities: Capabilities {
                    rootfs_directory: true,
                    root_modes: vec![RootMode::Overlay],
                    network_host: true,
                    max_vcpus: 1,
                    ..Capabilities::default()
                },
            }
        })
    }

    fn launch(
        &self,
        ctx: Ctx,
        id: SandboxId,
        spec: SandboxSpec,
        _deadline: Instant,
    ) -> LaunchStream {
        let program = self.program.clone();
        Box::new(std::iter::once_with(move || {
            Stream::Next(Self::start(&ctx, program, &id, spec))
        }))
    }

    fn attach(
        &self,
        ctx: Ctx,
        record: &StoredRecord,
    ) -> BoxFuture<'_, SandboxResult<Option<Substrate>>> {
        let id = record.id.clone();
        Box::pin(async move {
            let host = SandboxHost::from_ctx(&ctx)?;
            let dir = run_dir(&host, &id)?;
            if host.fs.exists(&dir) {
                host.fs.remove_dir_all(&dir)?;
            }
            // The native spawner ends the process when its control plane dies.
            Ok(None)
        })
    }
}

fn validate_host_spec(spec: &SandboxSpec) -> SandboxResult<()> {
    if !matches!(&spec.rootfs, RootFs::Directory(path) if path == Path::new("/"))
        || spec.root_mode != RootMode::Overlay
        || spec.network != NetworkMode::Host
        || !spec.mounts.is_empty()
        || !spec.published_tcp.is_empty()
        || !spec.dns.is_empty()
        || spec.memory_mib != 512
        || spec.kernel.is_some()
        || spec.nested_host
    {
        return Err(SandboxError::InvalidSpec {
            field: "driver".to_string(),
            reason: "a host slave uses the host root and network without guest mounts or a kernel"
                .to_string(),
        }
        .into());
    }
    Ok(())
}

fn run_dir(host: &SandboxHost, id: &SandboxId) -> SandboxResult<PathBuf> {
    let directory = Path::new("host-slaves").join(id.as_str());
    Ok(host
        .run_root_for(&directory.join("slave.sock"))?
        .join(directory))
}

struct HostSlaveProcess {
    child: Box<dyn ChildProcess>,
    fs: Arc<dyn HostFs>,
    dir: PathBuf,
    client: Arc<SlaveClient>,
}

impl SubstrateHandle for HostSlaveProcess {
    fn authenticated_slave(&self) -> Option<Arc<SlaveClient>> {
        Some(Arc::clone(&self.client))
    }

    fn exited(&self) -> BoxFuture<'_, SubstrateExit> {
        Box::pin(async move {
            self.child.wait().await.map_or(
                SubstrateExit {
                    code: None,
                    signal: None,
                    forced: false,
                },
                |exit| SubstrateExit {
                    code: exit.code,
                    signal: exit.signal,
                    forced: false,
                },
            )
        })
    }

    fn terminate(&self, _grace: Duration) -> BoxFuture<'_, SandboxResult<SubstrateExit>> {
        self.kill()
    }

    fn kill(&self) -> BoxFuture<'_, SandboxResult<SubstrateExit>> {
        Box::pin(async move {
            if let Some(exit) = self.child.try_wait()? {
                return Ok(SubstrateExit {
                    code: exit.code,
                    signal: exit.signal,
                    forced: false,
                });
            }
            self.child.signal(libc::SIGKILL)?;
            let exit = self.child.wait().await?;
            Ok(SubstrateExit {
                code: exit.code,
                signal: exit.signal,
                forced: true,
            })
        })
    }

    fn log_tail(&self, max: usize) -> BoxFuture<'_, Vec<u8>> {
        Box::pin(async move {
            self.fs
                .tail(&self.dir.join("slave.log"), max)
                .unwrap_or_default()
        })
    }

    fn cleanup(&self) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(async move {
            self.kill().await?;
            if self.fs.exists(&self.dir) {
                self.fs.remove_dir_all(&self.dir)?;
            }
            Ok(())
        })
    }
}

//! Manage a named Linux slave as a local child process.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use foundation_compact::Instant;
use foundation_context::env::EntropySourceExt as _;
use foundation_context::Ctx;
use foundation_core::valtron::{execute, from_future, Stream, TaskIteratorExt as _};
use foundation_nativeapis::native::vfs::{native_fs::NativeStagingDirectory, NativeFs};

use crate::shared::control::SlaveClient;
use crate::shared::driver::{
    Capabilities, HostReport, LaunchStream, SandboxDriver, SlaveEndpoint, StoredRecord, Substrate,
    SubstrateExit, SubstrateHandle,
};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::{ChildProcess, ProcessSpec, SandboxHost};
use crate::shared::ids::{check_socket_path, DriverId, SandboxId};
use crate::shared::spec::{NetworkMode, RootFs, RootMode, RootSetup, RootSource, SandboxSpec};
use crate::shared::{BoxFuture, Secret};

use super::driver_files::{file_error, files, path_exists, tail};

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

    async fn start(
        ctx: &Ctx,
        program: PathBuf,
        id: &SandboxId,
        spec: SandboxSpec,
    ) -> SandboxResult<Substrate> {
        let name = spec.host_slave_name()?;
        validate_host_spec(&spec)?;
        let host = SandboxHost::from_ctx(ctx)?;
        let filesystem = files(ctx)?;
        let dir = run_dir(ctx, &host, id).await?;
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
        if let Some(parent) = dir.parent() {
            filesystem
                .create_directory_tree_async(parent.to_path_buf(), 0o700)
                .await
                .map_err(|error| file_error("prepare the host slave directory", error))?;
        }
        let stage = filesystem
            .create_staging_directory_async(dir.clone(), 0o700)
            .await
            .map_err(|error| file_error("create the host slave directory", error))?;
        let token_file = dir.join("credential");
        let log = dir.join("slave.log");
        let credential = filesystem
            .replace_staged_file_async(&stage, "credential", 0o600)
            .await
            .map_err(|error| file_error("open the host slave credential", error))?;
        credential
            .write_all_at_async(token.expose().as_bytes().to_vec(), 0)
            .await
            .map_err(|error| file_error("write the host slave credential", error))?;
        drop(credential);
        let child = host
            .processes
            .spawn(ProcessSpec {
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
            .await?;
        Ok(Substrate {
            endpoint,
            root: RootSetup {
                source: RootSource::Plain,
                mode: RootMode::Overlay,
            },
            mounts: Vec::new(),
            handle: Box::new(HostSlaveProcess {
                child,
                files: filesystem,
                _stage: stage,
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
            let usable = match (SandboxHost::from_ctx(&ctx), files(&ctx)) {
                (Ok(_), Ok(files)) => path_exists(&files, &program).await,
                _ => false,
            };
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
        let launch = from_future(async move { Self::start(&ctx, program, &id, spec).await })
            .map_pending(|()| crate::shared::driver::CreateProgress::SelectingDriver);
        match execute(launch, None) {
            Ok(stream) => Box::new(stream),
            Err(error) => Box::new(std::iter::once(Stream::Next(Err(file_error(
                "start the host slave",
                error,
            )
            .into())))),
        }
    }

    fn attach(
        &self,
        ctx: Ctx,
        record: &StoredRecord,
    ) -> BoxFuture<'_, SandboxResult<Option<Substrate>>> {
        let id = record.id.clone();
        Box::pin(async move {
            let host = SandboxHost::from_ctx(&ctx)?;
            let dir = run_dir(&ctx, &host, &id).await?;
            let files = files(&ctx)?;
            files
                .remove_directory_tree_async(dir)
                .await
                .map_err(|error| file_error("remove the old host slave directory", error))?;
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

async fn run_dir(ctx: &Ctx, host: &SandboxHost, id: &SandboxId) -> SandboxResult<PathBuf> {
    let directory = Path::new("host-slaves").join(id.as_str());
    Ok(host
        .run_root_for(ctx, &directory.join("slave.sock"))
        .await?
        .join(directory))
}

struct HostSlaveProcess {
    child: Box<dyn ChildProcess>,
    files: Arc<NativeFs>,
    _stage: NativeStagingDirectory,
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
        Box::pin(tail(&self.files, self.dir.join("slave.log"), max))
    }

    fn cleanup(&self) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(async move {
            self.kill().await?;
            self.files
                .remove_directory_tree_async(self.dir.clone())
                .await
                .map_err(|error| file_error("remove the host slave directory", error))?;
            Ok(())
        })
    }
}

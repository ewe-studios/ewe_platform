//! Register a control plane from the operator command.

#[cfg(feature = "native-lan")]
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use clap::{Args, Subcommand};
use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
#[cfg(feature = "native-lan")]
use foundation_nativeapis::shared::vfs::{AsyncVfsFile, AsyncVfsFileSystem, OpenMode, VfsFileType};
use foundation_netio::HttpClientBuilder;

#[cfg(feature = "native-lan")]
use crate::host_client::{
    connect_native_https_host, connect_native_mtls_host, register_native_https_host,
    NativeHttpsRegistration,
};
use crate::host_client::{
    FileHostCredentials, FileHostRegistry, HostEndpoint, HostName, HostRegistration, HostRegistry,
    HostSession, HostTransport, NamedHostClient, NamedHostError, NamedHostServices, RegisteredHost,
};
use crate::project_deploy::{connect_cloudflare_host, tasks::read_private_token};
use crate::shared::host::SandboxHost;
use crate::shared::limits::SandboxLimits;

/// The permanent directory for host identities and sandbox routes.
pub struct HostRegistryRoot(PathBuf);

impl HostRegistryRoot {
    /// Reads the explicit override or uses the platform configuration directory.
    #[must_use]
    pub fn discover(
        fs: &foundation_nativeapis::shared::vfs::dynfs::DynFs,
        env: impl Fn(&str) -> Option<String>,
    ) -> Self {
        Self(crate::native::host::SandboxPaths::discover(fs, env).registry)
    }
}

/// The host registration command arguments.
#[derive(Debug, Args)]
pub struct HostsArgs {
    #[command(subcommand)]
    command: Option<HostsCommand>,
    /// The total time in seconds for authenticated host checks.
    #[arg(long, default_value_t = 5, value_parser = clap::value_parser!(u64).range(1..))]
    probe_timeout_seconds: u64,
    /// The most authenticated host checks to run at the same time.
    #[arg(long, default_value_t = 8, value_parser = clap::value_parser!(u16).range(1..))]
    probe_parallelism: u16,
}

#[derive(Debug, Subcommand)]
enum HostsCommand {
    /// Add an existing control plane.
    #[command(args_conflicts_with_subcommands = true, arg_required_else_help = true)]
    Add {
        /// Enroll this name from a signed invitation on standard input.
        #[cfg(feature = "native-lan")]
        name: Option<HostName>,
        #[command(subcommand)]
        host: Option<AddHost>,
    },
}

#[derive(Debug, Subcommand)]
enum AddHost {
    /// Enroll a native HTTPS host from an invitation on standard input.
    #[cfg(feature = "native-lan")]
    Https {
        /// The name for this host.
        name: HostName,
        /// A native HTTPS address for explicit bearer authentication.
        #[arg(long, requires_all = ["token_file", "ca_file"])]
        endpoint: Option<String>,
        /// A private token file for explicit bearer authentication.
        #[arg(long, requires_all = ["endpoint", "ca_file"])]
        token_file: Option<PathBuf>,
        /// A trusted authority file for explicit bearer authentication.
        #[arg(long, requires_all = ["endpoint", "token_file"])]
        ca_file: Option<PathBuf>,
    },
    /// Register an existing Cloudflare deployment.
    Cloudflare {
        /// The local registration name for this host.
        name: HostName,
        /// The HTTPS address of the control plane.
        #[arg(long)]
        endpoint: String,
        /// A private file with the control plane token.
        #[arg(long)]
        token_file: PathBuf,
    },
}

pub(super) async fn run(ctx: Ctx, args: HostsArgs, limits: SandboxLimits) -> i32 {
    if args.command.is_none() {
        match list_hosts(
            &ctx,
            &limits,
            crate::host_client::probe_timeout(args.probe_timeout_seconds),
            usize::from(args.probe_parallelism),
        )
        .await
        {
            Ok(()) => 0,
            Err(error) => {
                eprintln!("sandbox hosts: {error}");
                super::sandbox::EXIT_FAILURE
            }
        }
    } else {
        match register(ctx, args, limits).await {
            Ok(host) => {
                println!("{} {}", host.registration.name, host.identity);
                0
            }
            Err(error) => {
                eprintln!("sandbox hosts: {error}");
                super::sandbox::EXIT_FAILURE
            }
        }
    }
}

async fn list_hosts(
    ctx: &Ctx,
    limits: &SandboxLimits,
    budget: std::time::Duration,
    parallelism: usize,
) -> Result<(), NamedHostError> {
    use futures::{FutureExt as _, StreamExt as _};
    let client = client(ctx, limits)?;
    let mut hosts = client.hosts().await?;
    hosts.sort_by(|a, b| a.registration.name.cmp(&b.registration.name));
    let local = HostName::local();
    let names = std::iter::once(local.clone())
        .chain(hosts.iter().map(|host| host.registration.name.clone()))
        .collect::<Vec<_>>();
    let mut probes = futures::stream::iter(names)
        .map(|name| {
            let client = client.clone();
            async move {
                let result = client.inspect(&name).await;
                (name, result)
            }
        })
        .buffer_unordered(parallelism);
    let deadline = foundation_context::timer::sleep_for(budget, ctx).fuse();
    futures::pin_mut!(deadline);
    let mut results = std::collections::BTreeMap::new();
    loop {
        let next = probes.next().fuse();
        futures::pin_mut!(next);
        futures::select_biased! {
            () = deadline => break,
            result = next => match result {
                Some((name, result)) => { results.insert(name, result.map(|_| ())); }
                None => break,
            }
        }
    }
    if matches!(results.get(&local), Some(Ok(()))) {
        match local_endpoint(ctx).await {
            Ok(endpoint) => println!("local {endpoint} running"),
            Err(error) => eprintln!("sandbox hosts: local: {error}"),
        }
    }
    for host in &hosts {
        let name = &host.registration.name;
        let status = match results.get(name) {
            Some(Ok(())) => "registered (running)",
            Some(Err(error)) => {
                eprintln!("sandbox hosts: {name}: {error}");
                "registered (ping failed)"
            }
            None => {
                eprintln!("sandbox hosts: {name}: probe deadline elapsed");
                "registered (ping failed)"
            }
        };
        println!(
            "{} {} {status}",
            host.registration.name,
            endpoint_label(&host.registration.endpoint)
        );
    }
    Ok(())
}

fn endpoint_label(endpoint: &HostEndpoint) -> String {
    let (url, security) = match endpoint {
        HostEndpoint::Cloudflare { url } | HostEndpoint::Https { url, .. } => (url, "HTTPS bearer"),
        HostEndpoint::HttpsMtls { url, .. } => (url, "HTTPS mTLS"),
        HostEndpoint::WireGuard { address, port } => return format!("{address}:{port} WireGuard"),
        HostEndpoint::WireGuardTls { route, trust } => {
            return format!(
                "{} over WireGuard {}:{}",
                trust.url, route.address, route.port
            );
        }
    };
    if crate::host_client::https::verify_https_endpoint(url).is_err() {
        return format!("invalid endpoint {security}");
    }
    format!("{url} {security}")
}

fn local_log_path(ctx: &Ctx) -> PathBuf {
    #[cfg(feature = "native-lan")]
    if let Some(root) = ctx.get::<crate::native::local_tls::LocalTlsRoot>() {
        return crate::native::diagnostics::ServerLog::path(root.root());
    }
    let _ = ctx;
    let root = crate::native::host::SandboxPaths::root_from_env(|key| std::env::var(key).ok());
    crate::native::diagnostics::ServerLog::path(&root)
}

async fn local_endpoint(ctx: &Ctx) -> Result<String, NamedHostError> {
    #[cfg(feature = "native-lan")]
    if let Some((record, _)) = crate::native::local_tls::discover(ctx).await? {
        return Ok(format!("{} HTTPS mTLS", record.endpoint));
    }
    Ok(format!("unix:{} HTTP", local_socket(ctx)?.display()))
}

/// Verify the endpoint and save its identity and credential.
///
/// # Errors
/// Returns an error when authentication or registration fails.
pub async fn register(
    ctx: Ctx,
    args: HostsArgs,
    limits: SandboxLimits,
) -> Result<RegisteredHost, NamedHostError> {
    let HostsCommand::Add {
        #[cfg(feature = "native-lan")]
        name,
        host,
    } = args.command.ok_or(NamedHostError::CredentialFailure)?;
    #[cfg(feature = "native-lan")]
    if let Some(name) = name {
        return enroll_from_stdin(ctx, name, limits).await;
    }
    match host.ok_or(NamedHostError::CredentialFailure)? {
        AddHost::Cloudflare {
            name,
            endpoint,
            token_file,
        } => register_cloudflare(ctx, name, endpoint, token_file, limits).await,
        #[cfg(feature = "native-lan")]
        AddHost::Https {
            name,
            endpoint,
            token_file,
            ca_file,
        } => match (endpoint, token_file, ca_file) {
            (None, None, None) => enroll_from_stdin(ctx, name, limits).await,
            (Some(endpoint), Some(token_file), Some(ca_file)) => {
                if name.is_local() {
                    return Err(NamedHostError::ReservedName);
                }
                crate::host_client::https::verify_https_endpoint(&endpoint)?;
                let files = host_files(&ctx)?;
                let token = load_token(&token_file, &limits).await?;
                let ca_pem = read_ca_file(&ca_file, limits.max_error_message).await?;
                let request = NativeHttpsRegistration {
                    name,
                    endpoint,
                    ca_pem,
                    token,
                };
                register_native_https_host(ctx, files, request, limits).await
            }
            _ => Err(NamedHostError::CredentialFailure),
        },
    }
}

#[cfg(feature = "native-lan")]
async fn enroll_from_stdin(
    ctx: Ctx,
    name: HostName,
    limits: SandboxLimits,
) -> Result<RegisteredHost, NamedHostError> {
    if name.is_local() {
        return Err(NamedHostError::ReservedName);
    }
    let invitation = read_enrollment_stdin(limits.max_error_message).await?;
    crate::host_client::enrollment::enroll_with_files(
        ctx.clone(),
        || host_files(&ctx),
        name,
        invitation.expose(),
        limits,
    )
    .await
}

#[cfg(feature = "native-lan")]
async fn read_enrollment_stdin(
    maximum_bytes: usize,
) -> Result<crate::shared::Secret, NamedHostError> {
    use std::io::{IsTerminal, Read};

    let stdin = std::io::stdin();
    if stdin.is_terminal() {
        return Err(NamedHostError::InvalidEnrollmentInvitation);
    }
    let (send, receive) = futures::channel::oneshot::channel();
    std::thread::Builder::new()
        .name("ewe-sandbox-enrollment-stdin".to_string())
        .spawn(move || {
            let mut input = zeroize::Zeroizing::new(String::new());
            let read = stdin
                .lock()
                .take((maximum_bytes as u64).saturating_add(1))
                .read_to_string(&mut input);
            let result = match read {
                Ok(size) if size <= maximum_bytes => {
                    let line = input.trim_end_matches(['\r', '\n']);
                    if line.is_empty() || !line.bytes().all(|byte| byte.is_ascii_graphic()) {
                        Err(NamedHostError::InvalidEnrollmentInvitation)
                    } else {
                        Ok(crate::shared::Secret::new(line))
                    }
                }
                _ => Err(NamedHostError::InvalidEnrollmentInvitation),
            };
            let _ = send.send(result);
        })
        .map_err(|_| NamedHostError::InvalidEnrollmentInvitation)?;
    receive
        .await
        .map_err(|_| NamedHostError::InvalidEnrollmentInvitation)?
}

async fn register_cloudflare(
    ctx: Ctx,
    name: HostName,
    endpoint: String,
    token_file: PathBuf,
    limits: SandboxLimits,
) -> Result<RegisteredHost, NamedHostError> {
    crate::host_client::https::verify_https_endpoint(&endpoint)?;
    if name.is_local() {
        return Err(NamedHostError::ReservedName);
    }
    let files = host_files(&ctx)?;
    let registry = FileHostRegistry::new(&ctx, files.clone());
    match registry.host(&name).await {
        Ok(_) => return Err(NamedHostError::HostConflict { name }),
        Err(NamedHostError::UnknownHost { .. }) => {}
        Err(error) => return Err(error),
    }

    let token = load_token(&token_file, &limits).await?;
    let http = HttpClientBuilder::new()
        .expect_continue(false)
        .max_redirects(0)
        .read_timeout(limits.rpc_timeout)
        .build();
    let session =
        connect_cloudflare_host(ctx.clone(), http, &endpoint, token.clone(), limits.clone())
            .await?;
    let credentials = FileHostCredentials::new(files, &limits);
    let credential = credentials.store(&ctx, &token).await?;
    let record = RegisteredHost {
        registration: HostRegistration {
            name,
            endpoint: HostEndpoint::Cloudflare { url: endpoint },
            credential,
        },
        identity: session.identity,
    };
    if let Err(error) = registry.insert_host(record.clone()).await {
        credentials.remove(&record.registration.credential).await?;
        return Err(error);
    }
    Ok(record)
}

async fn load_token(
    path: &std::path::Path,
    limits: &SandboxLimits,
) -> Result<crate::shared::Secret, NamedHostError> {
    read_private_token(path, limits.max_error_message)
        .await
        .map_err(|_| NamedHostError::CredentialFailure)
}

#[cfg(feature = "native-lan")]
async fn read_ca_file(path: &Path, maximum_bytes: usize) -> Result<String, NamedHostError> {
    let invalid = || NamedHostError::TransportFailure {
        reason: "the host certificate authority file cannot be read".to_string(),
    };
    let directory = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .ok_or_else(invalid)?;
    let filesystem = NativeFs::new(directory).map_err(|_| invalid())?;
    let file = filesystem
        .open_async(format!("/{name}"), OpenMode::Read)
        .await
        .map_err(|_| invalid())?;
    let metadata = file.metadata_async().await.map_err(|_| invalid())?;
    let size = usize::try_from(metadata.size).map_err(|_| invalid())?;
    if metadata.file_type != VfsFileType::Regular || size == 0 || size > maximum_bytes {
        return Err(invalid());
    }
    let bytes = file.read_at_async(size, 0).await.map_err(|_| invalid())?;
    if bytes.len() != size {
        return Err(invalid());
    }
    String::from_utf8(bytes).map_err(|_| invalid())
}

pub(super) fn host_files(ctx: &Ctx) -> Result<NativeFs, NamedHostError> {
    let host = SandboxHost::from_ctx(ctx)?;
    let root = ctx
        .get::<HostRegistryRoot>()
        .ok_or(NamedHostError::ServicesMissing)?;
    host.fs.create_dir_all(&root.0, 0o700)?;
    NativeFs::new(&root.0).map_err(|_| NamedHostError::RegistryFailure)
}

pub(super) fn local_socket(ctx: &Ctx) -> Result<PathBuf, NamedHostError> {
    let host = SandboxHost::from_ctx(ctx)?;
    let socket = std::path::Path::new("control.sock");
    Ok(host.run_root_for(socket)?.join(socket))
}

pub(super) fn client(ctx: &Ctx, limits: &SandboxLimits) -> Result<NamedHostClient, NamedHostError> {
    let files = host_files(ctx)?;
    let transport = NativeHostTransport {
        ctx: ctx.clone(),
        limits: limits.clone(),
    };
    let services = NamedHostServices {
        registry: Arc::new(FileHostRegistry::new(ctx, files.clone())),
        credentials: Arc::new(FileHostCredentials::new(files, limits)),
        transport: Arc::new(transport),
    };
    // The transport uses the original effects. The child owns the client services.
    let client_ctx = ctx.fork();
    client_ctx.store(services);
    NamedHostClient::from_ctx(&client_ctx)
}

struct NativeHostTransport {
    ctx: Ctx,
    limits: SandboxLimits,
}

#[cfg(feature = "native-lan")]
impl NativeHostTransport {
    async fn managed_local(
        &self,
        endpoint: crate::native::local_tls::LocalEndpoint,
        credentials: crate::native::local_tls::LocalCredential,
    ) -> Result<HostSession, NamedHostError> {
        let certificate = credentials
            .certificate
            .ok_or(NamedHostError::CredentialFailure)?;
        let mut session = connect_native_mtls_host(
            self.ctx.clone(),
            &endpoint.endpoint,
            &certificate.ca_pem,
            &certificate.client_pem,
            credentials.key.expose(),
            self.limits.clone(),
        )
        .await
        .map_err(|error| NamedHostError::TransportFailure {
            reason: format!(
                "cannot authenticate the local listener at {}: {error}. See {}",
                endpoint.endpoint,
                local_log_path(&self.ctx).display()
            ),
        })?;
        if session.identity != endpoint.identity {
            return Err(NamedHostError::TransportFailure {
                reason: format!(
                    "the local listener at {} has a different host identity. See {}",
                    endpoint.endpoint,
                    local_log_path(&self.ctx).display()
                ),
            });
        }
        // Saved local routes use the account identity from the Unix listener.
        let files = host_files(&self.ctx)?;
        session.identity = FileHostRegistry::new(&self.ctx, files)
            .local_identity(&self.ctx)
            .await?;
        Ok(session)
    }
}

#[async_trait]
impl HostTransport for NativeHostTransport {
    async fn local(&self) -> Result<HostSession, NamedHostError> {
        use crate::native::connect::ConnectAddr;
        use crate::shared::control::SandboxRpcClient;

        #[cfg(feature = "native-lan")]
        if let Some((endpoint, credentials)) = crate::native::local_tls::discover(&self.ctx).await?
        {
            return self.managed_local(endpoint, credentials).await;
        }
        let socket = local_socket(&self.ctx)?;
        let error_at_socket = |error: &dyn std::fmt::Display| NamedHostError::TransportFailure {
            reason: format!(
                "cannot reach the local listener at unix:{}: {error}. See {}",
                socket.display(),
                local_log_path(&self.ctx).display()
            ),
        };
        let client = SandboxRpcClient::connect(
            self.ctx.clone(),
            ConnectAddr::Unix(socket.clone()),
            self.limits.clone(),
        )
        .map_err(|error| error_at_socket(&error))?;
        let probe = client
            .probe_info()
            .await
            .map_err(|error| error_at_socket(&error))?;
        let identity = probe
            .host_identity
            .clone()
            .ok_or(NamedHostError::HostIdentityMissing)?;
        let files = host_files(&self.ctx)?;
        let expected = FileHostRegistry::new(&self.ctx, files)
            .local_identity(&self.ctx)
            .await?;
        if identity != expected {
            return Err(NamedHostError::HostIdentityChanged {
                name: HostName::local(),
            });
        }
        Ok(HostSession {
            identity,
            probe,
            provider: Arc::new(client),
        })
    }

    async fn connect(
        &self,
        endpoint: &HostEndpoint,
        credential: crate::shared::Secret,
    ) -> Result<HostSession, NamedHostError> {
        match endpoint {
            HostEndpoint::Cloudflare { url } => {
                let http = HttpClientBuilder::new()
                    .expect_continue(false)
                    .max_redirects(0)
                    .read_timeout(self.limits.rpc_timeout)
                    .build();
                connect_cloudflare_host(
                    self.ctx.clone(),
                    http,
                    url,
                    credential,
                    self.limits.clone(),
                )
                .await
            }
            #[cfg(feature = "native-lan")]
            HostEndpoint::Https { url, ca_pem } => {
                connect_native_https_host(
                    self.ctx.clone(),
                    url,
                    ca_pem,
                    credential,
                    self.limits.clone(),
                )
                .await
            }
            #[cfg(feature = "native-lan")]
            HostEndpoint::HttpsMtls {
                url,
                ca_pem,
                client_cert_pem,
            } => {
                connect_native_mtls_host(
                    self.ctx.clone(),
                    url,
                    ca_pem,
                    client_cert_pem,
                    credential.expose(),
                    self.limits.clone(),
                )
                .await
            }
            #[cfg(all(unix, feature = "native-wireguard"))]
            HostEndpoint::WireGuardTls { route, trust } => {
                crate::host_client::wireguard::connect(
                    self.ctx.clone(),
                    route.clone(),
                    trust,
                    credential,
                    self.limits.clone(),
                )
                .await
            }
            _ => Err(NamedHostError::TransportFailure {
                reason: "this command cannot connect to this host type".to_string(),
            }),
        }
    }
}

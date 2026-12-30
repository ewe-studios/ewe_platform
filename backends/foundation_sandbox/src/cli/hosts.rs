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
    FileHostCredentials, FileHostRegistry, HostEndpoint, HostName, HostSession, HostTransport,
    NamedHostClient, NamedHostError, NamedHostServices, RegisteredHost,
};
// The control and operator profiles call the registry trait methods. The
// Cloudflare-only profile does not compile those call sites.
#[allow(unused_imports)]
use crate::host_client::HostRegistry;
use crate::project_deploy::connect_cloudflare_host;
#[cfg(feature = "native-lan")]
use crate::project_deploy::tasks::read_private_token;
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

impl HostsArgs {
    pub(super) fn task_operation(&self) -> Option<crate::shared::task_history::TaskOperation> {
        use crate::shared::task_history::TaskOperation;
        match &self.command {
            // Host addition validates inputs before opening the registry directory.
            Some(HostsCommand::Add { .. }) => None,
            #[cfg(all(unix, feature = "native-wireguard"))]
            Some(HostsCommand::Invite { .. } | HostsCommand::Revoke { .. }) => {
                Some(TaskOperation::Register)
            }
            None => Some(TaskOperation::List),
        }
    }
}

#[derive(Debug, Subcommand)]
enum HostsCommand {
    /// Issue a signed invitation from the saved `WireGuard` host identity.
    #[cfg(all(unix, feature = "native-wireguard"))]
    Invite {
        /// The lifetime of the invitation in seconds.
        #[arg(long, default_value_t = 600)]
        valid_for_seconds: u64,
    },
    /// Revoke a device previously paired with this `WireGuard` host.
    #[cfg(all(unix, feature = "native-wireguard"))]
    Revoke {
        /// The device name used at enrollment, when unique.
        #[arg(required_unless_present = "peer_key", conflicts_with = "peer_key")]
        device: Option<HostName>,
        /// The public `WireGuard` key of one enrolled device.
        #[arg(long)]
        peer_key: Option<String>,
    },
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
    /// Enroll a host reached through the `WireGuard` overlay.
    #[cfg(all(unix, feature = "native-wireguard"))]
    Wireguard {
        /// The name for this host.
        name: HostName,
        /// The host address or name to resolve on each connection.
        #[arg(long)]
        addr: String,
        /// The host `WireGuard` User Datagram Protocol port.
        #[arg(long, value_parser = clap::value_parser!(u16).range(1..))]
        port: u16,
        /// Read one signed invitation from standard input.
        #[arg(long, required = true)]
        invitation_stdin: bool,
    },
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
    Cloudflare(CloudflareRegistration),
}

/// Enroll an existing Cloudflare control plane.
#[derive(Debug, Clone, Args)]
pub struct CloudflareRegistration {
    /// The local registration name for this host.
    name: HostName,
    /// The HTTPS address of the control plane.
    #[arg(long)]
    endpoint: String,
    /// Protect the deployment with Cloudflare Access.
    #[arg(long)]
    with_cf_access: bool,
    /// Private file with the control-plane bearer token. Required without --with-cf-access.
    #[arg(long, required_unless_present = "with_cf_access")]
    token_file: Option<PathBuf>,
    /// Seconds to wait for the browser sign-in. The default is 180. The range is 1 to 3600.
    #[arg(long, default_value_t = 180, value_parser = clap::value_parser!(u64).range(1..=3600))]
    login_timeout: u64,
}

pub(super) async fn run(ctx: Ctx, args: HostsArgs, limits: SandboxLimits) -> i32 {
    #[cfg(all(unix, feature = "native-wireguard"))]
    if let Some(HostsCommand::Invite { valid_for_seconds }) = &args.command {
        match wireguard_invitation_origin(&ctx).await {
            Ok(endpoint) => {
                let args = super::sandbox::InviteArgs {
                    endpoint,
                    valid_for_seconds: *valid_for_seconds,
                };
                return super::sandbox::invite_command(ctx, args, limits).await;
            }
            Err(error) => {
                eprintln!("sandbox hosts: {error}");
                return super::sandbox::EXIT_FAILURE;
            }
        }
    }
    #[cfg(all(unix, feature = "native-wireguard"))]
    if let Some(HostsCommand::Revoke { device, peer_key }) = &args.command {
        match revoke_wireguard_device(&ctx, device.as_ref(), peer_key.as_deref()).await {
            Ok(()) => return 0,
            Err(error) => {
                eprintln!("sandbox hosts: {error}");
                return super::sandbox::EXIT_FAILURE;
            }
        }
    }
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

#[cfg(all(unix, feature = "native-wireguard"))]
async fn wireguard_state_files(ctx: &Ctx) -> Result<NativeFs, NamedHostError> {
    crate::cli::storage::open(ctx).await?;
    Ok(
        crate::native::storage::NativeDeploymentStore::from_ctx(ctx)?
            .state_files()
            .clone(),
    )
}

#[cfg(all(unix, feature = "native-wireguard"))]
async fn wireguard_invitation_origin(ctx: &Ctx) -> Result<String, NamedHostError> {
    let state = wireguard_state_files(ctx).await?;
    crate::native::wireguard::WireGuardHost::invitation_endpoint(ctx, state)
        .await
        .map_err(|_| NamedHostError::RegistryFailure)
}

#[cfg(all(unix, feature = "native-wireguard"))]
async fn revoke_wireguard_device(
    ctx: &Ctx,
    device: Option<&HostName>,
    peer_key: Option<&str>,
) -> Result<(), NamedHostError> {
    use crate::native::wireguard::WireGuardHost;

    let state = wireguard_state_files(ctx).await?;
    let result = match (device, peer_key) {
        (Some(name), None) => WireGuardHost::revoke_device(ctx, state, &name.to_string()).await,
        (None, Some(key)) => WireGuardHost::revoke_peer(ctx, state, key).await,
        _ => return Err(NamedHostError::RegistryFailure),
    };
    result.map_err(|error| NamedHostError::TransportFailure {
        reason: error.to_string(),
    })
}

async fn list_hosts(
    ctx: &Ctx,
    limits: &SandboxLimits,
    budget: std::time::Duration,
    parallelism: usize,
) -> Result<(), NamedHostError> {
    use futures::{FutureExt as _, StreamExt as _};
    let client = client(ctx, limits).await?;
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
        HostEndpoint::CloudflareAccess { url } | HostEndpoint::CloudflarePersonal { url, .. } => {
            (url, "Access Managed OAuth")
        }
        HostEndpoint::Cloudflare { url }
        | HostEndpoint::CloudflareToken { url, .. }
        | HostEndpoint::Https { url, .. } => (url, "HTTPS bearer"),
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

#[cfg(all(windows, feature = "native-lan"))]
async fn local_named_pipe(
    ctx: &Ctx,
    expected: &str,
) -> Result<crate::native::windows_pipe::WindowsPipeName, NamedHostError> {
    let root = ctx
        .get::<crate::native::local_tls::LocalTlsRoot>()
        .ok_or(NamedHostError::ServicesMissing)?;
    let pipe = crate::native::windows_pipe::for_config_root(ctx, root.root())
        .await
        .map_err(|error| NamedHostError::TransportFailure {
            reason: format!("cannot resolve the local named pipe: {error}"),
        })?;
    if pipe.as_str() != expected {
        return Err(NamedHostError::TransportFailure {
            reason: "the named pipe in local discovery does not match this account and configuration directory".to_owned(),
        });
    }
    Ok(pipe)
}

async fn local_endpoint(ctx: &Ctx) -> Result<String, NamedHostError> {
    #[cfg(feature = "native-lan")]
    if let Some(record) = crate::native::local_tls::discover(ctx).await? {
        use crate::native::local_tls::{HttpsCredential, LocalEndpoint};
        return Ok(match record {
            LocalEndpoint::Unix { path, .. } => format!("unix:{} HTTP", path.display()),
            #[cfg(windows)]
            LocalEndpoint::NamedPipe { name, .. } => {
                let pipe = local_named_pipe(ctx, &name).await?;
                format!("pipe:{} HTTP same-account", pipe.as_str())
            }
            #[cfg(not(windows))]
            LocalEndpoint::NamedPipe { .. } => {
                return Err(NamedHostError::TransportFailure {
                    reason: "local named pipes require Windows".to_owned(),
                })
            }
            LocalEndpoint::Tcp { .. } | LocalEndpoint::WireGuardTls { .. } => {
                return Err(NamedHostError::TransportFailure {
                    reason: "the management endpoint requires explicit authorization".to_owned(),
                });
            }
            LocalEndpoint::Https {
                address,
                credential,
                ..
            } => {
                let label = match credential {
                    HttpsCredential::LocalCertificate => "mTLS",
                    HttpsCredential::AuthorizedSavedProfile => "bearer",
                };
                format!("{address} HTTPS {label}")
            }
        });
    }
    Ok(format!("unix:{} HTTP", local_socket(ctx).await?.display()))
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
    let command = args.command.ok_or(NamedHostError::CredentialFailure)?;
    let args = match command {
        HostsCommand::Add {
            #[cfg(feature = "native-lan")]
            name,
            host,
        } => (
            #[cfg(feature = "native-lan")]
            name,
            host,
        ),
        #[cfg(all(unix, feature = "native-wireguard"))]
        HostsCommand::Invite { .. } | HostsCommand::Revoke { .. } => {
            return Err(NamedHostError::InvalidEnrollmentInvitation);
        }
    };
    #[cfg(feature = "native-lan")]
    let (name, host) = args;
    #[cfg(not(feature = "native-lan"))]
    let (host,) = args;
    #[cfg(feature = "native-lan")]
    if let Some(name) = name {
        return enroll_from_stdin(ctx, name, limits).await;
    }
    match host.ok_or(NamedHostError::CredentialFailure)? {
        #[cfg(all(unix, feature = "native-wireguard"))]
        AddHost::Wireguard {
            name,
            addr,
            port,
            invitation_stdin,
        } => {
            if name.is_local() {
                return Err(NamedHostError::ReservedName);
            }
            if !invitation_stdin {
                return Err(NamedHostError::InvalidEnrollmentInvitation);
            }
            let invitation = read_enrollment_stdin(limits.max_error_message).await?;
            let files = host_files(&ctx).await?;
            let (host, peer_key) = crate::host_client::enroll_native_wireguard_device(
                ctx,
                files,
                name,
                addr,
                port,
                invitation.expose(),
                limits,
            )
            .await?;
            eprintln!("WireGuard device public key: {peer_key}");
            Ok(host)
        }
        AddHost::Cloudflare(args) => args.run(ctx, limits).await,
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
                let files = host_files(&ctx).await?;
                let token = load_token(&ctx, &token_file, &limits).await?;
                let ca_pem = read_ca_file(&ctx, &ca_file, limits.max_error_message).await?;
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
        host_files(&ctx),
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

// The native-LAN profile awaits inside this function. The Cloudflare-only
// profile has no await, but it keeps the same async call shape.
#[allow(clippy::unused_async)]
pub(super) async fn register_cloudflare(
    ctx: Ctx,
    args: CloudflareRegistration,
    expected_host: Option<&crate::shared::personal_host::PersonalHostKey>,
    limits: SandboxLimits,
) -> Result<RegisteredHost, NamedHostError> {
    let CloudflareRegistration {
        name,
        endpoint,
        with_cf_access,
        token_file,
        login_timeout,
    } = args;
    crate::host_client::https::verify_https_endpoint(&endpoint)?;
    if name.is_local() {
        return Err(NamedHostError::ReservedName);
    }
    #[cfg(feature = "native-lan")]
    {
        use crate::host_client::managed_oauth::{
            access_client, BrowserLogin, ManagedAccessCredentials,
        };
        if !with_cf_access {
            let Some(token_file) = token_file else {
                return Err(NamedHostError::CredentialFailure);
            };
            let token = load_token(&ctx, &token_file, &limits).await?;
            let files = host_files(&ctx).await?;
            return crate::host_client::https::register_cloudflare_token_host(
                ctx,
                files,
                name,
                endpoint,
                token,
                expected_host,
                limits,
            )
            .await;
        }
        let files = host_files(&ctx).await?;
        let registry = FileHostRegistry::new(&ctx, files.clone());
        let client = access_client(&limits);
        // Provisioning supplies the identity only after the provider checks pass.
        let client = if expected_host.is_some() {
            client.with_protected_provisioning(&limits)
        } else {
            client
        };
        let login = BrowserLogin::from_limits(&limits, login_timeout);
        let grant = login
            .start(&ctx, &client, &endpoint)
            .await
            .map_err(|error| crate::host_client::managed_oauth::named_oauth_error(&error))?;
        let http = HttpClientBuilder::new()
            .expect_continue(false)
            .default_header("User-Agent", crate::host_client::CLOUDFLARE_USER_AGENT)
            .max_redirects(0)
            .read_timeout(limits.rpc_timeout)
            .build();
        let session =
            connect_cloudflare_host(ctx.clone(), http, &endpoint, grant.access(), limits.clone())
                .await
                .map_err(|error| {
                    crate::host_client::https::cloudflare_registration_error(
                        &name,
                        expected_host,
                        error,
                    )
                })?;
        let observed = session
            .probe
            .personal_host
            .as_ref()
            .ok_or(NamedHostError::HostIdentityMissing)?;
        if expected_host.is_some_and(|expected| expected != observed) {
            return Err(NamedHostError::HostIdentityChanged { name });
        }
        ManagedAccessCredentials::native(&ctx, files, &limits)
            .register_personal(
                &registry,
                crate::host_client::personal_access::PersonalAccessRegistration {
                    name,
                    url: endpoint,
                    identity: session.identity,
                    expected_host: observed,
                    require_owner: expected_host.is_some(),
                    grant,
                },
            )
            .await
    }
    #[cfg(not(feature = "native-lan"))]
    {
        let _ = (
            ctx,
            with_cf_access,
            token_file,
            login_timeout,
            expected_host,
            limits,
        );
        Err(NamedHostError::AccessEnrollmentRequired)
    }
}

/// Register a Cloudflare control plane with its bearer token.
///
/// This is the default path. It makes no Cloudflare Access request.
///
/// # Errors
/// Returns an error when this build cannot store a host credential, or when the
/// endpoint or token fails verification.
#[allow(
    clippy::unused_async,
    reason = "the native-lan branch awaits the host registration"
)]
pub(super) async fn register_cloudflare_with_token(
    ctx: Ctx,
    name: HostName,
    endpoint: String,
    token: crate::shared::Secret,
    host: &crate::shared::personal_host::PersonalHostKey,
    limits: SandboxLimits,
) -> Result<RegisteredHost, NamedHostError> {
    #[cfg(feature = "native-lan")]
    {
        let files = host_files(&ctx).await?;
        crate::host_client::https::register_cloudflare_token_host(
            ctx,
            files,
            name,
            endpoint,
            token,
            Some(host),
            limits,
        )
        .await
    }
    #[cfg(not(feature = "native-lan"))]
    {
        let _ = (ctx, name, endpoint, token, host, limits);
        Err(NamedHostError::AccessEnrollmentRequired)
    }
}

impl CloudflareRegistration {
    #[cfg(feature = "deploy-cloudflare-cli")]
    pub(super) fn access(name: HostName, endpoint: String, login_timeout: u64) -> Self {
        Self {
            name,
            endpoint,
            with_cf_access: true,
            token_file: None,
            login_timeout,
        }
    }

    pub(super) async fn run(
        self,
        ctx: Ctx,
        limits: SandboxLimits,
    ) -> Result<RegisteredHost, NamedHostError> {
        register_cloudflare(ctx, self, None, limits).await
    }
}

#[cfg(feature = "native-lan")]
pub(super) async fn refresh_cloudflare(
    ctx: &Ctx,
    name: &HostName,
    owner: Option<&str>,
    signed_in: Option<&str>,
    limits: &SandboxLimits,
) -> Result<(), NamedHostError> {
    let files = host_files(ctx).await?;
    let registry = FileHostRegistry::new(ctx, files.clone());
    crate::host_client::managed_oauth::ManagedAccessCredentials::native(ctx, files, limits)
        .refresh_selected(&registry, name, owner, signed_in)
        .await
}

#[cfg(feature = "native-lan")]
async fn load_token(
    ctx: &Ctx,
    path: &std::path::Path,
    limits: &SandboxLimits,
) -> Result<crate::shared::Secret, NamedHostError> {
    let files = ctx
        .get::<NativeFs>()
        .ok_or(NamedHostError::ServicesMissing)?;
    read_private_token(&files, path, limits.max_error_message)
        .await
        .map_err(|_| NamedHostError::CredentialFailure)
}

#[cfg(feature = "native-lan")]
async fn read_ca_file(
    ctx: &Ctx,
    path: &Path,
    maximum_bytes: usize,
) -> Result<String, NamedHostError> {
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
    let files = ctx
        .get::<NativeFs>()
        .ok_or(NamedHostError::ServicesMissing)?;
    let filesystem = files
        .scope_directory_async(directory.to_path_buf())
        .await
        .map_err(|_| invalid())?;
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

pub(super) async fn host_files(ctx: &Ctx) -> Result<NativeFs, NamedHostError> {
    let files = ctx
        .get::<NativeFs>()
        .ok_or(NamedHostError::ServicesMissing)?;
    let root = ctx
        .get::<HostRegistryRoot>()
        .ok_or(NamedHostError::ServicesMissing)?;
    files
        .create_directory_tree_async(root.0.clone(), 0o700)
        .await
        .map_err(|_| NamedHostError::RegistryFailure)?;
    files
        .scope_directory_async(root.0.clone())
        .await
        .map_err(|_| NamedHostError::RegistryFailure)
}

pub(super) async fn local_socket(ctx: &Ctx) -> Result<PathBuf, NamedHostError> {
    let host = SandboxHost::from_ctx(ctx)?;
    let socket = std::path::Path::new("control.sock");
    Ok(host.run_root_for(ctx, socket).await?.join(socket))
}

pub(super) async fn client(
    ctx: &Ctx,
    limits: &SandboxLimits,
) -> Result<NamedHostClient, NamedHostError> {
    let files = host_files(ctx).await?;
    let transport = NativeHostTransport {
        ctx: ctx.clone(),
        limits: limits.clone(),
    };
    let services = NamedHostServices {
        registry: Arc::new(FileHostRegistry::new(ctx, files.clone())),
        #[cfg(feature = "native-lan")]
        credentials: Arc::new(
            crate::host_client::managed_oauth::ManagedAccessCredentials::native(ctx, files, limits),
        ),
        #[cfg(not(feature = "native-lan"))]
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
    async fn authenticated_https(
        &self,
        address: &str,
        identity: &crate::host_client::HostIdentity,
        mode: crate::native::local_tls::HttpsCredential,
    ) -> Result<HostSession, NamedHostError> {
        use crate::native::local_tls::{read_credentials, HttpsCredential};
        let files = host_files(&self.ctx).await?;
        let registry = FileHostRegistry::new(&self.ctx, files.clone());
        let mut session = match mode {
            HttpsCredential::LocalCertificate => {
                let credentials = read_credentials(&self.ctx).await?;
                let cert = credentials
                    .certificate
                    .ok_or(NamedHostError::CredentialFailure)?;
                connect_native_mtls_host(
                    self.ctx.clone(),
                    address,
                    &cert.ca_pem,
                    &cert.client_pem,
                    credentials.key.expose(),
                    self.limits.clone(),
                )
                .await
            }
            HttpsCredential::AuthorizedSavedProfile => {
                self.authorized_https(address, identity, &registry, files)
                    .await
            }
        }
        .map_err(|error| NamedHostError::TransportFailure {
            reason: format!(
                "cannot authenticate the local listener at {address}: {error}. See {}",
                local_log_path(&self.ctx).display()
            ),
        })?;
        if &session.identity != identity {
            return Err(NamedHostError::HostIdentityChanged {
                name: HostName::local(),
            });
        }
        session.identity = registry.local_identity(&self.ctx).await?;
        Ok(session)
    }

    async fn authorized_https(
        &self,
        address: &str,
        identity: &crate::host_client::HostIdentity,
        registry: &FileHostRegistry<NativeFs>,
        files: NativeFs,
    ) -> Result<HostSession, NamedHostError> {
        use crate::host_client::HostCredentials as _;
        let hosts = registry.hosts().await?;
        let mut matching = hosts.iter().filter(|host| {
            &host.identity == identity
                && matches!(&host.registration.endpoint,
                HostEndpoint::Https { url, .. } if url == address)
        });
        let host = matching
            .next()
            .filter(|_| matching.next().is_none())
            .ok_or_else(|| NamedHostError::TransportFailure {
                reason: "register exactly one authorized HTTPS profile for the local listener"
                    .to_owned(),
            })?;
        let credential = FileHostCredentials::new(files, &self.limits)
            .read(&host.registration.credential)
            .await?;
        self.connect(&host.registration.endpoint, credential).await
    }
}

impl NativeHostTransport {
    async fn private_socket(
        &self,
        socket: PathBuf,
        expected: Option<crate::host_client::HostIdentity>,
    ) -> Result<HostSession, NamedHostError> {
        let display = format!("unix:{}", socket.display());
        self.private_endpoint(
            crate::native::connect::ConnectAddr::Unix(socket),
            &display,
            expected,
        )
        .await
    }

    async fn private_endpoint(
        &self,
        address: crate::native::connect::ConnectAddr,
        display: &str,
        expected: Option<crate::host_client::HostIdentity>,
    ) -> Result<HostSession, NamedHostError> {
        use crate::shared::control::SandboxRpcClient;
        let error_at_socket = |error: &dyn std::fmt::Display| NamedHostError::TransportFailure {
            reason: format!(
                "cannot reach the local listener at {display}: {error}. See {}",
                local_log_path(&self.ctx).display()
            ),
        };
        let client = SandboxRpcClient::connect(self.ctx.clone(), address, self.limits.clone())
            .map_err(|error| error_at_socket(&error))?;
        let probe = client
            .probe_info()
            .await
            .map_err(|error| error_at_socket(&error))?;
        let identity = probe
            .host_identity
            .clone()
            .ok_or(NamedHostError::HostIdentityMissing)?;
        let files = host_files(&self.ctx).await?;
        let local_identity = FileHostRegistry::new(&self.ctx, files)
            .local_identity(&self.ctx)
            .await?;
        if &identity != expected.as_ref().unwrap_or(&local_identity) {
            return Err(NamedHostError::HostIdentityChanged {
                name: HostName::local(),
            });
        }
        Ok(HostSession {
            identity: local_identity,
            probe,
            provider: Arc::new(client),
        })
    }
}

#[async_trait]
impl HostTransport for NativeHostTransport {
    async fn local(&self) -> Result<HostSession, NamedHostError> {
        #[cfg(feature = "native-lan")]
        if let Some(endpoint) = crate::native::local_tls::discover(&self.ctx).await? {
            use crate::native::local_tls::LocalEndpoint;
            return match endpoint {
                LocalEndpoint::Unix { path, identity } => {
                    self.private_socket(path, Some(identity)).await
                }
                #[cfg(windows)]
                LocalEndpoint::NamedPipe {
                    name,
                    identity,
                    credential: crate::native::local_tls::NamedPipeCredential::SameWindowsAccount,
                } => {
                    use crate::native::connect::ConnectAddr;
                    let pipe = local_named_pipe(&self.ctx, &name).await?;
                    self.private_endpoint(
                        ConnectAddr::NamedPipe(pipe),
                        "named pipe",
                        Some(identity),
                    )
                    .await
                }
                #[cfg(not(windows))]
                LocalEndpoint::NamedPipe { .. } => Err(NamedHostError::TransportFailure {
                    reason: "local named pipes require Windows".to_owned(),
                }),
                LocalEndpoint::Tcp { .. } | LocalEndpoint::WireGuardTls { .. } => {
                    Err(NamedHostError::TransportFailure {
                        reason: "the management endpoint requires explicit authorization"
                            .to_owned(),
                    })
                }
                LocalEndpoint::Https {
                    address,
                    identity,
                    credential,
                    ..
                } => {
                    self.authenticated_https(&address, &identity, credential)
                        .await
                }
            };
        }
        #[cfg(feature = "native-lan")]
        if self
            .ctx
            .get::<crate::native::local_tls::LocalTransport>()
            .is_some()
        {
            return Err(NamedHostError::TransportFailure {
                reason: "no local management endpoint is published".to_owned(),
            });
        }
        self.private_socket(local_socket(&self.ctx).await?, None)
            .await
    }

    async fn connect(
        &self,
        endpoint: &HostEndpoint,
        credential: crate::shared::Secret,
    ) -> Result<HostSession, NamedHostError> {
        match endpoint {
            HostEndpoint::Cloudflare { .. } => Err(NamedHostError::AccessEnrollmentRequired),
            HostEndpoint::CloudflareAccess { .. } => Err(NamedHostError::PersonalSignInRequired),
            HostEndpoint::CloudflareToken { url, host } => {
                let http = HttpClientBuilder::new()
                    .expect_continue(false)
                    .default_header("User-Agent", crate::host_client::CLOUDFLARE_USER_AGENT)
                    .max_redirects(0)
                    .read_timeout(self.limits.rpc_timeout)
                    .build();
                let session = crate::host_client::https::connect_https_host(
                    self.ctx.clone(),
                    http,
                    url,
                    credential,
                    self.limits.clone(),
                )
                .await?;
                if session.probe.personal_host.as_ref() != Some(host) {
                    return Err(NamedHostError::HostIdentityMissing);
                }
                Ok(session)
            }
            HostEndpoint::CloudflarePersonal {
                url,
                session: expected,
            } => {
                let http = HttpClientBuilder::new()
                    .expect_continue(false)
                    .default_header("User-Agent", crate::host_client::CLOUDFLARE_USER_AGENT)
                    .max_redirects(0)
                    .read_timeout(self.limits.rpc_timeout)
                    .build();
                let session = connect_cloudflare_host(
                    self.ctx.clone(),
                    http,
                    url,
                    credential,
                    self.limits.clone(),
                )
                .await?;
                if session.probe.personal_host.as_ref() != Some(&expected.host) {
                    return Err(NamedHostError::HostIdentityMissing);
                }
                Ok(session)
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

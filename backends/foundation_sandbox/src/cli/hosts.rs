//! Register a control plane from the operator command.

use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use clap::{Args, Subcommand};
use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_netio::HttpClientBuilder;

use crate::host_client::{
    FileHostCredentials, FileHostRegistry, HostEndpoint, HostName, HostRegistration, HostRegistry,
    HostSession, HostTransport, NamedHostClient, NamedHostError, NamedHostServices, RegisteredHost,
};
use crate::project_deploy::{connect_cloudflare_host, tasks::read_private_token};
use crate::shared::host::SandboxHost;
use crate::shared::limits::SandboxLimits;

/// The host registration command arguments.
#[derive(Debug, Args)]
pub struct HostsArgs {
    #[command(subcommand)]
    command: HostsCommand,
}

#[derive(Debug, Subcommand)]
enum HostsCommand {
    /// Add an existing control plane.
    Add {
        #[command(subcommand)]
        host: AddHost,
    },
}

#[derive(Debug, Subcommand)]
enum AddHost {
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
        host:
            AddHost::Cloudflare {
                name,
                endpoint,
                token_file,
            },
    } = args.command;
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

    let token = read_private_token(&token_file, limits.max_error_message)
        .await
        .map_err(|_| NamedHostError::CredentialFailure)?;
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

pub(super) fn host_files(ctx: &Ctx) -> Result<NativeFs, NamedHostError> {
    let host = SandboxHost::from_ctx(ctx)?;
    host.fs.create_dir_all(&host.config.registry_dir, 0o700)?;
    NativeFs::new(&host.config.registry_dir).map_err(|_| NamedHostError::RegistryFailure)
}

pub(super) fn local_socket(ctx: &Ctx) -> Result<PathBuf, NamedHostError> {
    let host = SandboxHost::from_ctx(ctx)?;
    Ok(host.config.state_dir.join("control.sock"))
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

#[async_trait]
impl HostTransport for NativeHostTransport {
    async fn local(&self) -> Result<HostSession, NamedHostError> {
        use crate::native::connect::ConnectAddr;
        use crate::shared::control::SandboxRpcClient;

        let client = SandboxRpcClient::connect(
            self.ctx.clone(),
            ConnectAddr::Unix(local_socket(&self.ctx)?),
            self.limits.clone(),
        )?;
        let identity = client
            .probe_info()
            .await?
            .host_identity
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
            provider: Arc::new(client),
        })
    }

    async fn connect(
        &self,
        endpoint: &HostEndpoint,
        credential: crate::shared::Secret,
    ) -> Result<HostSession, NamedHostError> {
        let HostEndpoint::Cloudflare { url } = endpoint else {
            return Err(NamedHostError::TransportFailure {
                reason: "this command has no WireGuard connector".to_string(),
            });
        };
        let http = HttpClientBuilder::new()
            .expect_continue(false)
            .max_redirects(0)
            .read_timeout(self.limits.rpc_timeout)
            .build();
        connect_cloudflare_host(self.ctx.clone(), http, url, credential, self.limits.clone()).await
    }
}

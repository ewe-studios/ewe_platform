//! Load a project plan and register the resulting personal control plane.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::wrangler::{
    prepare_wrangler_output, WranglerOutputLimits,
};
use foundation_deployment_cloudflare::deploy::{
    DeployError, DeployFuture, DeploymentPlan, SecretSource, SecretStore,
};
use foundation_deployment_docker::client::DockerClient;
use foundation_nativeapis::native::vfs::NativeFs;
use serde::{Deserialize, Serialize};

use crate::host_client::{HostEndpoint, HostName};
use crate::native::deploy::CloudflareAccount;
use crate::project_deploy::{DeploymentKey, FileRegistry, PersonalWorkerRequest, RegistryFiles};
use crate::shared::{ids::SandboxId, limits::SandboxLimits, Secret};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct PersonalProject {
    project: String,
    account_id: String,
    access_team: String,
    worker_upload: PathBuf,
    plan: DeploymentPlan,
}

/// Manage the selected Cloudflare deployment.
#[derive(Debug, Clone, clap::Subcommand)]
pub enum CloudflareCommand {
    /// Sign in and register an existing personal Worker.
    Add(super::hosts::CloudflareRegistration),
    /// Renew the saved Cloudflare Access sign-in for one host.
    Refresh {
        /// Registered personal host.
        #[arg(long)]
        host: HostName,
        /// Select this verified deployment owner.
        #[arg(long)]
        owner: Option<String>,
        /// Select this user when several sign-ins share the same host.
        #[arg(long)]
        signed_in: Option<String>,
    },
    /// Allow one exact email to sign in to a registered personal Worker.
    Grant {
        /// Registered deployment name.
        #[arg(long)]
        host: HostName,
        /// Exact email address to allow.
        #[arg(long)]
        email: String,
        /// Project containing the personal deployment receipt.
        #[arg(long, default_value = ".")]
        project_root: PathBuf,
    },
}

pub(super) async fn administration(
    ctx: Ctx,
    command: CloudflareCommand,
    limits: SandboxLimits,
) -> i32 {
    let result = match command {
        CloudflareCommand::Add(args) => args
            .run(ctx, limits)
            .await
            .map(|record| format!("Registered {}.", record.registration.name))
            .map_err(|error| error.to_string()),
        CloudflareCommand::Refresh {
            host,
            owner,
            signed_in,
        } => {
            #[cfg(feature = "native-lan")]
            {
                super::hosts::refresh_cloudflare(
                    &ctx,
                    &host,
                    owner.as_deref(),
                    signed_in.as_deref(),
                    &limits,
                )
                .await
                .map(|()| format!("Renewed the sign-in for {host}."))
                .map_err(|error| error.to_string())
            }
            #[cfg(not(feature = "native-lan"))]
            {
                let _ = (host, owner, signed_in);
                Err("this build requires Cloudflare Access sign-in support".to_string())
            }
        }
        CloudflareCommand::Grant {
            host,
            email,
            project_root,
        } => grant(&ctx, &host, &email, project_root, &limits)
            .await
            .map(|()| format!("Verified the email grant on {host}."))
            .map_err(|error| error.to_string()),
    };
    match result {
        Ok(message) => {
            println!("{message}");
            0
        }
        Err(error) => {
            eprintln!("ewe_sandbox: {error}");
            125
        }
    }
}

async fn grant(
    ctx: &Ctx,
    name: &HostName,
    email: &str,
    project: PathBuf,
    limits: &SandboxLimits,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let fs = ctx
        .get::<NativeFs>()
        .ok_or_else(|| std::io::Error::other("project filesystem unavailable"))?
        .scope_directory_async(project)
        .await?;
    let manifest = RegistryFiles::new(ctx, fs.clone())
        .read_file::<PersonalProject>("/deploy/cf/personal.toml".into())
        .await?
        .ok_or_else(|| std::io::Error::other("project has no personal deployment manifest"))?;
    let key = DeploymentKey::new(manifest.project.clone(), name.to_string())?;
    let hosts = super::hosts::client(ctx, limits).await?.hosts().await?;
    let mut candidates = hosts.iter().filter(|h| h.registration.name == *name);
    let (owner, endpoint) = match candidates.next().map(|h| &h.registration.endpoint) {
        Some(HostEndpoint::CloudflarePersonal { url, session })
            if session
                .host
                .owner()
                .eq_ignore_ascii_case(&session.signed_in_email) =>
        {
            (&session.host, url.as_str())
        }
        _ => {
            return Err(std::io::Error::other(
                "grant access from the owner's verified personal registration",
            )
            .into())
        }
    };
    if candidates.next().is_some() {
        return Err(std::io::Error::other(
            "the name has multiple personal registrations; select the owner's profile",
        )
        .into());
    }
    if std::env::var("CLOUDFLARE_ACCOUNT_ID").is_ok_and(|account| account != manifest.account_id) {
        return Err(std::io::Error::other(
            "CLOUDFLARE_ACCOUNT_ID differs from the registered project",
        )
        .into());
    }
    let token = std::env::var("CLOUDFLARE_API_TOKEN")
        .ok()
        .filter(|t| !t.is_empty())
        .map(Secret::new)
        .ok_or_else(|| {
            std::io::Error::other(
                "set CLOUDFLARE_API_TOKEN to an administrator credential for this account",
            )
        })?;
    FileRegistry::new(ctx, manifest.project, fs)?
        .grant_personal_email(
            &key,
            owner,
            CloudflareAccount {
                id: manifest.account_id,
                token,
            },
            Some(endpoint),
            email,
            crate::native::deploy::deployment_http_client(limits),
        )
        .await?;
    Ok(())
}

pub(super) async fn create(
    ctx: Ctx,
    name: Option<String>,
    email: Option<String>,
    project_root: PathBuf,
    limits: SandboxLimits,
) -> i32 {
    let (Some(name), Some(email)) = (name, email) else {
        eprintln!("Personal Cloudflare provisioning needs both --name and --email.");
        return 2;
    };
    match provision(&ctx, name, &email, project_root, limits).await {
        Ok(endpoint) => {
            println!("{endpoint}");
            0
        }
        Err(error) => {
            eprintln!("{error}");
            125
        }
    }
}

async fn provision(
    ctx: &Ctx,
    name: String,
    email: &str,
    project_root: PathBuf,
    limits: SandboxLimits,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let root = ctx
        .get::<NativeFs>()
        .ok_or_else(|| std::io::Error::other("project filesystem unavailable"))?
        .scope_directory_async(project_root)
        .await?;
    let files = RegistryFiles::new(ctx, root.clone());
    let manifest = files
        .read_file::<PersonalProject>("/deploy/cf/personal.toml".into())
        .await?
        .ok_or_else(|| std::io::Error::other("project has no deploy/cf/personal.toml"))?;
    let name = name.parse::<HostName>()?;
    if name.is_local() {
        return Err(std::io::Error::other("the local host name is reserved").into());
    }
    let key = DeploymentKey::new(manifest.project.clone(), name.to_string())?;
    let limits = limits.for_cloudflare();
    let client = super::hosts::client(ctx, &limits).await?;
    let known = client.hosts().await?.into_iter().find(|registered| {
        registered.registration.name == name
            && match &registered.registration.endpoint {
                HostEndpoint::CloudflarePersonal { session, .. } => {
                    session.host.owner().eq_ignore_ascii_case(email)
                }
                _ => true,
            }
    });
    let expected_endpoint = match known.as_ref().map(|entry| &entry.registration.endpoint) {
        Some(
            HostEndpoint::CloudflareAccess { url } | HostEndpoint::CloudflarePersonal { url, .. },
        ) => Some(url.as_str()),
        Some(_) => return Err(std::io::Error::other("the host name is already registered").into()),
        None => None,
    };
    let provider_token = std::env::var("CLOUDFLARE_API_TOKEN")
        .ok()
        .filter(|token| !token.is_empty())
        .map(Secret::new)
        .ok_or_else(|| std::io::Error::other("CLOUDFLARE_API_TOKEN is required"))?;
    let secrets = Arc::new(ProjectSecrets::from_environment(&manifest.plan)?);
    let upload = root.canonicalize_path_async(manifest.worker_upload).await?;
    let staging = format!(".personal-worker-{}", SandboxId::generate(ctx));
    let stage = root
        .create_staging_directory_async(staging.clone().into(), 0o700)
        .await?;
    let bundle = prepare_wrangler_output(
        &upload,
        &root.root().join(staging),
        &manifest.plan,
        WranglerOutputLimits::default(),
    )
    .await?;
    let registry = FileRegistry::new(ctx, manifest.project, root)?;
    let endpoint = registry
        .provision_personal_worker(
            ctx,
            PersonalWorkerRequest {
                key: &key,
                email,
                expected_endpoint,
                team: &manifest.access_team,
                account: CloudflareAccount {
                    id: manifest.account_id,
                    token: provider_token,
                },
                plan: manifest.plan,
                bundle,
                secrets,
                engine: DockerClient::connect_with_defaults()?,
                http: crate::native::deploy::deployment_http_client(&limits),
                limits: &limits,
            },
        )
        .await?;
    drop(stage);
    if known.is_some() {
        client.inspect(&name).await?;
    } else {
        super::hosts::register_cloudflare(ctx.clone(), name, endpoint.clone(), limits).await?;
    }
    Ok(endpoint)
}

struct ProjectSecrets(BTreeMap<String, Secret>);

impl ProjectSecrets {
    fn from_environment(plan: &DeploymentPlan) -> Result<Self, std::io::Error> {
        let mut secrets = BTreeMap::new();
        for reference in plan
            .secrets
            .iter()
            .filter(|entry| entry.name != "SANDBOX_TOKEN")
        {
            if reference.source != SecretSource::WorkerSecret {
                return Err(std::io::Error::other(
                    "unsupported personal Worker secret source",
                ));
            }
            let value = std::env::var(&reference.name)
                .ok()
                .filter(|value| !value.is_empty())
                .ok_or_else(|| std::io::Error::other("a project Worker secret is missing"))?;
            secrets.insert(reference.name.clone(), Secret::new(value));
        }
        Ok(Self(secrets))
    }
}

impl SecretStore for ProjectSecrets {
    fn get(
        &self,
        name: &str,
        source: &SecretSource,
    ) -> DeployFuture<'_, Result<Secret, DeployError>> {
        let value = self
            .0
            .get(name)
            .filter(|_| *source == SecretSource::WorkerSecret)
            .cloned();
        Box::pin(async move {
            value.ok_or_else(|| DeployError::InvalidPlan {
                field: "secrets".into(),
                reason: "unknown project Worker secret reference".into(),
            })
        })
    }
}

//! Load a project plan and register the resulting personal control plane.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::{
    ContainerImage, DeployError, DeployFuture, DeploymentPlan, SecretSource, SecretStore,
};
use foundation_deployment_docker::client::DockerClient;
use foundation_nativeapis::native::vfs::NativeFs;
use serde::{Deserialize, Serialize};

use crate::host_client::{HostEndpoint, HostName, RegisteredHost};
use crate::native::deploy::CloudflareAccount;
use crate::project_deploy::{DeploymentKey, FileRegistry, PersonalWorkerRequest, RegistryFiles};
use crate::shared::{limits::SandboxLimits, personal_host::PersonalHostKey, Secret};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct PersonalProject {
    project: String,
    account_id: Option<String>,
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
        CloudflareCommand::Grant { host, email } => {
            #[cfg(feature = "native-lan")]
            {
                grant(&ctx, &host, &email, &limits)
                    .await
                    .map(|()| format!("Verified the email grant on {host}."))
                    .map_err(|error| error.to_string())
            }
            #[cfg(not(feature = "native-lan"))]
            {
                let _ = (host, email);
                Err("this build requires Cloudflare Access sign-in support".to_string())
            }
        }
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

#[cfg(feature = "native-lan")]
async fn grant(
    ctx: &Ctx,
    name: &HostName,
    email: &str,
    limits: &SandboxLimits,
) -> Result<(), crate::host_client::NamedHostError> {
    use crate::host_client::managed_oauth::ManagedAccessCredentials;
    use crate::host_client::{FileHostRegistry, PersonalHostSelection};
    let files = super::hosts::host_files(ctx).await?;
    let registry = FileHostRegistry::new(ctx, files.clone());
    let selection = ctx.get::<PersonalHostSelection>();
    ManagedAccessCredentials::native(ctx, files, limits)
        .grant_selected(
            &registry,
            name,
            selection.as_ref().and_then(|s| s.owner.as_deref()),
            selection.as_ref().and_then(|s| s.signed_in.as_deref()),
            email,
        )
        .await
}

pub(super) struct CreateArgs {
    pub(super) name: Option<String>,
    pub(super) alias: Option<HostName>,
    pub(super) email: Option<String>,
    pub(super) account_id: Option<String>,
    pub(super) with_cf_access: bool,
    pub(super) confirm_container_prewrite_failure: Option<String>,
    pub(super) login_timeout: u64,
    pub(super) project_root: PathBuf,
}

pub(super) async fn create(ctx: Ctx, args: CreateArgs, limits: SandboxLimits) -> i32 {
    let CreateArgs {
        name,
        alias,
        email,
        account_id,
        with_cf_access,
        confirm_container_prewrite_failure,
        login_timeout,
        project_root,
    } = args;
    let (host, existing) = if let (None, Some(alias)) = (&email, &alias) {
        match existing_project_host(&ctx, alias, name.as_deref(), account_id.as_deref(), &limits)
            .await
        {
            Ok(found) => (found.0, Some(found.1)),
            Err(error) => {
                eprintln!("{error}");
                return 125;
            }
        }
    } else {
        let Some(name) = name else {
            eprintln!("Personal Cloudflare provisioning needs --name.");
            return 2;
        };
        let Some(email) = email else {
            eprintln!("Personal Cloudflare provisioning needs --email.");
            return 2;
        };
        let Some(account_id) = account_id.or_else(|| std::env::var("CLOUDFLARE_ACCOUNT_ID").ok())
        else {
            eprintln!("Select a Cloudflare account with CLOUDFLARE_ACCOUNT_ID or --account-id.");
            return 2;
        };
        let host = match PersonalHostKey::new(&account_id, &email, &name) {
            Ok(host) => host,
            Err(error) => {
                eprintln!("{error}");
                return 2;
            }
        };
        (host, None)
    };
    match provision(
        &ctx,
        host,
        alias,
        existing,
        with_cf_access,
        confirm_container_prewrite_failure.as_deref(),
        login_timeout,
        project_root,
        limits,
    )
    .await
    {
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

async fn existing_project_host(
    ctx: &Ctx,
    alias: &HostName,
    name: Option<&str>,
    account: Option<&str>,
    limits: &SandboxLimits,
) -> Result<(PersonalHostKey, RegisteredHost), Box<dyn std::error::Error + Send + Sync>> {
    let client = super::hosts::client(ctx, limits).await?;
    let record = client.registration(alias).await?;
    let Some((host, _)) = record.registration.endpoint.personal_plane() else {
        return Err(
            std::io::Error::other("this alias has no verified personal control plane").into(),
        );
    };
    if name.is_some_and(|name| name != host.name())
        || account.is_some_and(|account| !account.eq_ignore_ascii_case(host.account()))
    {
        return Err(
            std::io::Error::other("the requested identity differs from the saved host").into(),
        );
    }
    Ok((host.clone(), record))
}

#[allow(
    clippy::too_many_lines,
    clippy::too_many_arguments,
    reason = "the provisioning sequence is one linear flow"
)]
async fn provision(
    ctx: &Ctx,
    host: PersonalHostKey,
    alias: Option<HostName>,
    existing: Option<RegisteredHost>,
    with_cf_access: bool,
    confirm_container_prewrite_failure: Option<&str>,
    login_timeout: u64,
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
    if manifest
        .account_id
        .as_ref()
        .is_some_and(|account| !account.eq_ignore_ascii_case(host.account()))
    {
        return Err(
            std::io::Error::other("the project plan selects another Cloudflare account").into(),
        );
    }
    let explicit_alias = alias.is_some();
    let name = match alias {
        Some(alias) => alias,
        None => host.name().parse::<HostName>()?,
    };
    if name.is_local() {
        return Err(std::io::Error::other("the local host alias is reserved").into());
    }
    let key = DeploymentKey::new(manifest.project.clone(), host.name().to_owned())?;
    let limits = limits.for_cloudflare();
    let client = super::hosts::client(ctx, &limits).await?;
    let mut matching = client
        .personal_hosts(&host)
        .await?
        .into_iter()
        .filter(|registered| match &registered.registration.endpoint {
            HostEndpoint::CloudflarePersonal { session, .. } => {
                session.signed_in_email == host.owner()
            }
            HostEndpoint::CloudflareToken { .. } => true,
            _ => false,
        });
    let known = matching.next();
    if existing
        .as_ref()
        .is_some_and(|saved| known.as_ref() != Some(saved))
    {
        return Err(
            std::io::Error::other("the saved owner registration is no longer available").into(),
        );
    }
    if matching.next().is_some() {
        return Err(crate::host_client::NamedHostError::AmbiguousHost { name }.into());
    }
    if known.as_ref().is_some_and(|entry| {
        matches!(
            entry.registration.endpoint,
            HostEndpoint::CloudflarePersonal { .. }
        ) != with_cf_access
    }) {
        return Err(
            std::io::Error::other("the saved plane uses a different authentication mode").into(),
        );
    }
    if explicit_alias
        && known
            .as_ref()
            .is_some_and(|entry| entry.registration.name != name)
    {
        return Err(
            std::io::Error::other("this plane already has a different saved host alias").into(),
        );
    }
    let expected_endpoint = known
        .as_ref()
        .and_then(|entry| entry.registration.endpoint.personal_plane())
        .map(|(_, url)| url);
    match client.registration(&name).await {
        Ok(record) if known.as_ref() == Some(&record) => {}
        Ok(_) => {
            return Err(std::io::Error::other("this host alias belongs to another plane").into());
        }
        Err(crate::host_client::NamedHostError::UnknownHost { .. }) => {}
        Err(error) => return Err(error.into()),
    }
    if let Some(known) = &known {
        client.inspect_registration(known).await?;
    }
    let provider_token = std::env::var("CLOUDFLARE_API_TOKEN")
        .ok()
        .filter(|token| !token.is_empty())
        .map(Secret::new)
        .ok_or_else(|| std::io::Error::other("CLOUDFLARE_API_TOKEN is required"))?;
    let secrets = Arc::new(ProjectSecrets::from_plan(&manifest.plan)?);
    let upload = root.canonicalize_path_async(manifest.worker_upload).await?;
    let registry = FileRegistry::new(ctx, manifest.project, root)?;
    let engine = if matches!(
        manifest.plan.containers.as_slice(),
        [container] if matches!(container.image, ContainerImage::LocalImage(_))
    ) {
        Some(DockerClient::connect_with_defaults()?)
    } else {
        None
    };
    let mut candidate = registry
        .provision_personal_worker_candidate(
            ctx,
            PersonalWorkerRequest {
                key: &key,
                host: &host,
                with_cf_access,
                expected_endpoint,
                team: &manifest.access_team,
                account: CloudflareAccount {
                    id: host.account().to_owned(),
                    token: provider_token,
                },
                plan: manifest.plan,
                worker_upload: upload,
                secrets,
                engine,
                http: crate::native::deploy::deployment_http_client(&limits),
                limits: &limits,
            },
            confirm_container_prewrite_failure,
        )
        .await?;
    let endpoint = candidate.endpoint.clone();
    if with_cf_access {
        registry
            .check_personal_worker_candidate(ctx, &key, &host, &endpoint, &candidate.deployment)
            .await?;
    }
    if let Some(known) = known {
        client.inspect_registration(&known).await?;
    } else if with_cf_access {
        super::hosts::register_cloudflare(
            ctx.clone(),
            super::hosts::CloudflareRegistration::access(name, endpoint.clone(), login_timeout),
            Some(&host),
            limits,
        )
        .await?;
    } else {
        let token = candidate.control_token.take().ok_or_else(|| {
            std::io::Error::other("SANDBOX_TOKEN is required without --with-cf-access")
        })?;
        super::hosts::register_cloudflare_with_token(
            ctx.clone(),
            name,
            endpoint.clone(),
            token,
            &host,
            limits,
        )
        .await?;
    }
    if with_cf_access {
        registry
            .confirm_personal_worker_registration(ctx, &key, &host, &candidate)
            .await?;
    }
    Ok(endpoint)
}

struct ProjectSecrets(BTreeMap<String, OnceLock<Option<Secret>>>);

impl ProjectSecrets {
    fn from_plan(plan: &DeploymentPlan) -> Result<Self, std::io::Error> {
        let mut secrets = BTreeMap::new();
        for reference in &plan.secrets {
            if reference.name == "CLOUDFLARE_API_TOKEN" {
                return Err(std::io::Error::other(
                    "the account management token cannot be a Worker secret",
                ));
            }
            if reference.source != SecretSource::WorkerSecret {
                return Err(std::io::Error::other(
                    "unsupported personal Worker secret source",
                ));
            }
            secrets.entry(reference.name.clone()).or_default();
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
        let entry = self
            .0
            .get(name)
            .filter(|_| *source == SecretSource::WorkerSecret);
        let value = entry.and_then(|entry| {
            entry
                .get_or_init(|| {
                    std::env::var(name)
                        .ok()
                        .filter(|value| !value.is_empty())
                        .map(Secret::new)
                })
                .clone()
        });
        Box::pin(async move {
            value.ok_or_else(|| DeployError::InvalidPlan {
                field: "secrets".into(),
                reason: "a declared project Worker secret is unavailable".into(),
            })
        })
    }
}

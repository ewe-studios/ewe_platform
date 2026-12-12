//! Publish prepared Worker modules through an authority for one project.

use std::collections::BTreeMap;
use std::future::Future;
use std::io::Read as _;
use std::path::PathBuf;
use std::sync::Arc;

use foundation_connectrpc::{Code, ConnectError, ConnectResult, Request, Response, RpcCtx};
use foundation_context::{Ctx, Instant};
use foundation_core::valtron::{from_future, send};
use foundation_deployment_cloudflare::deploy::wrangler::WranglerOutputLimits;
use foundation_deployment_cloudflare::deploy::{
    Binding, CloudflareDeployHost, DeployError, DeploymentOutcome, DeploymentPlan,
    FoundationCloudflareDeployer, GeneratedCloudflareApi, PreparedWorkerBundle, SecretRef,
    SecretStore, WorkerDeployment, WorkerModuleKind,
};
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::OpenMode;
use foundation_netio::DynNetClient;
use sha2::{Digest as _, Sha256};

use crate::host_client::HostIdentity;
use crate::shared::ids::SandboxId;
use crate::shared::limits::SandboxLimits;
use crate::shared::rpc::messages::Empty;
use crate::shared::rpc::worker_publication::{
    WorkerPublicationBegin, WorkerPublicationCleanup, WorkerPublicationInput,
    WorkerPublicationService,
};
use crate::shared::sandboxfile::WorkerBase;
use crate::shared::worker_workload::{WorkerPublication, WorkerPublicationTarget, WorkerWorkload};

mod route;
mod stage;

/// Cloudflare account and namespace chosen by the authority's operator.
pub struct WorkerPublicationPolicy {
    /// Verified identity of the registered project.
    pub project: HostIdentity,
    /// Tool and version combinations permitted for this project.
    pub tools: Vec<WorkerBase>,
    /// The Cloudflare account identifier.
    pub account: String,
    /// A reserved prefix for this project's workload scripts.
    pub prefix: String,
    /// The project's approved `workers.dev` subdomain.
    pub subdomain: String,
    /// The project's approved runtime compatibility date.
    pub compatibility_date: String,
    /// Provider bindings approved for this project.
    pub bindings: Vec<Binding>,
    /// Secret references approved for each published workload.
    pub workload_secrets: Vec<SecretRef>,
    /// The authority's credential reference, resolved only at the provider.
    pub credential: SecretRef,
}

/// Native publication authority for one registered project.
pub struct WorkerPublicationAuthority {
    http: DynNetClient,
    provider_url: String,
    policy: WorkerPublicationPolicy,
    secrets: Arc<dyn SecretStore>,
    limits: SandboxLimits,
    bundle_limits: WranglerOutputLimits,
}

impl WorkerPublicationAuthority {
    /// Inject the project's approved publishing scope and HTTP transport.
    #[must_use]
    pub fn new(
        http: DynNetClient,
        policy: WorkerPublicationPolicy,
        secrets: Arc<dyn SecretStore>,
        limits: SandboxLimits,
        bundle_limits: WranglerOutputLimits,
    ) -> Self {
        Self {
            http,
            provider_url: "https://api.cloudflare.com/client/v4".into(),
            policy,
            secrets,
            limits,
            bundle_limits,
        }
    }

    /// Select the provider API address at the project authority entry point.
    #[must_use]
    pub fn with_provider_url(mut self, url: String) -> Self {
        self.provider_url = url;
        self
    }

    /// Construct the plan allowed for this project's workload.
    /// # Errors
    /// Rejects a foreign project, an unapproved tool, or an invalid project prefix.
    pub fn plan(
        &self,
        workload: &WorkerWorkload,
        receipt: &SandboxId,
    ) -> Result<DeploymentPlan, DeployError> {
        self.check_target(&workload.project, &workload.tool)?;
        let script = self.candidate_script(receipt);
        Ok(DeploymentPlan {
            worker: WorkerDeployment {
                name: script,
                main: workload.main_module.clone().into(),
                compatibility_date: self.policy.compatibility_date.clone(),
                cpu_ms: None,
            },
            bindings: self.policy.bindings.clone(),
            migrations: Vec::new(),
            containers: Vec::new(),
            routes: Vec::new(),
            secrets: self.policy.workload_secrets.clone(),
        })
    }

    fn check_target(&self, project: &HostIdentity, tool: &WorkerBase) -> Result<(), DeployError> {
        let candidate = format!("{}-candidate-000000000000", self.policy.prefix);
        if project != &self.policy.project
            || !self.policy.tools.contains(tool)
            || !dns_label(&self.policy.prefix)
            || !dns_label(&self.policy.subdomain)
            || !dns_label(&candidate)
        {
            return Err(DeployError::InvalidPlan {
                field: "workload authority scope".into(),
                reason: "the project or tool is outside the publication policy".into(),
            });
        }
        Ok(())
    }

    fn candidate_script(&self, receipt: &SandboxId) -> String {
        format!("{}-candidate-{receipt}", self.policy.prefix)
    }

    /// Publish a verified bundle with the authorized account and script name.
    /// # Errors
    /// Returns scope, artifact validation, or provider errors.
    pub async fn publish(
        &self,
        ctx: &Ctx,
        workload: &WorkerWorkload,
        receipt: &SandboxId,
        bundle: PreparedWorkerBundle,
    ) -> Result<DeploymentOutcome, DeployError> {
        let plan = self.plan(workload, receipt)?;
        workload
            .validate(
                self.bundle_limits.max_part_bytes,
                self.bundle_limits.max_artifact_bytes,
                self.bundle_limits.max_modules,
            )
            .map_err(|_| {
                invalid_bundle("the declaration exceeds configured limits or has invalid modules")
            })?;
        let files = ctx
            .get::<NativeFs>()
            .ok_or_else(|| DeployError::HostNotConfigured {
                entry: "Worker publication filesystem".into(),
            })?;
        verify_modules(&files, workload, &bundle).await?;
        let api = self.provider(&plan.worker.name).await?;
        let expected_address = format!(
            "https://{}.{}.workers.dev",
            plan.worker.name, self.policy.subdomain
        );
        if api.account_worker_url().await? != expected_address {
            return Err(DeployError::InvalidPlan {
                field: "workload authority subdomain".into(),
                reason: "the account subdomain differs from the publication policy".into(),
            });
        }
        let ctx = ctx.fork();
        ctx.store(
            CloudflareDeployHost::new()
                .with_api(Arc::new(api))
                .with_secrets(self.secrets.clone()),
        );
        let outcome = FoundationCloudflareDeployer::new()
            .deploy_prepared(ctx, plan, bundle)
            .await?;
        if outcome.worker_url != expected_address {
            return Err(DeployError::InvalidPlan {
                field: "workload authority subdomain".into(),
                reason: "the activated Worker address differs from the publication policy".into(),
            });
        }
        Ok(outcome)
    }
    async fn provider(&self, script: &str) -> Result<GeneratedCloudflareApi, DeployError> {
        let token = self
            .secrets
            .get(&self.policy.credential.name, &self.policy.credential.source)
            .await?;
        Ok(GeneratedCloudflareApi::new(
            self.http.clone(),
            &self.policy.account,
            script,
            &self.provider_url,
            token,
        ))
    }

    async fn cleanup_candidate(
        &self,
        project: &HostIdentity,
        receipt: &SandboxId,
    ) -> Result<(), DeployError> {
        if project != &self.policy.project {
            return Err(invalid_bundle(
                "the candidate belongs to a different project",
            ));
        }
        let script = self.candidate_script(receipt);
        if !dns_label(&script) || !dns_label(&self.policy.prefix) {
            return Err(invalid_bundle("the configured candidate prefix is invalid"));
        }
        self.provider(&script)
            .await?
            .delete_configured_script()
            .await
    }
}

/// The RPC endpoint that accepts prepared modules from one project principal.
pub struct WorkerPublicationRpc {
    context: Ctx,
    authority: Arc<WorkerPublicationAuthority>,
    principal: String,
    stage_root: PathBuf,
    receipts: std::sync::Mutex<BTreeMap<SandboxId, ReceiptEntry>>,
}

struct ReceiptEntry {
    retain_until: Instant,
    operation: Arc<futures::lock::Mutex<ReceiptOperation>>,
}

#[derive(Default)]
struct ReceiptOperation {
    claim: Option<Box<WorkerPublicationBegin>>,
    publication: Option<WorkerPublication>,
    revoked: bool,
    removed: bool,
}

impl WorkerPublicationRpc {
    /// Inject native effects, the authority, approved subject, and private staging root.
    #[must_use]
    pub fn new(
        context: Ctx,
        authority: Arc<WorkerPublicationAuthority>,
        principal: String,
        stage_root: PathBuf,
    ) -> Self {
        Self {
            context,
            authority,
            principal,
            stage_root,
            receipts: std::sync::Mutex::new(BTreeMap::new()),
        }
    }

    fn receipt(
        &self,
        receipt: &SandboxId,
    ) -> ConnectResult<Arc<futures::lock::Mutex<ReceiptOperation>>> {
        let now = self.context.clock().now();
        let limits = &self.authority.limits;
        let mut receipts = self
            .receipts
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        receipts
            .retain(|_, entry| entry.retain_until > now || Arc::strong_count(&entry.operation) > 1);
        if receipts.len() >= limits.max_workload_receipts && !receipts.contains_key(receipt) {
            return Err(ConnectError::new(
                Code::ResourceExhausted,
                "the publication authority has too many receipts",
            )
            .into());
        }

        let retain_until =
            now + limits.upload_idle_timeout + limits.rpc_timeout + limits.create_deadline();
        let entry = receipts
            .entry(receipt.clone())
            .or_insert_with(|| ReceiptEntry {
                retain_until,
                operation: Arc::new(futures::lock::Mutex::new(ReceiptOperation::default())),
            });
        entry.retain_until = retain_until;
        Ok(Arc::clone(&entry.operation))
    }

    fn authorize(&self, ctx: &RpcCtx) -> ConnectResult<()> {
        let subject = ctx
            .extension::<foundation_auth::AuthInfo>()
            .and_then(|auth| auth.context.sub.as_deref())
            .ok_or_else(|| {
                ConnectError::new(Code::Unauthenticated, "project authentication is required")
            })?;
        if subject != self.principal {
            return Err(ConnectError::new(
                Code::PermissionDenied,
                "the caller does not own this project",
            )
            .into());
        }
        Ok(())
    }
}

impl WorkerPublicationService for WorkerPublicationRpc {
    fn preflight(
        &self,
        ctx: RpcCtx,
        request: Request<WorkerPublicationTarget>,
    ) -> impl Future<Output = ConnectResult<Response<Empty>>> {
        let target = request.into_message();
        std::future::ready(self.authorize(&ctx).and_then(|()| {
            self.authority
                .check_target(&target.project, &target.tool)
                .map_err(|_| stage::invalid("the selected project or build tool is unavailable"))?;
            Ok(Response::new(Empty {}))
        }))
    }

    async fn publish(
        &self,
        mut ctx: RpcCtx,
        input: impl futures::Stream<Item = ConnectResult<WorkerPublicationInput>> + Send,
    ) -> ConnectResult<Response<WorkerPublication>> {
        self.authorize(&ctx)?;
        ctx.ctx = self.context.clone();
        let mut input = std::pin::pin!(input);
        let Some(WorkerPublicationInput::Begin(begin)) = stage::next_frame(
            &ctx,
            input.as_mut(),
            self.authority.limits.upload_idle_timeout,
        )
        .await?
        else {
            return Err(stage::invalid("the publication requires a module declaration").into());
        };
        self.authority
            .check_target(&begin.workload.project, &begin.workload.tool)
            .map_err(|_| stage::invalid("the selected project or build tool is unavailable"))?;
        let operation = self.receipt(&begin.receipt)?;
        let files = ctx.ctx.get::<NativeFs>().ok_or_else(|| {
            ConnectError::new(
                Code::FailedPrecondition,
                "the project authority has no staging filesystem",
            )
        })?;
        let staged = stage::receive(
            &ctx,
            &files,
            &self.stage_root,
            &begin,
            input,
            &self.authority.limits,
            self.authority.bundle_limits,
        )
        .await?;
        let authority = Arc::clone(&self.authority);
        let (mut reply, result) = futures::channel::oneshot::channel();
        // The authority owns the verified directory and the provider request.
        // A disconnected RPC drops only its response receiver.
        send(from_future(async move {
            let published = publish_owned(
                &authority,
                &ctx,
                begin,
                staged,
                operation,
                reply.cancellation(),
            )
            .await;
            drop(reply.send(published));
        }))
        .map_err(|_| ConnectError::new(Code::Unavailable, "cannot start the publisher"))?;
        let publication = result
            .await
            .map_err(|_| ConnectError::new(Code::Unavailable, "the publisher stopped"))??;
        Ok(Response::new(publication))
    }

    async fn cleanup(
        &self,
        ctx: RpcCtx,
        request: Request<WorkerPublicationCleanup>,
    ) -> ConnectResult<Response<Empty>> {
        self.authorize(&ctx)?;
        let target = request.into_message();
        if target.project != self.authority.policy.project {
            return Err(ConnectError::new(
                Code::PermissionDenied,
                "the candidate does not belong to this publication authority",
            )
            .into());
        }
        let operation = self.receipt(&target.receipt)?;
        let mut state = operation.lock().await;
        if state.removed {
            return Ok(Response::new(Empty {}));
        }
        *state = ReceiptOperation {
            revoked: true,
            ..ReceiptOperation::default()
        };
        self.authority
            .cleanup_candidate(&target.project, &target.receipt)
            .await
            .map_err(|error| match error {
                DeployError::InvalidPlan { .. } => ConnectError::new(
                    Code::PermissionDenied,
                    "the candidate does not belong to this publication authority",
                ),
                _ => ConnectError::new(
                    Code::Unavailable,
                    "the publisher could not remove the candidate",
                ),
            })?;
        state.removed = true;
        Ok(Response::new(Empty {}))
    }
}

async fn publish_owned(
    authority: &WorkerPublicationAuthority,
    ctx: &RpcCtx,
    begin: Box<WorkerPublicationBegin>,
    staged: stage::VerifiedModules,
    operation: Arc<futures::lock::Mutex<ReceiptOperation>>,
    response_closed: impl Future<Output = ()> + Send,
) -> ConnectResult<WorkerPublication> {
    let mut state = operation.lock().await;
    if state.revoked {
        return Err(ConnectError::new(Code::FailedPrecondition, "the receipt was removed").into());
    }
    if state.claim.as_ref().is_some_and(|claim| claim != &begin) {
        return Err(stage::invalid("the receipt names a different module declaration").into());
    }
    if let Some(publication) = &state.publication {
        return Ok(publication.clone());
    }
    state.claim = Some(begin.clone());
    let (bundle, directory) = staged.into_parts();
    let result = authority
        .publish(&ctx.ctx, &begin.workload, &begin.receipt, bundle)
        .await;
    drop(directory);
    let outcome = result.map_err(|error| match error {
        DeployError::InvalidPlan { .. } => {
            stage::invalid("the staged Worker modules failed verification")
        }
        _ => ConnectError::new(
            Code::Unavailable,
            "the project publisher could not activate the Worker",
        ),
    })?;
    if let Err(error) = authority
        .wait_for_route(ctx, &outcome.worker_url, response_closed)
        .await
    {
        state.revoked = true;
        if authority
            .cleanup_candidate(&begin.workload.project, &begin.receipt)
            .await
            .is_err()
        {
            return Err(ConnectError::new(
                Code::Unavailable,
                "the Worker route was unavailable and the publisher could not remove its candidate",
            )
            .into());
        }
        state.removed = true;
        return Err(error);
    }
    let publication = WorkerPublication {
        deployment: outcome.id.to_string(),
        address: outcome.worker_url,
    };
    state.publication = Some(publication.clone());
    Ok(publication)
}

fn dns_label(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 63
        && !value.starts_with('-')
        && !value.ends_with('-')
        && value
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

fn module_kind(content_type: &str) -> Option<WorkerModuleKind> {
    match content_type {
        "application/javascript+module" => Some(WorkerModuleKind::EsModule),
        "application/javascript" => Some(WorkerModuleKind::CommonJs),
        "application/wasm" => Some(WorkerModuleKind::Wasm),
        "text/plain" => Some(WorkerModuleKind::Text),
        "application/octet-stream" => Some(WorkerModuleKind::Data),
        _ => None,
    }
}

async fn verify_modules(
    files: &NativeFs,
    workload: &WorkerWorkload,
    bundle: &PreparedWorkerBundle,
) -> Result<(), DeployError> {
    if bundle.main_module != workload.main_module || bundle.modules.len() != workload.modules.len()
    {
        return Err(invalid_bundle(
            "the prepared module list differs from its declaration",
        ));
    }
    for (module, declared) in bundle.modules.iter().zip(&workload.modules) {
        if module.name != declared.name || module_kind(&declared.content_type) != Some(module.kind)
        {
            return Err(invalid_bundle(
                "the module name or format differs from its declaration",
            ));
        }
        let file = files
            .open_path_async(module.path.clone(), OpenMode::Read)
            .await
            .map_err(module_file_error)?;
        let maximum = declared.artifact.length.saturating_add(1);
        let (length, digest) = file
            .read_with_async(move |reader| {
                let mut digest = Sha256::new();
                let length = std::io::copy(&mut reader.take(maximum), &mut digest)?;
                Ok((length, format!("{:x}", digest.finalize())))
            })
            .await
            .map_err(module_file_error)?;
        if length != declared.artifact.length || digest != declared.artifact.sha256 {
            return Err(invalid_bundle(
                "the module length or checksum differs from its declaration",
            ));
        }
    }
    Ok(())
}

fn invalid_bundle(reason: &str) -> DeployError {
    DeployError::InvalidPlan {
        field: "worker.modules".into(),
        reason: reason.into(),
    }
}

fn module_file_error(error: impl std::fmt::Display) -> DeployError {
    DeployError::Io {
        op: "read a prepared Worker module".into(),
        message: error.to_string(),
    }
}

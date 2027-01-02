//! Configuration for the native serve command.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use foundation_ai::backends::jev_provider::{JevConfig, JevDecisionProvider};
use foundation_ai::backends::qwen_jev_provider::{QwenJevConfig, QwenJevProvider};
use foundation_ai::backends::workers_ai_decision::{WorkersAiClefConfig, WorkersAiClefProvider};
use foundation_ai::types::{BoxDecisionModel, DecisionProvider, DecisionRouter, ModelId};
use foundation_context::Ctx;
use foundation_netio::HttpClientBuilder;
use serde::Deserialize;

use crate::cli::{value, CliError};
use crate::core::model::{
    ApiModelConfig, DecisionCatalog, Device, LoadState, ModelDescriptor, ModelKind, RemoteCatalog,
};
use crate::error::{AgentRpcError, AgentRpcResult};
use crate::host::native::{NativeHostConfig, NativeSecurity};

/// The environment variable that holds the service configuration as JSON.
pub const MANIFEST_ENV: &str = "EWE_AGENT_RPC_MANIFEST";

/// The source of the service configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServeArgs {
    /// The configuration file. When absent, read [`MANIFEST_ENV`].
    pub manifest: Option<PathBuf>,
}

/// Parse the arguments that follow `serve`.
///
/// # Errors
/// Returns an error for unknown or incomplete arguments.
pub fn parse(mut args: impl Iterator<Item = String>) -> Result<ServeArgs, CliError> {
    let Some(flag) = args.next() else {
        return Ok(ServeArgs { manifest: None });
    };
    if flag != "--manifest" {
        return Err(CliError::usage());
    }
    let manifest = PathBuf::from(value(&mut args, "--manifest")?);
    if args.next().is_some() {
        return Err(CliError::usage());
    }
    Ok(ServeArgs {
        manifest: Some(manifest),
    })
}

/// The native service configuration. Select one model and one token policy.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServeManifest {
    /// The address where the agent service listens.
    pub bind: String,
    /// Optional private Unix socket for a loopback plaintext service.
    pub unix_socket: Option<PathBuf>,
    /// The address where enrollment listens, if set.
    pub bootstrap_bind: Option<String>,
    /// The public URL of the agent service, if set.
    pub public_url: Option<String>,
    /// The public URL of enrollment, if set.
    pub public_enroll_url: Option<String>,
    /// The directory that holds keys and the trust database.
    pub state_dir: PathBuf,
    /// The secret file that opens the migrated private keys.
    pub kek_file: Option<PathBuf>,
    /// The policy that controls access to the service.
    pub token_policy: TokenPolicy,
    /// Whether an accepted turn continues after a caller disconnects.
    #[serde(default)]
    pub model_disconnect_policy: crate::core::config::ModelDisconnectPolicy,
    /// Accept HTTP/1.1 from an authenticated container ingress in addition to HTTP/2.
    #[serde(default)]
    pub ingress_http1: bool,
    /// Name of the secret for a service behind authenticated ingress.
    pub ingress_token_secret: Option<String>,
    /// The model to serve.
    pub model: ServeModel,
}

/// The token and transport security policy.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenPolicy {
    /// Mutual Transport Layer Security with enrollment.
    Mtls,
    /// Mutual Transport Layer Security or a signed access token.
    SignedAccess,
    /// Plain Hypertext Transfer Protocol on a loopback address.
    LoopbackPlaintext,
    /// A bearer token on HTTP/2 behind an ingress that terminates TLS.
    IngressBearer,
}

/// The source of the model.
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ServeModel {
    /// A model that runs on this host from a GGUF model file.
    Gguf {
        /// Name that callers use.
        name: String,
        /// Path to the model file.
        path: PathBuf,
        /// The device that runs the model.
        #[serde(default)]
        device: ServeDevice,
    },
    /// A model from a remote application programming interface (API).
    Api(ApiModelConfig),
    /// A `TypeSafe` Jev decision model accessed over HTTP.
    #[serde(rename = "jev")]
    Jev {
        /// Model identifier served by the Jev endpoint.
        id: String,
        /// Optional endpoint base URL override.
        #[serde(default)]
        base_url: Option<String>,
        /// Secret name that holds the Jev API key.
        api_key_secret: String,
    },
    /// A Cloudflare Workers AI Clef decision model accessed over HTTP.
    #[serde(rename = "workers-ai-clef")]
    WorkersAiClef {
        /// Model identifier on Cloudflare Workers AI.
        id: String,
        /// Secret name that holds the Cloudflare account identifier.
        account_id_secret: String,
        /// Secret name that holds the Cloudflare API token.
        api_token_secret: String,
        /// Optional endpoint base URL override.
        #[serde(default)]
        base_url: Option<String>,
    },
    /// A Cloudflare Workers AI Clef decision model accessed through a Worker binding.
    #[serde(rename = "workers-ai-clef-binding")]
    WorkersAiClefBinding {
        /// Model identifier on Cloudflare Workers AI.
        id: String,
        /// Optional Workers AI binding name (defaults to `AI`).
        #[serde(default)]
        binding: Option<String>,
    },
    /// A Qwen Jev-compatible decision model accessed over HTTP.
    #[serde(rename = "qwen-jev")]
    QwenJev {
        /// Model identifier served by the Qwen endpoint.
        id: String,
        /// Base URL of the Qwen decision endpoint.
        base_url: String,
        /// Optional custom endpoint path.
        #[serde(default)]
        endpoint_path: Option<String>,
        /// Optional secret name that holds the bearer API key.
        #[serde(default)]
        api_key_secret: Option<String>,
    },
    /// A local Qwen decision model executed through `llama.cpp`.
    #[serde(rename = "llamacpp-decision")]
    LlamaCppDecision {
        /// Model identifier exposed to callers.
        id: String,
        /// Path to the local GGUF checkpoint file.
        path: String,
        /// Whether image assets and `box` questions are enabled.
        #[serde(default)]
        vision_enabled: Option<bool>,
    },
}

/// Decision catalog serving one configured remote decision model router.
struct SingleDecisionCatalog {
    name: String,
    model_id: ModelId,
    router: DecisionRouter,
}

impl DecisionCatalog for SingleDecisionCatalog {
    fn resolve_decision(&self, model_id: &ModelId) -> AgentRpcResult<BoxDecisionModel> {
        let requested = model_id.name();
        if self.name == requested || self.model_id.name() == requested {
            return self
                .router
                .get_model(self.model_id.clone())
                .map_err(|err| crate::core::model::decision::map_decision_error(err).into());
        }
        Err(AgentRpcError::ModelNotFound(requested.to_string()).into())
    }

    fn list_decision_models(&self) -> Vec<ModelDescriptor> {
        vec![ModelDescriptor {
            name: self.name.clone(),
            kind: ModelKind::Decision,
            device: Device::Remote,
            state: LoadState::Remote,
        }]
    }
}

fn require_secret(
    read_secret: &dyn Fn(&str) -> Option<String>,
    secret_name: &str,
    model_id: &str,
) -> AgentRpcResult<String> {
    read_secret(secret_name)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| {
            AgentRpcError::Config(format!(
                "decision model {model_id}: secret {secret_name} is not set"
            ))
            .into()
        })
}

/// The device for a local model.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServeDevice {
    /// Central processing unit (CPU).
    #[default]
    Cpu,
    /// Graphics processing unit (GPU).
    Gpu,
    /// Apple Metal.
    Metal,
}

impl ServeManifest {
    /// Read a service manifest and resolve its key and state paths.
    /// # Errors
    /// Returns a command error if the file cannot be read or parsed.
    pub fn read_file(path: &Path) -> Result<Self, CliError> {
        let read_error = |error: std::io::Error| {
            CliError(format!("read service manifest {}: {error}", path.display()))
        };
        let absolute = path.canonicalize().map_err(read_error)?;
        let input = std::fs::File::open(&absolute).map_err(read_error)?;
        let mut manifest: Self =
            serde_json::from_reader(std::io::BufReader::new(input)).map_err(|error| {
                CliError(format!(
                    "invalid service manifest {}: {error}",
                    path.display()
                ))
            })?;
        let root = absolute.parent().ok_or_else(|| {
            CliError(format!(
                "no directory for service manifest {}",
                path.display()
            ))
        })?;
        manifest.state_dir = root.join(manifest.state_dir);
        manifest.kek_file = manifest.kek_file.map(|path| root.join(path));
        Ok(manifest)
    }

    /// Build the native host configuration and resolve provider keys by name.
    ///
    /// # Errors
    /// Returns a configuration error for an unavailable backend or key.
    pub fn host_config(
        self,
        read_secret: &dyn Fn(&str) -> Option<String>,
        ctx: &Ctx,
    ) -> AgentRpcResult<NativeHostConfig> {
        if self.ingress_http1 && !matches!(self.token_policy, TokenPolicy::IngressBearer) {
            return Err(crate::error::AgentRpcError::Config(
                "ingress_http1 requires the ingress_bearer token policy".into(),
            )
            .into());
        }
        let security = match self.token_policy {
            TokenPolicy::Mtls => NativeSecurity::Mtls {
                accept_access_secrets: false,
            },
            TokenPolicy::SignedAccess => NativeSecurity::Mtls {
                accept_access_secrets: true,
            },
            TokenPolicy::LoopbackPlaintext => NativeSecurity::InsecurePlaintext,
            TokenPolicy::IngressBearer => {
                let name = self.ingress_token_secret.as_deref().ok_or_else(|| {
                    crate::error::AgentRpcError::Config(
                        "ingress_bearer requires ingress_token_secret".into(),
                    )
                })?;
                let value = read_secret(name)
                    .filter(|value| {
                        !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_graphic())
                    })
                    .ok_or_else(|| {
                        crate::error::AgentRpcError::Config(
                            "ingress bearer token must contain visible ASCII".into(),
                        )
                    })?;
                NativeSecurity::IngressBearer {
                    token: foundation_auth::Secret::new(value),
                }
            }
        };
        let mut config = NativeHostConfig {
            bind: self.bind,
            unix_socket: self.unix_socket,
            bootstrap_bind: self.bootstrap_bind,
            state_dir: self.state_dir,
            kek: self
                .kek_file
                .map(|path| crate::keys::KekConfig::SecretFile { path }),
            security,
            ingress_http1: self.ingress_http1,
            public_url: self.public_url,
            public_enroll_url: self.public_enroll_url,
            turns: crate::core::config::TurnLimits::default()
                .with_model_disconnect_policy(self.model_disconnect_policy),
            ..NativeHostConfig::default()
        };
        apply_serve_model(self.model, &mut config, read_secret, ctx)?;
        Ok(config)
    }
}

fn single_decision_catalog(id: String, router: DecisionRouter) -> Arc<dyn DecisionCatalog> {
    Arc::new(SingleDecisionCatalog {
        model_id: ModelId::from(id.as_str()),
        name: id,
        router,
    })
}

fn apply_serve_model(
    model: ServeModel,
    config: &mut NativeHostConfig,
    read_secret: &dyn Fn(&str) -> Option<String>,
    ctx: &Ctx,
) -> AgentRpcResult<()> {
    match model {
        ServeModel::Api(model) => {
            let http = HttpClientBuilder::new().build();
            let remote = Arc::new(RemoteCatalog::from_config(
                &[model],
                &|reference| read_secret(reference.binding()),
                &http,
                ctx,
            )?);
            if !remote.list_decision_models().is_empty() {
                config.decision_catalog = Some(Arc::clone(&remote) as Arc<dyn DecisionCatalog>);
            }
            config.catalog = Some(remote);
        }
        #[cfg(feature = "gguf")]
        ServeModel::Gguf { name, path, device } => {
            use crate::model::{GgufDevice, ModelSource};

            let device = match device {
                ServeDevice::Cpu => GgufDevice::Cpu,
                ServeDevice::Gpu => GgufDevice::Gpu,
                ServeDevice::Metal => GgufDevice::Metal,
            };
            config.models.push(ModelSource::gguf_on(name, path, device));
        }
        #[cfg(not(feature = "gguf"))]
        ServeModel::Gguf { .. } => {
            return Err(AgentRpcError::Config(
                "a GGUF model requires the gguf build feature".to_string(),
            )
            .into());
        }
        decision_model => {
            config.decision_catalog =
                Some(build_decision_catalog(decision_model, read_secret, ctx)?);
        }
    }
    Ok(())
}

fn build_jev_catalog(
    id: String,
    base_url: Option<String>,
    api_key_secret: &str,
    read_secret: &dyn Fn(&str) -> Option<String>,
    ctx: &Ctx,
) -> AgentRpcResult<Arc<dyn DecisionCatalog>> {
    let api_key = require_secret(read_secret, api_key_secret, &id)?;
    let mut jev_config = JevConfig::new()
        .with_api_key(api_key)
        .with_models(vec![id.clone()]);
    if let Some(url) = base_url {
        jev_config = jev_config.with_base_url(url);
    }
    let provider = JevDecisionProvider::new(ctx.clone())
        .create(Some(jev_config))
        .map_err(|err| AgentRpcError::Config(format!("decision model {id}: {err}")))?;
    let mut router = DecisionRouter::new();
    router.register(provider);
    Ok(single_decision_catalog(id, router))
}

fn build_clef_catalog(
    id: String,
    account_id_secret: &str,
    api_token_secret: &str,
    base_url: Option<String>,
    read_secret: &dyn Fn(&str) -> Option<String>,
    ctx: &Ctx,
) -> AgentRpcResult<Arc<dyn DecisionCatalog>> {
    if account_id_secret == api_token_secret {
        return Err(AgentRpcError::Config(format!(
            "decision model {id}: account_id_secret and api_token_secret must be distinct"
        ))
        .into());
    }
    let account_id = require_secret(read_secret, account_id_secret, &id)?;
    let api_token = require_secret(read_secret, api_token_secret, &id)?;
    let mut clef_config = WorkersAiClefConfig::new()
        .with_account_id(account_id)
        .with_api_token(api_token)
        .with_models(vec![id.clone()]);
    if let Some(url) = base_url {
        clef_config = clef_config.with_base_url(url);
    }
    let provider = WorkersAiClefProvider::new(ctx.clone())
        .create(Some(clef_config))
        .map_err(|err| AgentRpcError::Config(format!("decision model {id}: {err}")))?;
    let mut router = DecisionRouter::new();
    router.register(provider);
    Ok(single_decision_catalog(id, router))
}

fn build_qwen_jev_catalog(
    id: String,
    base_url: String,
    endpoint_path: Option<String>,
    api_key_secret: Option<&str>,
    read_secret: &dyn Fn(&str) -> Option<String>,
    ctx: &Ctx,
) -> AgentRpcResult<Arc<dyn DecisionCatalog>> {
    let mut qwen_config = QwenJevConfig::new()
        .with_base_url(base_url)
        .with_models(vec![id.clone()]);
    if let Some(path) = endpoint_path {
        qwen_config = qwen_config.with_endpoint_path(path);
    }
    if let Some(secret_name) = api_key_secret {
        let api_key = require_secret(read_secret, secret_name, &id)?;
        qwen_config = qwen_config.with_api_key(api_key);
    }
    let provider = QwenJevProvider::new(ctx.clone())
        .create(Some(qwen_config))
        .map_err(|err| AgentRpcError::Config(format!("decision model {id}: {err}")))?;
    let mut router = DecisionRouter::new();
    router.register(provider);
    Ok(single_decision_catalog(id, router))
}

fn build_decision_catalog(
    model: ServeModel,
    read_secret: &dyn Fn(&str) -> Option<String>,
    ctx: &Ctx,
) -> AgentRpcResult<Arc<dyn DecisionCatalog>> {
    match model {
        ServeModel::Jev {
            id,
            base_url,
            api_key_secret,
        } => build_jev_catalog(id, base_url, &api_key_secret, read_secret, ctx),
        ServeModel::WorkersAiClef {
            id,
            account_id_secret,
            api_token_secret,
            base_url,
        } => build_clef_catalog(
            id,
            &account_id_secret,
            &api_token_secret,
            base_url,
            read_secret,
            ctx,
        ),
        ServeModel::WorkersAiClefBinding { id, binding } => {
            if id.trim().is_empty() {
                return Err(AgentRpcError::Config(
                    "workers-ai-clef-binding requires a non-blank model id".to_string(),
                )
                .into());
            }
            if binding
                .as_deref()
                .is_some_and(|name| name.trim().is_empty())
            {
                return Err(AgentRpcError::Config(
                    "workers-ai-clef-binding requires a non-blank binding name".to_string(),
                )
                .into());
            }
            Err(AgentRpcError::Config(
                "workers-ai-clef-binding requires the Cloudflare Worker host runtime; use workers-ai-clef on native hosts".to_string(),
            )
            .into())
        }
        ServeModel::QwenJev {
            id,
            base_url,
            endpoint_path,
            api_key_secret,
        } => build_qwen_jev_catalog(
            id,
            base_url,
            endpoint_path,
            api_key_secret.as_deref(),
            read_secret,
            ctx,
        ),
        #[cfg(feature = "gguf")]
        ServeModel::LlamaCppDecision {
            id,
            path,
            vision_enabled,
        } => {
            use foundation_ai::backends::llamacpp::{LlamaBackendConfig, LlamaBackendKind};
            use foundation_ai::backends::llamacpp_decision::{
                LlamaCppDecisionConfig, LlamaCppDecisionProvider, LlamaCppEngineExecutor,
            };

            let executor = LlamaCppEngineExecutor::new(
                id.clone(),
                PathBuf::from(&path),
                LlamaBackendKind::LLamaCPU,
                LlamaBackendConfig::default(),
                ctx.clone(),
            )
            .map_err(|err| AgentRpcError::Config(format!("decision model {id}: {err}")))?;
            let mut config = LlamaCppDecisionConfig::new()
                .with_model_id(id.clone())
                .with_model_path(path);
            if let Some(vision_enabled) = vision_enabled {
                config.vision_enabled = vision_enabled;
            }
            let provider = LlamaCppDecisionProvider::with_executor(config, Arc::new(executor))
                .create(None)
                .map_err(|err| AgentRpcError::Config(format!("decision model {id}: {err}")))?;
            Ok(Arc::new(crate::host::native::LocalDecisionCatalog::new(
                vec![(id, Device::Cpu, provider)],
            )))
        }
        #[cfg(not(feature = "gguf"))]
        ServeModel::LlamaCppDecision { .. } => Err(AgentRpcError::Config(
            "a llamacpp-decision model requires the gguf build feature".to_string(),
        )
        .into()),
        ServeModel::Api(_) | ServeModel::Gguf { .. } => unreachable!(),
    }
}

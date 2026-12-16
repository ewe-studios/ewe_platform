//! Configuration for the native serve command.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_netio::HttpClientBuilder;
use serde::Deserialize;

use crate::cli::{value, CliError};
use crate::core::model::{ApiModelConfig, RemoteCatalog};
use crate::error::AgentRpcResult;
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
        match self.model {
            ServeModel::Api(model) => {
                let http = HttpClientBuilder::new().build();
                config.catalog = Some(Arc::new(RemoteCatalog::from_config(
                    &[model],
                    &|reference| read_secret(reference.binding()),
                    &http,
                    ctx,
                )?));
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
                return Err(crate::error::AgentRpcError::Config(
                    "a GGUF model requires the gguf build feature".to_string(),
                )
                .into());
            }
        }
        Ok(config)
    }
}

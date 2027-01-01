//! Bind an agent service manifest to the selected release and its credential policy.

#[cfg(feature = "artifacts")]
use foundation_core::secret_ref::SecretRef;
use serde::{Deserialize, Serialize};
#[cfg(feature = "artifacts")]
use std::net::SocketAddr;

use crate::shared::{
    error::{SandboxError, SandboxResult},
    guest_deploy::WorkloadPreset,
};
use foundation_sandbox_release::preset::{PresetArtifacts, PresetEntry};

/// Relative member name of the service manifest supplied by a client.
pub const MANIFEST_NAME: &str = "agent-serve.json";
/// Executable present in the preset's verified release assets.
pub const EXECUTABLE: &str = "/usr/local/bin/ai_agentrpc";

/// Verified metadata for the manifest and its declared credential destinations.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PresetStartup {
    /// The exact authored manifest's SHA-256.
    pub sha256: String,
    /// Service port declared inside the guest.
    pub port: u16,
    /// A declared API provider and optional exact endpoint override.
    pub model: Option<ModelSecretScope>,
    /// Additional credential references required by multi-secret decision providers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_model_secrets: Vec<String>,
    /// A reference for the bearer required by the guest service.
    pub ingress_secret: Option<String>,
}

/// Destination of a model credential, as declared by the application manifest.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ModelSecretScope {
    /// The model provider that receives the credential.
    pub provider: String,
    /// The requested provider destination, when specified.
    pub base_url: Option<String>,
    /// Name authorized by the execution project.
    pub reference: String,
}

#[cfg(feature = "artifacts")]
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct ManifestDeclaration {
    bind: SocketAddr,
    #[serde(default)]
    unix_socket: Option<String>,
    #[serde(default)]
    bootstrap_bind: Option<String>,
    #[serde(default)]
    public_url: Option<String>,
    #[serde(default)]
    public_enroll_url: Option<String>,
    #[serde(default)]
    state_dir: Option<String>,
    #[serde(default)]
    kek_file: Option<String>,
    token_policy: String,
    #[serde(default)]
    model_disconnect_policy: Option<String>,
    #[serde(default)]
    ingress_http1: Option<bool>,
    ingress_token_secret: Option<String>,
    model: ModelDeclaration,
}

#[cfg(feature = "artifacts")]
#[derive(Deserialize)]
#[serde(untagged)]
enum SecretBindingInput {
    Typed(SecretRef),
    Name(String),
}

#[cfg(feature = "artifacts")]
fn validate_secret_name(name: String, field: &str) -> SandboxResult<String> {
    if name.is_empty() || name.trim() != name || name.bytes().any(|byte| byte.is_ascii_control()) {
        return Err(invalid(&format!(
            "declare a valid {field} secret reference"
        )));
    }
    Ok(name)
}

#[cfg(feature = "artifacts")]
impl SecretBindingInput {
    fn into_decision_name(self, field: &str) -> SandboxResult<String> {
        match self {
            Self::Name(name) => validate_secret_name(name, field),
            Self::Typed(_) => Err(invalid(&format!(
                "declare {field} as a plain secret name string"
            ))),
        }
    }
}

#[cfg(feature = "artifacts")]
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelDeclaration {
    kind: String,
    name: Option<String>,
    provider: Option<String>,
    model_id: Option<String>,
    account_id: Option<String>,
    device: Option<String>,
    id: Option<String>,
    base_url: Option<String>,
    api_key_secret: Option<SecretBindingInput>,
    account_id_secret: Option<String>,
    api_token_secret: Option<String>,
    binding: Option<String>,
    endpoint_path: Option<String>,
    path: Option<String>,
    vision_enabled: Option<bool>,
}

#[cfg(feature = "artifacts")]
fn require_non_blank(value: Option<String>, reason: &str) -> SandboxResult<String> {
    value
        .filter(|item| !item.trim().is_empty())
        .ok_or_else(|| invalid(reason))
}

#[cfg(feature = "artifacts")]
fn reject_unexpected_fields(present: bool, kind: &str) -> SandboxResult<()> {
    if present {
        return Err(invalid(&format!(
            "{kind} model declaration contains unsupported fields"
        )));
    }
    Ok(())
}

/// Return the file that the trusted recipe accepts from the client.
#[must_use]
pub fn project_member(entry: &PresetEntry) -> &str {
    entry
        .program
        .as_ref()
        .map_or(MANIFEST_NAME, |program| &program.file)
}

#[cfg(feature = "artifacts")]
impl ModelDeclaration {
    fn has_chat_fields(&self) -> bool {
        self.name.is_some()
            || self.provider.is_some()
            || self.model_id.is_some()
            || self.account_id.is_some()
            || self.device.is_some()
    }
}

#[cfg(feature = "artifacts")]
fn validate_decision_model(
    model: ModelDeclaration,
) -> SandboxResult<(Option<ModelSecretScope>, Vec<String>)> {
    match model.kind.as_str() {
        "jev" => validate_jev_model(model),
        "workers-ai-clef" => validate_clef_http_model(model),
        "workers-ai-clef-binding" => validate_clef_binding_model(model),
        "qwen-jev" => validate_qwen_jev_model(model),
        "llamacpp-decision" => validate_llamacpp_decision_model(model),
        _ => Err(invalid(
            "the service manifest has an unsupported model declaration",
        )),
    }
}

#[cfg(feature = "artifacts")]
fn validate_jev_model(
    model: ModelDeclaration,
) -> SandboxResult<(Option<ModelSecretScope>, Vec<String>)> {
    reject_unexpected_fields(
        model.has_chat_fields()
            || model.account_id_secret.is_some()
            || model.api_token_secret.is_some()
            || model.binding.is_some()
            || model.endpoint_path.is_some()
            || model.path.is_some()
            || model.vision_enabled.is_some(),
        "jev",
    )?;
    let _ = require_non_blank(model.id, "declare the jev decision model id")?;
    let reference = model
        .api_key_secret
        .ok_or_else(|| invalid("declare the jev api_key_secret reference"))?
        .into_decision_name("api_key_secret")?;
    Ok((
        Some(ModelSecretScope {
            provider: "jev".into(),
            base_url: model.base_url,
            reference,
        }),
        Vec::new(),
    ))
}

#[cfg(feature = "artifacts")]
fn validate_clef_http_model(
    model: ModelDeclaration,
) -> SandboxResult<(Option<ModelSecretScope>, Vec<String>)> {
    reject_unexpected_fields(
        model.has_chat_fields()
            || model.api_key_secret.is_some()
            || model.binding.is_some()
            || model.endpoint_path.is_some()
            || model.path.is_some()
            || model.vision_enabled.is_some(),
        "workers-ai-clef",
    )?;
    let _ = require_non_blank(model.id, "declare the workers-ai-clef decision model id")?;
    let account_ref = validate_secret_name(
        model
            .account_id_secret
            .ok_or_else(|| invalid("declare the workers-ai-clef account_id_secret reference"))?,
        "account_id_secret",
    )?;
    let token_ref = validate_secret_name(
        model
            .api_token_secret
            .ok_or_else(|| invalid("declare the workers-ai-clef api_token_secret reference"))?,
        "api_token_secret",
    )?;
    if account_ref == token_ref {
        return Err(invalid(
            "workers-ai-clef account_id_secret and api_token_secret must be distinct",
        ));
    }
    Ok((
        Some(ModelSecretScope {
            provider: "workers-ai-clef".into(),
            base_url: model.base_url,
            reference: token_ref,
        }),
        vec![account_ref],
    ))
}

#[cfg(feature = "artifacts")]
fn validate_clef_binding_model(
    model: ModelDeclaration,
) -> SandboxResult<(Option<ModelSecretScope>, Vec<String>)> {
    reject_unexpected_fields(
        model.has_chat_fields()
            || model.base_url.is_some()
            || model.api_key_secret.is_some()
            || model.account_id_secret.is_some()
            || model.api_token_secret.is_some()
            || model.endpoint_path.is_some()
            || model.path.is_some()
            || model.vision_enabled.is_some(),
        "workers-ai-clef-binding",
    )?;
    let _ = require_non_blank(
        model.id,
        "declare the workers-ai-clef-binding decision model id",
    )?;
    if model
        .binding
        .as_deref()
        .is_some_and(|name| name.trim().is_empty())
    {
        return Err(invalid("declare a non-blank Workers AI binding name"));
    }
    Ok((None, Vec::new()))
}

#[cfg(feature = "artifacts")]
fn validate_qwen_jev_model(
    model: ModelDeclaration,
) -> SandboxResult<(Option<ModelSecretScope>, Vec<String>)> {
    reject_unexpected_fields(
        model.has_chat_fields()
            || model.account_id_secret.is_some()
            || model.api_token_secret.is_some()
            || model.binding.is_some()
            || model.path.is_some()
            || model.vision_enabled.is_some(),
        "qwen-jev",
    )?;
    let _ = require_non_blank(model.id, "declare the qwen-jev decision model id")?;
    let base_url = require_non_blank(model.base_url, "declare the qwen-jev base_url")?;
    if model
        .endpoint_path
        .as_deref()
        .is_some_and(|path| path.trim().is_empty())
    {
        return Err(invalid("declare a non-blank qwen-jev endpoint_path"));
    }
    let scope = match model.api_key_secret {
        Some(secret) => Some(ModelSecretScope {
            provider: "qwen-jev".into(),
            base_url: Some(base_url),
            reference: secret.into_decision_name("api_key_secret")?,
        }),
        None => None,
    };
    Ok((scope, Vec::new()))
}

#[cfg(feature = "artifacts")]
fn validate_llamacpp_decision_model(
    model: ModelDeclaration,
) -> SandboxResult<(Option<ModelSecretScope>, Vec<String>)> {
    reject_unexpected_fields(
        model.has_chat_fields()
            || model.base_url.is_some()
            || model.api_key_secret.is_some()
            || model.account_id_secret.is_some()
            || model.api_token_secret.is_some()
            || model.binding.is_some()
            || model.endpoint_path.is_some(),
        "llamacpp-decision",
    )?;
    let _ = require_non_blank(model.id, "declare the llamacpp-decision model id")?;
    let _ = require_non_blank(model.path, "declare the llamacpp-decision model path")?;
    let _ = model.vision_enabled;
    Ok((None, Vec::new()))
}

impl PresetStartup {
    /// Bind the selected program and the project file to the upload.
    /// # Errors
    /// Returns an error when the agent manifest cannot start the service.
    #[cfg(feature = "artifacts")]
    pub fn for_entry(entry: &PresetEntry, bytes: &[u8]) -> SandboxResult<Self> {
        use sha2::{Digest, Sha256};
        match &entry.program {
            Some(program) => Ok(Self {
                sha256: format!("{:x}", Sha256::digest(bytes)),
                port: program.port,
                model: None,
                extra_model_secrets: Vec::new(),
                ingress_secret: None,
            }),
            None => Self::read(bytes),
        }
    }

    /// Read only the fields that determine preset admission and separate secret scope.
    /// # Errors
    /// Returns an error for invalid or incomplete service declarations.
    #[cfg(feature = "artifacts")]
    pub fn read(bytes: &[u8]) -> SandboxResult<Self> {
        use sha2::{Digest, Sha256};
        let parsed: ManifestDeclaration = serde_json::from_slice(bytes)
            .map_err(|_| invalid("the service manifest has invalid startup settings"))?;
        if parsed.bind.port() == 0
            || !matches!(
                parsed.token_policy.as_str(),
                "ingress_bearer" | "loopback_plaintext"
            )
            || (parsed.token_policy == "ingress_bearer") != parsed.ingress_token_secret.is_some()
        {
            return Err(invalid(
                "the service manifest needs an explicit port and valid ingress policy",
            ));
        }
        let (model, extra_model_secrets) = match parsed.model.kind.as_str() {
            "api" => {
                reject_unexpected_fields(
                    parsed.model.device.is_some()
                        || parsed.model.id.is_some()
                        || parsed.model.account_id_secret.is_some()
                        || parsed.model.api_token_secret.is_some()
                        || parsed.model.binding.is_some()
                        || parsed.model.endpoint_path.is_some()
                        || parsed.model.path.is_some()
                        || parsed.model.vision_enabled.is_some(),
                    "api",
                )?;
                let reference = match parsed.model.api_key_secret {
                    Some(SecretBindingInput::Typed(secret)) => secret.binding().to_owned(),
                    _ => return Err(invalid("declare the model secret reference")),
                };
                let scope = ModelSecretScope {
                    provider: parsed
                        .model
                        .provider
                        .ok_or_else(|| invalid("declare the model API provider"))?,
                    base_url: parsed.model.base_url,
                    reference,
                };
                (Some(scope), Vec::new())
            }
            "gguf" => {
                reject_unexpected_fields(
                    parsed.model.provider.is_some()
                        || parsed.model.model_id.is_some()
                        || parsed.model.account_id.is_some()
                        || parsed.model.id.is_some()
                        || parsed.model.base_url.is_some()
                        || parsed.model.api_key_secret.is_some()
                        || parsed.model.account_id_secret.is_some()
                        || parsed.model.api_token_secret.is_some()
                        || parsed.model.binding.is_some()
                        || parsed.model.endpoint_path.is_some()
                        || parsed.model.vision_enabled.is_some(),
                    "gguf",
                )?;
                (None, Vec::new())
            }
            _ => validate_decision_model(parsed.model)?,
        };
        if model
            .as_ref()
            .is_some_and(|item| parsed.ingress_token_secret.as_ref() == Some(&item.reference))
            || extra_model_secrets
                .iter()
                .any(|item| parsed.ingress_token_secret.as_ref() == Some(item))
        {
            return Err(invalid("use separate model and service access references"));
        }
        Ok(Self {
            sha256: format!("{:x}", Sha256::digest(bytes)),
            port: parsed.bind.port(),
            model,
            extra_model_secrets,
            ingress_secret: parsed.ingress_token_secret,
        })
    }
}

impl WorkloadPreset {
    /// Return the argument vector from the selected release.
    #[must_use]
    pub fn command(&self) -> Vec<&str> {
        self.entry.program.as_ref().map_or_else(
            || vec![EXECUTABLE, "serve", "--manifest", MANIFEST_NAME],
            |program| program.command.iter().map(String::as_str).collect(),
        )
    }

    /// Render the same standard program recipe for both native preset selectors.
    /// # Errors
    /// Returns an error for a target without a native program image.
    pub fn native_recipe(&self) -> SandboxResult<String> {
        let base = match &self.entry.artifacts {
            PresetArtifacts::Docker { image } => format!("oci:{}", image.location),
            PresetArtifacts::Firecracker { .. } | PresetArtifacts::Libkrun { .. } => {
                format!("image:{}", self.entry.base)
            }
            PresetArtifacts::CloudflareWorker { .. }
            | PresetArtifacts::CloudflareContainer { .. } => {
                return Err(invalid("select the Cloudflare project deployment recipe"));
            }
        };
        let command = serde_json::to_string(&self.command())
            .map_err(|_| invalid("cannot encode the preset command"))?;
        Ok(format!(
            "FROM {base}\nEXPOSE {}\nCMD {command}\n",
            self.startup.port
        ))
    }
}

fn invalid(reason: &str) -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::InvalidSpec {
        field: "preset startup".into(),
        reason: reason.into(),
    }
    .into()
}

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
struct ManifestDeclaration {
    bind: SocketAddr,
    token_policy: String,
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
impl SecretBindingInput {
    fn into_decision_reference(self, field: &str) -> SandboxResult<String> {
        match self {
            Self::Typed(secret) => Ok(secret.binding().to_owned()),
            Self::Name(name) => {
                if name.is_empty()
                    || name.trim() != name
                    || name.bytes().any(|byte| byte.is_ascii_control())
                {
                    return Err(invalid(&format!(
                        "declare a valid {field} secret reference"
                    )));
                }
                Ok(name)
            }
        }
    }
}

#[cfg(feature = "artifacts")]
#[derive(Deserialize)]
struct ModelDeclaration {
    kind: String,
    provider: Option<String>,
    id: Option<String>,
    base_url: Option<String>,
    api_key_secret: Option<SecretBindingInput>,
    account_id_secret: Option<SecretBindingInput>,
    api_token_secret: Option<SecretBindingInput>,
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

/// Return the file that the trusted recipe accepts from the client.
#[must_use]
pub fn project_member(entry: &PresetEntry) -> &str {
    entry
        .program
        .as_ref()
        .map_or(MANIFEST_NAME, |program| &program.file)
}

#[cfg(feature = "artifacts")]
fn validate_decision_model(
    model: ModelDeclaration,
) -> SandboxResult<(Option<ModelSecretScope>, Vec<String>)> {
    let mut extra_model_secrets = Vec::new();
    let scope = match model.kind.as_str() {
        "jev" => {
            let _ = require_non_blank(model.id, "declare the jev decision model id")?;
            let reference = model
                .api_key_secret
                .ok_or_else(|| invalid("declare the jev api_key_secret reference"))?
                .into_decision_reference("api_key_secret")?;
            Some(ModelSecretScope {
                provider: "jev".into(),
                base_url: model.base_url,
                reference,
            })
        }
        "workers-ai-clef" => {
            let _ = require_non_blank(model.id, "declare the workers-ai-clef decision model id")?;
            let account_ref = model
                .account_id_secret
                .ok_or_else(|| invalid("declare the workers-ai-clef account_id_secret reference"))?
                .into_decision_reference("account_id_secret")?;
            let token_ref = model
                .api_token_secret
                .ok_or_else(|| invalid("declare the workers-ai-clef api_token_secret reference"))?
                .into_decision_reference("api_token_secret")?;
            extra_model_secrets.push(account_ref);
            Some(ModelSecretScope {
                provider: "workers-ai-clef".into(),
                base_url: model.base_url,
                reference: token_ref,
            })
        }
        "workers-ai-clef-binding" => {
            let _ = require_non_blank(
                model.id,
                "declare the workers-ai-clef-binding decision model id",
            )?;
            if model.api_key_secret.is_some() {
                return Err(invalid(
                    "workers-ai-clef-binding does not use api_key_secret",
                ));
            }
            if model
                .binding
                .as_deref()
                .is_some_and(|name| name.trim().is_empty())
            {
                return Err(invalid("declare a non-blank Workers AI binding name"));
            }
            None
        }
        "qwen-jev" => {
            let _ = require_non_blank(model.id, "declare the qwen-jev decision model id")?;
            let base_url = require_non_blank(model.base_url, "declare the qwen-jev base_url")?;
            if model
                .endpoint_path
                .as_deref()
                .is_some_and(|path| path.trim().is_empty())
            {
                return Err(invalid("declare a non-blank qwen-jev endpoint_path"));
            }
            match model.api_key_secret {
                Some(secret) => Some(ModelSecretScope {
                    provider: "qwen-jev".into(),
                    base_url: Some(base_url),
                    reference: secret.into_decision_reference("api_key_secret")?,
                }),
                None => None,
            }
        }
        "llamacpp-decision" => {
            let _ = require_non_blank(model.id, "declare the llamacpp-decision model id")?;
            let _ = require_non_blank(model.path, "declare the llamacpp-decision model path")?;
            let _ = model.vision_enabled;
            if model.api_key_secret.is_some() {
                return Err(invalid("llamacpp-decision does not use api_key_secret"));
            }
            None
        }
        _ => {
            return Err(invalid(
                "the service manifest has an unsupported model declaration",
            ));
        }
    };
    Ok((scope, extra_model_secrets))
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
            "gguf" if parsed.model.api_key_secret.is_none() => (None, Vec::new()),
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

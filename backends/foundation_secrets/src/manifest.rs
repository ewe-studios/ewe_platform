//! Secret-free YAML Ain't Markup Language (YAML) and Tom's Obvious, Minimal
//! Language (TOML) manifest parsing and fail-closed in-memory environment injection.
//!
//! Every manifest maps environment variable names to `scope/name` vault
//! references and declares a mandatory target [`VaultName`] either at the root
//! or inside each environment section. Shared mappings resolve from the
//! selected environment's vault so production runs never read a development
//! vault. Resolution fetches all mapped secrets into zeroizing memory and never
//! writes `.env` files to disk.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::json;
use tracing::instrument;
use zeroize::Zeroizing;

use crate::access::TokenPolicyStore;
use crate::audit_stream::SecretAuditStream;
use crate::error::SecretsError;
use crate::vault::{SecretName, SecretScope, SecretVault, SecretVaultStore, VaultName};

/// Supported file formats for secret-free manifests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManifestFormat {
    /// YAML Ain't Markup Language (YAML) manifest format.
    Yaml,
    /// Tom's Obvious, Minimal Language (TOML) manifest format.
    Toml,
}

impl ManifestFormat {
    /// Select a manifest format from a file extension.
    ///
    /// Accepts `"yaml"`, `"yml"`, or `"toml"` in any letter case, with or
    /// without a leading dot.
    ///
    /// # Errors
    /// Returns [`SecretsError::Manifest`] when the extension is unsupported.
    pub fn from_extension(ext: &str) -> Result<Self, SecretsError> {
        let normalized = ext.trim().trim_start_matches('.').to_ascii_lowercase();
        match normalized.as_str() {
            "yaml" | "yml" => Ok(Self::Yaml),
            "toml" => Ok(Self::Toml),
            _ => Err(SecretsError::Manifest(format!(
                "unsupported manifest extension {ext:?}"
            ))),
        }
    }
}

/// Reference to one vault entry formatted as `"<scope>/<name>"`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SecretRefPath {
    /// Target vault scope.
    pub scope: SecretScope,
    /// Target secret name inside the scope.
    pub name: SecretName,
}

impl SecretRefPath {
    /// Parse a `"<scope>/<name>"` manifest reference.
    ///
    /// # Errors
    /// Returns [`SecretsError::Manifest`] or [`SecretsError::InvalidIdentifier`]
    /// when the text does not contain exactly one `/` separating a valid scope
    /// and secret name.
    pub fn parse(raw: &str) -> Result<Self, SecretsError> {
        let trimmed = raw.trim();
        let Some((scope_part, name_part)) = trimmed.split_once('/') else {
            return Err(SecretsError::Manifest(format!(
                "secret reference {raw:?} must use 'scope/name' format"
            )));
        };
        if name_part.contains('/') {
            return Err(SecretsError::Manifest(format!(
                "secret reference {raw:?} must contain exactly one '/'"
            )));
        }
        Ok(Self {
            scope: SecretScope::new(scope_part)?,
            name: SecretName::new(name_part)?,
        })
    }
}

impl core::fmt::Display for SecretRefPath {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}/{}", self.scope, self.name)
    }
}

/// One environment section inside a [`SecretManifest`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EnvironmentManifest {
    /// Optional vault name overriding the manifest's top-level default vault.
    pub vault: Option<VaultName>,
    /// Variable mappings overriding `shared` entries for this environment.
    pub mappings: BTreeMap<String, SecretRefPath>,
}

/// Secret-free manifest declaring shared and per-environment variable mappings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SecretManifest {
    /// Optional top-level default vault name used when an environment omits `vault`.
    pub default_vault: Option<VaultName>,
    /// Mappings applied to every environment unless overridden.
    pub shared: BTreeMap<String, SecretRefPath>,
    /// Per-environment sections with optional vault overrides and variable mappings.
    pub environments: BTreeMap<String, EnvironmentManifest>,
}

/// Resolved target vault and merged variable mappings for one environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedManifestPlan {
    /// Validated target vault selected for this environment.
    pub vault: VaultName,
    /// Normalized environment name requested by the caller.
    pub env_name: String,
    /// Merged variable mappings with environment entries overriding `shared`.
    pub mappings: BTreeMap<String, SecretRefPath>,
}

fn validate_env_var_name(name: &str) -> Result<(), SecretsError> {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return Err(SecretsError::Manifest(
            "environment variable name must not be empty".to_string(),
        ));
    };
    let valid_first = first.is_ascii_alphabetic() || first == '_';
    let valid_rest = chars.all(|c| c.is_ascii_alphanumeric() || c == '_');
    if !valid_first || !valid_rest {
        return Err(SecretsError::Manifest(format!(
            "invalid environment variable name {name:?}"
        )));
    }
    Ok(())
}

fn parse_yaml_shared_section(
    value: &serde_yaml_ng::Value,
) -> Result<BTreeMap<String, SecretRefPath>, SecretsError> {
    let Some(mapping) = value.as_mapping() else {
        return Err(SecretsError::Manifest(
            "manifest section \"shared\" must be a YAML mapping".to_string(),
        ));
    };
    let mut entries = BTreeMap::new();
    for (key, val) in mapping {
        let Some(var_name) = key.as_str() else {
            return Err(SecretsError::Manifest(
                "manifest section \"shared\" contains a non-string variable name".to_string(),
            ));
        };
        if var_name == "vault" {
            return Err(SecretsError::Manifest(
                "manifest section \"shared\" must not declare \"vault\"; declare \"vault\" at top level or per environment".to_string(),
            ));
        }
        validate_env_var_name(var_name)?;
        let Some(ref_text) = val.as_str() else {
            return Err(SecretsError::Manifest(format!(
                "manifest variable {var_name:?} in \"shared\" must map to a 'scope/name' string"
            )));
        };
        let path = SecretRefPath::parse(ref_text)?;
        entries.insert(var_name.to_string(), path);
    }
    Ok(entries)
}

fn parse_yaml_env_section(
    section_name: &str,
    value: &serde_yaml_ng::Value,
) -> Result<EnvironmentManifest, SecretsError> {
    let Some(mapping) = value.as_mapping() else {
        return Err(SecretsError::Manifest(format!(
            "manifest section {section_name:?} must be a YAML mapping"
        )));
    };
    let mut section = EnvironmentManifest::default();
    for (key, val) in mapping {
        let Some(field_name) = key.as_str() else {
            return Err(SecretsError::Manifest(format!(
                "manifest section {section_name:?} contains a non-string key"
            )));
        };
        if field_name == "vault" {
            let Some(vault_raw) = val.as_str() else {
                return Err(SecretsError::InvalidVaultName(format!(
                    "manifest section {section_name:?} field 'vault' must be a string"
                )));
            };
            section.vault = Some(VaultName::new(vault_raw.trim())?);
            continue;
        }
        validate_env_var_name(field_name)?;
        let Some(ref_text) = val.as_str() else {
            return Err(SecretsError::Manifest(format!(
                "manifest variable {field_name:?} in {section_name:?} must map to a 'scope/name' string"
            )));
        };
        let path = SecretRefPath::parse(ref_text)?;
        section.mappings.insert(field_name.to_string(), path);
    }
    Ok(section)
}

fn parse_toml_shared_section(
    value: &toml::Value,
) -> Result<BTreeMap<String, SecretRefPath>, SecretsError> {
    let Some(table) = value.as_table() else {
        return Err(SecretsError::Manifest(
            "manifest section \"shared\" must be a TOML table".to_string(),
        ));
    };
    let mut entries = BTreeMap::new();
    for (var_name, val) in table {
        if var_name == "vault" {
            return Err(SecretsError::Manifest(
                "manifest section \"shared\" must not declare \"vault\"; declare \"vault\" at top level or per environment".to_string(),
            ));
        }
        validate_env_var_name(var_name)?;
        let Some(ref_text) = val.as_str() else {
            return Err(SecretsError::Manifest(format!(
                "manifest variable {var_name:?} in \"shared\" must map to a 'scope/name' string"
            )));
        };
        let path = SecretRefPath::parse(ref_text)?;
        entries.insert(var_name.clone(), path);
    }
    Ok(entries)
}

fn parse_toml_env_section(
    section_name: &str,
    value: &toml::Value,
) -> Result<EnvironmentManifest, SecretsError> {
    let Some(table) = value.as_table() else {
        return Err(SecretsError::Manifest(format!(
            "manifest section {section_name:?} must be a TOML table"
        )));
    };
    let mut section = EnvironmentManifest::default();
    for (field_name, val) in table {
        if field_name == "vault" {
            let Some(vault_raw) = val.as_str() else {
                return Err(SecretsError::InvalidVaultName(format!(
                    "manifest section {section_name:?} field 'vault' must be a string"
                )));
            };
            section.vault = Some(VaultName::new(vault_raw.trim())?);
            continue;
        }
        validate_env_var_name(field_name)?;
        let Some(ref_text) = val.as_str() else {
            return Err(SecretsError::Manifest(format!(
                "manifest variable {field_name:?} in {section_name:?} must map to a 'scope/name' string"
            )));
        };
        let path = SecretRefPath::parse(ref_text)?;
        section.mappings.insert(field_name.clone(), path);
    }
    Ok(section)
}

#[derive(Serialize)]
struct CanonicalManifest<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    vault: Option<&'a str>,
    shared: BTreeMap<&'a str, String>,
    environments: BTreeMap<&'a str, BTreeMap<&'a str, String>>,
}

impl SecretManifest {
    /// Parse a secret-free YAML manifest.
    ///
    /// Supports an optional top-level `vault:` default and per-environment
    /// `vault:` fields in either top-level environment sections or nested
    /// sections under `environments:`.
    ///
    /// # Errors
    /// Returns [`SecretsError::Manifest`] or [`SecretsError::InvalidVaultName`]
    /// when the YAML document is invalid, contains duplicate environment
    /// sections, or includes malformed vault names, variable names, or
    /// `scope/name` references.
    pub fn parse_yaml(yaml: &str) -> Result<Self, SecretsError> {
        let root: serde_yaml_ng::Value = serde_yaml_ng::from_str(yaml)
            .map_err(|e| SecretsError::Manifest(format!("invalid YAML manifest: {e}")))?;
        let Some(root_map) = root.as_mapping() else {
            return Err(SecretsError::Manifest(
                "YAML manifest root must be a mapping".to_string(),
            ));
        };

        let mut manifest = Self::default();
        for (key, value) in root_map {
            let Some(section) = key.as_str() else {
                return Err(SecretsError::Manifest(
                    "manifest root keys must be strings".to_string(),
                ));
            };
            match section {
                "vault" => {
                    let Some(vault_raw) = value.as_str() else {
                        return Err(SecretsError::InvalidVaultName(
                            "manifest root 'vault' field must be a string".to_string(),
                        ));
                    };
                    manifest.default_vault = Some(VaultName::new(vault_raw.trim())?);
                }
                "shared" => {
                    manifest.shared = parse_yaml_shared_section(value)?;
                }
                "environments" => {
                    let Some(env_map) = value.as_mapping() else {
                        return Err(SecretsError::Manifest(
                            "manifest 'environments' section must be a mapping".to_string(),
                        ));
                    };
                    for (env_key, env_value) in env_map {
                        let Some(env_name) = env_key.as_str() else {
                            return Err(SecretsError::Manifest(
                                "environment names under 'environments' must be strings"
                                    .to_string(),
                            ));
                        };
                        if manifest.environments.contains_key(env_name) {
                            return Err(SecretsError::Manifest(format!(
                                "duplicate environment section {env_name:?}"
                            )));
                        }
                        let parsed = parse_yaml_env_section(env_name, env_value)?;
                        manifest.environments.insert(env_name.to_string(), parsed);
                    }
                }
                env_name => {
                    if manifest.environments.contains_key(env_name) {
                        return Err(SecretsError::Manifest(format!(
                            "duplicate environment section {env_name:?}"
                        )));
                    }
                    let parsed = parse_yaml_env_section(env_name, value)?;
                    manifest.environments.insert(env_name.to_string(), parsed);
                }
            }
        }
        Ok(manifest)
    }

    /// Parse a secret-free TOML manifest.
    ///
    /// Supports an optional top-level `vault = "..."` default and per-environment
    /// `vault = "..."` keys inside `[<env>]` or `[environments.<env>]` tables.
    ///
    /// # Errors
    /// Returns [`SecretsError::Manifest`] or [`SecretsError::InvalidVaultName`]
    /// when the TOML document is invalid, contains duplicate environment
    /// sections, or includes malformed vault names, variable names, or
    /// `scope/name` references.
    pub fn parse_toml(content: &str) -> Result<Self, SecretsError> {
        let root: toml::Table = toml::from_str(content)
            .map_err(|e| SecretsError::Manifest(format!("invalid TOML manifest: {e}")))?;

        let mut manifest = Self::default();
        for (section, value) in &root {
            match section.as_str() {
                "vault" => {
                    let Some(vault_raw) = value.as_str() else {
                        return Err(SecretsError::InvalidVaultName(
                            "manifest root 'vault' field must be a string".to_string(),
                        ));
                    };
                    manifest.default_vault = Some(VaultName::new(vault_raw.trim())?);
                }
                "shared" => {
                    manifest.shared = parse_toml_shared_section(value)?;
                }
                "environments" => {
                    let Some(env_table) = value.as_table() else {
                        return Err(SecretsError::Manifest(
                            "manifest 'environments' section must be a TOML table".to_string(),
                        ));
                    };
                    for (env_name, env_value) in env_table {
                        if manifest.environments.contains_key(env_name) {
                            return Err(SecretsError::Manifest(format!(
                                "duplicate environment section {env_name:?}"
                            )));
                        }
                        let parsed = parse_toml_env_section(env_name, env_value)?;
                        manifest.environments.insert(env_name.clone(), parsed);
                    }
                }
                env_name => {
                    if manifest.environments.contains_key(env_name) {
                        return Err(SecretsError::Manifest(format!(
                            "duplicate environment section {env_name:?}"
                        )));
                    }
                    let parsed = parse_toml_env_section(env_name, value)?;
                    manifest.environments.insert(env_name.to_string(), parsed);
                }
            }
        }
        Ok(manifest)
    }

    /// Parse a secret-free manifest string in the given [`ManifestFormat`].
    ///
    /// # Errors
    /// Returns [`SecretsError::Manifest`] or [`SecretsError::InvalidVaultName`]
    /// when parsing or validation fails.
    pub fn parse_str(content: &str, format: ManifestFormat) -> Result<Self, SecretsError> {
        match format {
            ManifestFormat::Yaml => Self::parse_yaml(content),
            ManifestFormat::Toml => Self::parse_toml(content),
        }
    }

    /// Resolve the mandatory target vault and merged variable mappings for `env_name`.
    ///
    /// Shared mappings always resolve inside the selected environment's vault.
    /// Fails closed with [`SecretsError::Manifest`] if `env_name` is missing,
    /// or [`SecretsError::MissingVaultName`] if neither the environment section
    /// nor the manifest root declares a valid vault name.
    ///
    /// # Errors
    /// Returns [`SecretsError::Manifest`] or [`SecretsError::MissingVaultName`].
    pub fn resolve_for_env(&self, env_name: &str) -> Result<ResolvedManifestPlan, SecretsError> {
        let mut merged = self.shared.clone();
        let trimmed = env_name.trim();
        let vault_opt = if trimmed.is_empty()
            || (trimmed == "shared" && !self.environments.contains_key("shared"))
        {
            if trimmed == "shared" && self.shared.is_empty() && self.default_vault.is_none() {
                return Err(SecretsError::Manifest(
                    "environment \"shared\" is not defined in manifest".to_string(),
                ));
            }
            self.default_vault.clone()
        } else {
            let env_section = self.environments.get(trimmed).ok_or_else(|| {
                SecretsError::Manifest(format!(
                    "environment {trimmed:?} is not defined in manifest"
                ))
            })?;
            for (var, path) in &env_section.mappings {
                merged.insert(var.clone(), path.clone());
            }
            env_section
                .vault
                .clone()
                .or_else(|| self.default_vault.clone())
        };
        let Some(vault) = vault_opt else {
            let label = if trimmed.is_empty() {
                "shared"
            } else {
                trimmed
            };
            return Err(SecretsError::MissingVaultName(format!(
                "manifest environment {label:?} does not specify a vault name"
            )));
        };
        Ok(ResolvedManifestPlan {
            vault,
            env_name: trimmed.to_string(),
            mappings: merged,
        })
    }
}

/// Resolved environment variables held exclusively in zeroizing memory.
#[derive(Clone, Default)]
pub struct ResolvedEnv {
    values: BTreeMap<String, Zeroizing<String>>,
}

impl core::fmt::Debug for ResolvedEnv {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let keys: Vec<&str> = self.values.keys().map(String::as_str).collect();
        f.debug_struct("ResolvedEnv").field("keys", &keys).finish()
    }
}

impl ResolvedEnv {
    /// Construct a [`ResolvedEnv`] from an in-memory map of zeroizing values.
    #[must_use]
    pub fn new(values: BTreeMap<String, Zeroizing<String>>) -> Self {
        Self { values }
    }

    /// Borrow one resolved value by variable name.
    #[must_use]
    pub fn get(&self, var: &str) -> Option<&str> {
        self.values.get(var).map(|value| value.as_str())
    }

    /// Return the number of resolved variables.
    #[must_use]
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Return `true` when no variables were resolved.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Iterate over `(name, value)` pairs in deterministic sorted order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.values
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
    }

    /// Iterate over `(env_var_name, secret_value)` pairs in sorted order for
    /// direct upload to a Cloudflare deployer `put_secret` interface.
    pub fn iter_secret_pairs(&self) -> impl Iterator<Item = (&str, &str)> {
        self.iter()
    }

    /// Build a JavaScript Object Notation (JSON) object `{ "VAR": "secret" }`
    /// in zeroizing memory for piping to `wrangler secret bulk` over standard
    /// input.
    ///
    /// # Errors
    /// Returns [`SecretsError::Serialization`] when JSON encoding fails.
    pub fn to_wrangler_bulk_json(&self) -> Result<Zeroizing<String>, SecretsError> {
        let pairs: BTreeMap<&str, &str> = self.iter().collect();
        let encoded = serde_json::to_string(&pairs).map_err(|e| {
            SecretsError::Serialization(format!("encoding wrangler bulk JSON: {e}"))
        })?;
        Ok(Zeroizing::new(encoded))
    }

    /// Consume the wrapper and return the underlying zeroizing map.
    #[must_use]
    pub fn into_inner(self) -> BTreeMap<String, Zeroizing<String>> {
        self.values
    }
}

/// Build the internal Service-Binding route path for resolving secrets in `vault`.
#[must_use]
pub fn resolve_route_path(vault: &VaultName) -> String {
    format!("/internal/vaults/{vault}/secrets/resolve")
}

/// Build the JSON request body for `POST /internal/vaults/:vault/secrets/resolve`
/// over a Worker or Durable Object Service Binding.
///
/// Validates that `manifest` resolves a target [`VaultName`] for `env_name`
/// before serializing the request payload.
///
/// # Errors
/// Returns [`SecretsError::Manifest`], [`SecretsError::MissingVaultName`], or
/// [`SecretsError::Serialization`] when resolution or encoding fails.
pub fn build_resolve_request_json(
    manifest: &SecretManifest,
    env_name: &str,
) -> Result<String, SecretsError> {
    let plan = manifest.resolve_for_env(env_name)?;
    let canonical = CanonicalManifest {
        vault: manifest.default_vault.as_ref().map(VaultName::as_str),
        shared: manifest
            .shared
            .iter()
            .map(|(key, path)| (key.as_str(), path.to_string()))
            .collect(),
        environments: manifest
            .environments
            .iter()
            .map(|(env, section)| {
                let mut mapped: BTreeMap<&str, String> = section
                    .mappings
                    .iter()
                    .map(|(key, path)| (key.as_str(), path.to_string()))
                    .collect();
                if let Some(ref vault) = section.vault {
                    mapped.insert("vault", vault.as_str().to_string());
                }
                (env.as_str(), mapped)
            })
            .collect(),
    };
    let manifest_yaml = serde_yaml_ng::to_string(&canonical).map_err(|e| {
        SecretsError::Serialization(format!("encoding manifest for service binding: {e}"))
    })?;
    serde_json::to_string(&json!({
        "vault": plan.vault.as_str(),
        "manifest_yaml": manifest_yaml,
        "env": plan.env_name,
    }))
    .map_err(|e| SecretsError::Serialization(format!("encoding resolve request JSON: {e}")))
}

#[derive(Deserialize)]
struct ResolveResponsePayload {
    env: Option<BTreeMap<String, String>>,
    error: Option<String>,
}

/// Parse the JSON response from `POST /internal/vaults/:vault/secrets/resolve`
/// into a [`ResolvedEnv`] of zeroizing entries.
///
/// # Errors
/// Returns [`SecretsError::Serialization`] when the response JSON is invalid or
/// lacks the `env` map, or [`SecretsError::InvalidRequest`] when the service
/// returns an error payload.
pub fn parse_resolve_response_json(body: &str) -> Result<ResolvedEnv, SecretsError> {
    let payload: ResolveResponsePayload = serde_json::from_str(body)
        .map_err(|e| SecretsError::Serialization(format!("decoding resolve response JSON: {e}")))?;
    if let Some(err_msg) = payload.error {
        return Err(SecretsError::InvalidRequest(err_msg));
    }
    let Some(raw_env) = payload.env else {
        return Err(SecretsError::Serialization(
            "resolve response JSON is missing the 'env' object".to_string(),
        ));
    };
    let zeroized = raw_env
        .into_iter()
        .map(|(key, value)| (key, Zeroizing::new(value)))
        .collect();
    Ok(ResolvedEnv::new(zeroized))
}

/// Resolve every mapped secret into memory while authorizing `raw_token`
/// against `vault` and enforcing the vault's environment lock.
///
/// Fails closed if `env_name` is unknown, if the vault name is missing or does
/// not match `vault`, if `vault` is locked to another environment, if
/// `raw_token` belongs to another vault or lacks scope permission, or if any
/// mapped secret is missing. Never writes files to disk.
///
/// # Errors
/// Returns [`SecretsError::Manifest`], [`SecretsError::MissingVaultName`],
/// [`SecretsError::EnvironmentMismatch`], [`SecretsError::Unauthorized`],
/// [`SecretsError::Forbidden`], [`SecretsError::MissingMappedSecret`], or
/// vault and storage errors.
#[instrument(skip(manifest, vault, policy, raw_token), fields(vault = %vault.name(), env_name))]
pub async fn resolve_env_in_memory<
    S: SecretVaultStore,
    A: SecretAuditStream,
    P: TokenPolicyStore,
>(
    manifest: &SecretManifest,
    env_name: &str,
    vault: &SecretVault<S, A>,
    policy: &P,
    raw_token: &str,
) -> Result<ResolvedEnv, SecretsError> {
    let plan = manifest.resolve_for_env(env_name)?;
    vault.check_environment_lock(&plan.env_name).await?;
    if plan.vault != *vault.name() {
        return Err(SecretsError::InvalidRequest(format!(
            "manifest environment {:?} targets vault {} but opened vault {}",
            plan.env_name,
            plan.vault,
            vault.name()
        )));
    }
    let _ = policy.authorize_vault(raw_token, vault.name()).await?;

    let mut resolved = BTreeMap::new();
    for (env_var, path) in plan.mappings {
        let token_record = policy
            .authorize(raw_token, vault.name(), path.scope.as_str())
            .await?;
        let value = match vault
            .get_secret(&token_record.subject, &path.scope, &path.name)
            .await
        {
            Ok(secret) => secret,
            Err(SecretsError::NotFound { vault, scope, name }) => {
                return Err(SecretsError::MissingMappedSecret {
                    vault,
                    env_var,
                    scope,
                    name,
                });
            }
            Err(err) => return Err(err),
        };
        resolved.insert(env_var, value.into_zeroizing());
    }
    Ok(ResolvedEnv::new(resolved))
}

/// Resolve every mapped secret into memory on behalf of the platform owner
/// while enforcing the vault's environment lock and target vault check.
///
/// Fails closed on any missing mapped secret and never writes files to disk.
///
/// # Errors
/// Returns [`SecretsError::Manifest`], [`SecretsError::MissingVaultName`],
/// [`SecretsError::EnvironmentMismatch`], [`SecretsError::MissingMappedSecret`],
/// or vault and storage errors.
#[instrument(skip(manifest, vault), fields(vault = %vault.name(), actor, env_name))]
pub async fn resolve_env_in_memory_as_owner<S: SecretVaultStore, A: SecretAuditStream>(
    manifest: &SecretManifest,
    env_name: &str,
    actor: &str,
    vault: &SecretVault<S, A>,
) -> Result<ResolvedEnv, SecretsError> {
    let plan = manifest.resolve_for_env(env_name)?;
    vault.check_environment_lock(&plan.env_name).await?;
    if plan.vault != *vault.name() {
        return Err(SecretsError::InvalidRequest(format!(
            "manifest environment {:?} targets vault {} but opened vault {}",
            plan.env_name,
            plan.vault,
            vault.name()
        )));
    }
    let mut resolved = BTreeMap::new();
    for (env_var, path) in plan.mappings {
        let value = match vault.get_secret(actor, &path.scope, &path.name).await {
            Ok(secret) => secret,
            Err(SecretsError::NotFound { vault, scope, name }) => {
                return Err(SecretsError::MissingMappedSecret {
                    vault,
                    env_var,
                    scope,
                    name,
                });
            }
            Err(err) => return Err(err),
        };
        resolved.insert(env_var, value.into_zeroizing());
    }
    Ok(ResolvedEnv::new(resolved))
}

/// Inject resolved secrets directly into a native child process environment.
#[cfg(not(target_family = "wasm"))]
pub fn apply_to_command(command: &mut std::process::Command, env: &ResolvedEnv) {
    for (var, value) in env.iter() {
        command.env(var, value);
    }
}

/// Spawn a native child process with resolved secrets injected in memory.
///
/// # Errors
/// Returns any [`std::io::Error`] from spawning the process.
#[cfg(not(target_family = "wasm"))]
pub fn spawn_command_with_injected_env(
    program: impl AsRef<std::ffi::OsStr>,
    args: &[impl AsRef<std::ffi::OsStr>],
    env: &ResolvedEnv,
) -> std::io::Result<std::process::Child> {
    let mut command = std::process::Command::new(program);
    command.args(args);
    apply_to_command(&mut command, env);
    command.spawn()
}

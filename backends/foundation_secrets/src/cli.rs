//! Command-line interface (CLI) parser and execution core for `foundation-secrets`.
//!
//! This module parses arguments with `clap` and executes manifest checks,
//! environment-file imports, local Structured Query Language (SQL) or remote
//! Hypertext Transfer Protocol (HTTP) vault management, standard-output export,
//! and child-process execution with in-memory secret injection and streaming
//! output redaction. It never writes `.env` or secret files to disk.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command as ProcessCommand, ExitStatus, Stdio};
use std::sync::{Arc, OnceLock};

use clap::{Args, Parser, Subcommand, ValueEnum};
use foundation_context::Ctx;
use foundation_core::valtron::{initialize_pool, PoolGuard};
use foundation_db::TursoStorage;
use foundation_netio::shared::client::body_reader::collect_bytes_bounded;
use foundation_netio::shared::http::SimpleHeader;
use foundation_netio::{DynNetClient, HttpClientBuilder, PreparedRequestBuilder};
use serde::Deserialize;
use serde_json::json;
use tracing::instrument;
use zeroize::Zeroizing;

use crate::access::SqlTokenPolicyStore;
use crate::audit_stream::{
    new_audit_event, AuditReaderRole, AuditStreamConfig, SecretAuditEvent, SecretAuditStream,
    SqlAuditStream,
};
use crate::error::SecretsError;
use crate::kek::{take_kek_variable, EnvironmentVariableKek, KekSource, SecretFileKek};
use crate::manifest::{
    apply_to_command, build_resolve_request_json, parse_resolve_response_json,
    resolve_env_in_memory, resolve_env_in_memory_as_owner, ManifestFormat, ResolvedEnv,
    SecretManifest,
};
use crate::redactor::{RedactorConfig, StreamingRedactor};
use crate::sealing::KeySealer;
use crate::vault::{
    SecretEntryMeta, SecretName, SecretScope, SecretValue, SecretVault, SecretVaultManager,
    SecretVaultStore, SqlSecretVaultStore, VaultConfig, VaultName, VaultRecord,
};

/// Configuration for [`execute_cli`].
#[derive(Debug, Clone, PartialEq)]
pub struct CliConfig {
    /// Chunk size in bytes for streaming child standard output and standard error.
    ///
    /// Defaults to 4,096 bytes, matching common operating system pipe page sizes.
    pub stream_chunk_bytes: usize,
    /// Maximum error body bytes read from a remote HTTP error response.
    ///
    /// Defaults to 8,192 bytes, matching nginx default large header buffers.
    pub max_http_error_bytes: usize,
    /// Maximum JSON response body bytes read from a remote HTTP success response.
    ///
    /// Defaults to 4,194,304 bytes (4 MiB).
    pub max_http_response_bytes: usize,
    /// Default environment variable name that supplies the Key Encryption Key (KEK)
    /// when neither `--kek-env` nor `--kek-file` is set.
    ///
    /// Defaults to `"FOUNDATION_SECRETS_KEK"`.
    pub default_kek_env: String,
    /// Default actor label recorded in audit events for owner commands.
    ///
    /// Defaults to `"cli-owner"`.
    pub default_actor: String,
    /// Configuration for [`StreamingRedactor`] during `run`.
    pub redactor: RedactorConfig,
    /// Configuration for reading audit stream pages.
    pub audit_stream: AuditStreamConfig,
    /// Validation limits for vault identifiers and tags.
    pub vault: VaultConfig,
}

impl Default for CliConfig {
    fn default() -> Self {
        Self {
            stream_chunk_bytes: 4_096,
            max_http_error_bytes: 8_192,
            max_http_response_bytes: 4 * 1024 * 1024,
            default_kek_env: "FOUNDATION_SECRETS_KEK".to_string(),
            default_actor: "cli-owner".to_string(),
            redactor: RedactorConfig::default(),
            audit_stream: AuditStreamConfig::default(),
            vault: VaultConfig::default(),
        }
    }
}

impl CliConfig {
    /// Override the chunk size in bytes for child output streaming.
    #[must_use]
    pub fn with_stream_chunk_bytes(mut self, bytes: usize) -> Self {
        self.stream_chunk_bytes = bytes.max(1);
        self
    }

    /// Override the maximum bytes read from a remote HTTP error body.
    #[must_use]
    pub fn with_max_http_error_bytes(mut self, bytes: usize) -> Self {
        self.max_http_error_bytes = bytes.max(256);
        self
    }

    /// Override the maximum bytes read from a remote HTTP success JSON body.
    #[must_use]
    pub fn with_max_http_response_bytes(mut self, bytes: usize) -> Self {
        self.max_http_response_bytes = bytes.max(1_024);
        self
    }

    /// Override the default KEK environment variable name.
    #[must_use]
    pub fn with_default_kek_env(mut self, name: impl Into<String>) -> Self {
        self.default_kek_env = name.into();
        self
    }

    /// Override the default actor label recorded in audit events.
    #[must_use]
    pub fn with_default_actor(mut self, actor: impl Into<String>) -> Self {
        self.default_actor = actor.into();
        self
    }

    /// Override the streaming redactor configuration.
    #[must_use]
    pub fn with_redactor(mut self, redactor: RedactorConfig) -> Self {
        self.redactor = redactor;
        self
    }

    /// Override the audit stream configuration.
    #[must_use]
    pub fn with_audit_stream(mut self, audit_stream: AuditStreamConfig) -> Self {
        self.audit_stream = audit_stream;
        self
    }

    /// Override the vault identifier and tag validation limits.
    #[must_use]
    pub fn with_vault(mut self, vault: VaultConfig) -> Self {
        self.vault = vault;
        self
    }
}

/// Top-level command-line parser for `foundation-secrets`.
#[derive(Debug, Parser)]
#[command(
    name = "foundation-secrets",
    version,
    about = "Manage encrypted secret vaults, manifests, and in-memory secret injection.",
    long_about = "Manage local Structured Query Language (SQL) or remote Worker encrypted secret vaults, import environment or JSON secret files read-only, validate secret-free manifests, export deployment payloads to standard output, and run child processes with in-memory secret injection and streaming output redaction."
)]
pub struct Cli {
    /// Command to run.
    #[command(subcommand)]
    pub command: Command,
}

/// Top-level subcommands supported by `foundation-secrets`.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Inspect and validate secret-free manifest files.
    Manifest(ManifestArgs),
    /// Import keys from a shell environment file or JSON file without modifying the source file.
    #[command(name = "import-env")]
    ImportEnv(ImportEnvArgs),
    /// Resolve secrets in memory and run a child command with redacted output.
    Run(RunArgs),
    /// Resolve secrets in memory and write an export payload to standard output.
    Export(ExportArgs),
    /// Create and manage local SQLite or remote Worker secret vaults.
    Vault(VaultArgs),
}

/// Arguments for the `manifest` subcommand group.
#[derive(Debug, Args)]
pub struct ManifestArgs {
    /// Manifest subcommand to run.
    #[command(subcommand)]
    pub command: ManifestCommand,
}

/// Subcommands under `foundation-secrets manifest`.
#[derive(Debug, Subcommand)]
pub enum ManifestCommand {
    /// Parse a manifest file and print the target vault and mapped keys.
    Check(ManifestCheckArgs),
}

/// Supported secret-free manifest formats on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum CliManifestFormat {
    /// Tom's Obvious, Minimal Language (TOML) manifest format.
    Toml,
    /// YAML Ain't Markup Language (YAML) manifest format.
    Yaml,
}

impl From<CliManifestFormat> for ManifestFormat {
    fn from(value: CliManifestFormat) -> Self {
        match value {
            CliManifestFormat::Toml => Self::Toml,
            CliManifestFormat::Yaml => Self::Yaml,
        }
    }
}

/// Supported input formats for `foundation-secrets import-env`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ImportFormat {
    /// Standard shell environment file (`KEY=VALUE` or `export KEY="VALUE"`).
    Env,
    /// Flat JavaScript Object Notation (JSON) key-value object (`{"KEY": "VALUE"}`).
    Json,
}

/// Arguments for `foundation-secrets manifest check`.
#[derive(Debug, Args)]
pub struct ManifestCheckArgs {
    /// Path to the secret-free TOML or YAML manifest file.
    #[arg(long, value_name = "PATH")]
    pub manifest: PathBuf,
    /// Environment section to validate.
    #[arg(long, value_name = "ENV")]
    pub env: String,
    /// Optional explicit manifest format override.
    #[arg(long, value_enum, value_name = "FORMAT")]
    pub format: Option<CliManifestFormat>,
}

/// Key Encryption Key (KEK) source flags shared by local vault-opening commands.
#[derive(Debug, Args, Clone, Default)]
#[group(id = "kek_source", required = false, multiple = false)]
pub struct KekSourceArgs {
    /// Environment variable holding the 32-byte key, base64url key, or passphrase.
    #[arg(long = "kek-env", value_name = "VAR")]
    pub kek_env: Option<String>,
    /// File path holding the 32-byte key or base64url key.
    #[arg(long = "kek-file", value_name = "PATH")]
    pub kek_file: Option<PathBuf>,
}

/// Optional Cloudflare Access credentials sent as request headers to remote `--url` endpoints.
#[derive(Args, Clone, Default)]
pub struct CloudflareAccessArgs {
    /// Cloudflare Access service-token client identifier (`CF-Access-Client-Id`).
    #[arg(
        long = "cf-access-client-id",
        env = "CF_ACCESS_CLIENT_ID",
        value_name = "ID"
    )]
    pub cf_access_client_id: Option<String>,
    /// Cloudflare Access service-token client secret (`CF-Access-Client-Secret`).
    #[arg(
        long = "cf-access-client-secret",
        env = "CF_ACCESS_CLIENT_SECRET",
        value_name = "SECRET",
        hide_env_values = true
    )]
    pub cf_access_client_secret: Option<String>,
    /// Cloudflare Access JSON Web Token assertion (`Cf-Access-Jwt-Assertion`).
    #[arg(
        long = "cf-access-jwt",
        env = "CF_ACCESS_JWT",
        value_name = "JWT",
        hide_env_values = true
    )]
    pub cf_access_jwt: Option<String>,
}

impl std::fmt::Debug for CloudflareAccessArgs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CloudflareAccessArgs")
            .field("cf_access_client_id", &self.cf_access_client_id)
            .field(
                "cf_access_client_secret",
                &self.cf_access_client_secret.as_ref().map(|_| "<redacted>"),
            )
            .field(
                "cf_access_jwt",
                &self.cf_access_jwt.as_ref().map(|_| "<redacted>"),
            )
            .finish()
    }
}

/// Bearer token and Cloudflare Access flags for remote `--url` commands.
#[derive(Args, Clone, Default)]
pub struct RemoteAuthArgs {
    /// Environment variable holding a vault-scoped or owner bearer token.
    #[arg(long = "token-env", value_name = "VAR")]
    pub token_env: Option<String>,
    /// Environment variable holding the platform owner bearer token.
    #[arg(long = "owner-token-env", value_name = "VAR")]
    pub owner_token_env: Option<String>,
    /// Direct bearer token value (prefer `--token-env` when possible).
    #[arg(long = "token", value_name = "TOKEN")]
    pub token: Option<String>,
    /// Direct platform owner bearer token value (prefer `--owner-token-env` when possible).
    #[arg(long = "owner-token", value_name = "TOKEN")]
    pub owner_token: Option<String>,
    /// Optional Cloudflare Access credentials for protected Worker deployments.
    #[command(flatten)]
    pub cf_access: CloudflareAccessArgs,
}

impl std::fmt::Debug for RemoteAuthArgs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RemoteAuthArgs")
            .field("token_env", &self.token_env)
            .field("owner_token_env", &self.owner_token_env)
            .field("token", &self.token.as_ref().map(|_| "<redacted>"))
            .field(
                "owner_token",
                &self.owner_token.as_ref().map(|_| "<redacted>"),
            )
            .field("cf_access", &self.cf_access)
            .finish()
    }
}

/// Arguments for `foundation-secrets import-env`.
#[derive(Debug, Args)]
pub struct ImportEnvArgs {
    /// Path to the source environment file or JSON file (opened strictly read-only).
    #[arg(long, value_name = "PATH")]
    pub file: PathBuf,
    /// Optional explicit input file format (`env` or `json`).
    #[arg(long, value_enum, value_name = "FORMAT")]
    pub format: Option<ImportFormat>,
    /// Validated target vault name.
    #[arg(long, value_name = "NAME")]
    pub vault: String,
    /// Target secret scope inside the vault.
    #[arg(long, default_value = "env", value_name = "SCOPE")]
    pub scope: String,
    /// Optional environment section name used when emitting a secret-free manifest.
    #[arg(long, value_name = "ENV")]
    pub environment: Option<String>,
    /// Optional path where a secret-free TOML or YAML manifest is written.
    #[arg(long = "emit-manifest", value_name = "PATH")]
    pub emit_manifest: Option<PathBuf>,
    /// Optional informational tags attached to each imported secret.
    #[arg(long = "tag", value_name = "TAG")]
    pub tags: Vec<String>,
    /// Optional Key Encryption Key (KEK) identifier override for local sealing.
    #[arg(long = "kek-id", value_name = "ID")]
    pub kek_id: Option<String>,
    /// Key Encryption Key (KEK) source flags for local sealing.
    #[command(flatten)]
    pub kek: KekSourceArgs,
    /// Path to the local SQLite or Turso vault database file.
    #[arg(
        long,
        value_name = "SQLITE_PATH",
        conflicts_with = "url",
        required_unless_present = "url"
    )]
    pub db: Option<PathBuf>,
    /// Base HTTP or HTTPS URL of a deployed `foundation-secrets` Worker.
    #[arg(
        long,
        value_name = "BASE_URL",
        conflicts_with = "db",
        required_unless_present = "db"
    )]
    pub url: Option<String>,
    /// Bearer token and Cloudflare Access flags for remote `--url` requests.
    #[command(flatten)]
    pub remote_auth: RemoteAuthArgs,
    /// Optional actor label recorded in local audit events.
    #[arg(long, value_name = "ACTOR")]
    pub actor: Option<String>,
}

/// Arguments for `foundation-secrets run`.
#[derive(Debug, Args)]
pub struct RunArgs {
    /// Path to the secret-free TOML or YAML manifest file.
    #[arg(long, value_name = "PATH")]
    pub manifest: PathBuf,
    /// Environment section to resolve from the manifest.
    #[arg(long, value_name = "ENV")]
    pub env: String,
    /// Optional explicit manifest format override.
    #[arg(long = "manifest-format", value_enum, value_name = "FORMAT")]
    pub manifest_format: Option<CliManifestFormat>,
    /// Path to the local SQLite or Turso vault database file.
    #[arg(
        long,
        value_name = "SQLITE_PATH",
        conflicts_with = "url",
        required_unless_present = "url"
    )]
    pub db: Option<PathBuf>,
    /// Base HTTP or HTTPS URL of a deployed `foundation-secrets` Worker.
    #[arg(
        long,
        value_name = "BASE_URL",
        conflicts_with = "db",
        required_unless_present = "db"
    )]
    pub url: Option<String>,
    /// Key Encryption Key (KEK) source flags.
    #[command(flatten)]
    pub kek: KekSourceArgs,
    /// Optional Key Encryption Key (KEK) identifier override.
    #[arg(long = "kek-id", value_name = "ID")]
    pub kek_id: Option<String>,
    /// Bearer token and Cloudflare Access flags for scoped local or remote requests.
    #[command(flatten)]
    pub remote_auth: RemoteAuthArgs,
    /// Optional actor label recorded in audit events when running as owner.
    #[arg(long, value_name = "ACTOR")]
    pub actor: Option<String>,
    /// Disable streaming output redaction for child standard output and standard error.
    #[arg(long = "no-redact")]
    pub no_redact: bool,
    /// Child program and arguments to run with injected environment variables.
    #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
    pub command: Vec<String>,
}

/// Supported standard-output export formats for `foundation-secrets export`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ExportFormat {
    /// JavaScript Object Notation (JSON) object formatted for `wrangler secret bulk` input.
    #[value(name = "wrangler-bulk")]
    WranglerBulk,
    /// Plain JSON key-value object written to standard output.
    #[value(name = "json")]
    Json,
}

/// Arguments for `foundation-secrets export`.
#[derive(Debug, Args)]
pub struct ExportArgs {
    /// Path to the secret-free TOML or YAML manifest file.
    #[arg(long, value_name = "PATH")]
    pub manifest: PathBuf,
    /// Environment section to resolve from the manifest.
    #[arg(long, value_name = "ENV")]
    pub env: String,
    /// Optional explicit manifest format override.
    #[arg(long = "manifest-format", value_enum, value_name = "FORMAT")]
    pub manifest_format: Option<CliManifestFormat>,
    /// Path to the local SQLite or Turso vault database file.
    #[arg(
        long,
        value_name = "SQLITE_PATH",
        conflicts_with = "url",
        required_unless_present = "url"
    )]
    pub db: Option<PathBuf>,
    /// Base HTTP or HTTPS URL of a deployed `foundation-secrets` Worker.
    #[arg(
        long,
        value_name = "BASE_URL",
        conflicts_with = "db",
        required_unless_present = "db"
    )]
    pub url: Option<String>,
    /// Key Encryption Key (KEK) source flags.
    #[command(flatten)]
    pub kek: KekSourceArgs,
    /// Optional Key Encryption Key (KEK) identifier override.
    #[arg(long = "kek-id", value_name = "ID")]
    pub kek_id: Option<String>,
    /// Bearer token and Cloudflare Access flags for scoped local or remote requests.
    #[command(flatten)]
    pub remote_auth: RemoteAuthArgs,
    /// Optional actor label recorded in audit events when running as owner.
    #[arg(long, value_name = "ACTOR")]
    pub actor: Option<String>,
    /// Output encoding format for standard output.
    #[arg(long, value_enum, value_name = "FORMAT")]
    pub format: ExportFormat,
}

/// Arguments for the `vault` subcommand group.
#[derive(Debug, Args)]
pub struct VaultArgs {
    /// Vault management subcommand to run.
    #[command(subcommand)]
    pub command: VaultCommand,
}

/// Subcommands under `foundation-secrets vault`.
#[derive(Debug, Subcommand)]
pub enum VaultCommand {
    /// Create one isolated named vault and its dedicated SQL table.
    Create(VaultCreateArgs),
    /// List registered named vaults, environment locks, and active KEK identifiers.
    List(VaultListArgs),
    /// Encrypt and store one secret value read from standard input or an environment variable.
    Put(VaultPutArgs),
    /// Read one secret value from a named vault.
    Get(VaultGetArgs),
    /// Encrypt and store multiple secrets from a read-only JSON object file.
    #[command(name = "bulk-put")]
    BulkPut(VaultBulkPutArgs),
    /// Copy explicit secrets from one named vault into another named vault.
    Copy(VaultCopyArgs),
    /// Delete one secret entry from a named vault.
    Delete(VaultDeleteArgs),
    /// List non-secret metadata for entries in one scope.
    #[command(name = "list-secrets")]
    ListSecrets(VaultListSecretsArgs),
    /// Read owner-only Durable Stream audit events for one named vault.
    Audit(VaultAuditArgs),
}

/// Arguments for `foundation-secrets vault create`.
#[derive(Debug, Args)]
pub struct VaultCreateArgs {
    /// Path to the local SQLite or Turso vault database file.
    #[arg(
        long,
        value_name = "PATH",
        conflicts_with = "url",
        required_unless_present = "url"
    )]
    pub db: Option<PathBuf>,
    /// Base HTTP or HTTPS URL of a deployed `foundation-secrets` Worker.
    #[arg(
        long,
        value_name = "BASE_URL",
        conflicts_with = "db",
        required_unless_present = "db"
    )]
    pub url: Option<String>,
    /// Validated vault name (for example `acme-prod`).
    #[arg(long, value_name = "NAME")]
    pub vault: String,
    /// Optional environment lock attached to this vault (for example `prod`).
    #[arg(long, value_name = "ENV")]
    pub environment: Option<String>,
    /// Active Key Encryption Key (KEK) identifier for this vault.
    #[arg(long = "kek-id", value_name = "ID", required_unless_present = "url")]
    pub kek_id: Option<String>,
    /// Bearer token and Cloudflare Access flags for remote `--url` requests.
    #[command(flatten)]
    pub remote_auth: RemoteAuthArgs,
    /// Optional actor label recorded in the audit stream.
    #[arg(long, value_name = "ACTOR")]
    pub actor: Option<String>,
}

/// Arguments for `foundation-secrets vault list`.
#[derive(Debug, Args)]
pub struct VaultListArgs {
    /// Path to the local SQLite or Turso vault database file.
    #[arg(
        long,
        value_name = "PATH",
        conflicts_with = "url",
        required_unless_present = "url"
    )]
    pub db: Option<PathBuf>,
    /// Base HTTP or HTTPS URL of a deployed `foundation-secrets` Worker.
    #[arg(
        long,
        value_name = "BASE_URL",
        conflicts_with = "db",
        required_unless_present = "db"
    )]
    pub url: Option<String>,
    /// Bearer token and Cloudflare Access flags for remote `--url` requests.
    #[command(flatten)]
    pub remote_auth: RemoteAuthArgs,
}

/// Secret input source flags for `foundation-secrets vault put`.
#[derive(Debug, Args, Clone, Default)]
#[group(id = "value_source", required = true, multiple = false)]
pub struct ValueSourceArgs {
    /// Read the plaintext secret value from standard input.
    #[arg(long = "value-stdin")]
    pub value_stdin: bool,
    /// Read the plaintext secret value from an environment variable.
    #[arg(long = "value-env", value_name = "VAR")]
    pub value_env: Option<String>,
}

/// Arguments for `foundation-secrets vault put`.
#[derive(Debug, Args)]
pub struct VaultPutArgs {
    /// Path to the local SQLite or Turso vault database file.
    #[arg(
        long,
        value_name = "PATH",
        conflicts_with = "url",
        required_unless_present = "url"
    )]
    pub db: Option<PathBuf>,
    /// Base HTTP or HTTPS URL of a deployed `foundation-secrets` Worker.
    #[arg(
        long,
        value_name = "BASE_URL",
        conflicts_with = "db",
        required_unless_present = "db"
    )]
    pub url: Option<String>,
    /// Validated target vault name.
    #[arg(long, value_name = "NAME")]
    pub vault: String,
    /// Target secret scope inside the vault.
    #[arg(long, value_name = "SCOPE")]
    pub scope: String,
    /// Target secret name inside the scope.
    #[arg(long, value_name = "KEY")]
    pub name: String,
    /// Input source for the plaintext secret value.
    #[command(flatten)]
    pub value_source: ValueSourceArgs,
    /// Optional informational tags attached to the secret entry.
    #[arg(long = "tag", value_name = "TAG")]
    pub tags: Vec<String>,
    /// Key Encryption Key (KEK) identifier used to seal the secret locally.
    #[arg(long = "kek-id", value_name = "ID", required_unless_present = "url")]
    pub kek_id: Option<String>,
    /// Key Encryption Key (KEK) source flags.
    #[command(flatten)]
    pub kek: KekSourceArgs,
    /// Bearer token and Cloudflare Access flags for remote `--url` requests.
    #[command(flatten)]
    pub remote_auth: RemoteAuthArgs,
    /// Optional actor label recorded in the audit stream.
    #[arg(long, value_name = "ACTOR")]
    pub actor: Option<String>,
}

/// Arguments for `foundation-secrets vault get`.
#[derive(Debug, Args)]
pub struct VaultGetArgs {
    /// Path to the local SQLite or Turso vault database file.
    #[arg(
        long,
        value_name = "PATH",
        conflicts_with = "url",
        required_unless_present = "url"
    )]
    pub db: Option<PathBuf>,
    /// Base HTTP or HTTPS URL of a deployed `foundation-secrets` Worker.
    #[arg(
        long,
        value_name = "BASE_URL",
        conflicts_with = "db",
        required_unless_present = "db"
    )]
    pub url: Option<String>,
    /// Validated target vault name.
    #[arg(long, value_name = "NAME")]
    pub vault: String,
    /// Target secret scope inside the vault.
    #[arg(long, value_name = "SCOPE")]
    pub scope: String,
    /// Target secret name inside the scope.
    #[arg(long, value_name = "KEY")]
    pub name: String,
    /// Emit a structured JSON object instead of plain secret text.
    #[arg(long)]
    pub json: bool,
    /// Optional Key Encryption Key (KEK) identifier override for local reads.
    #[arg(long = "kek-id", value_name = "ID")]
    pub kek_id: Option<String>,
    /// Key Encryption Key (KEK) source flags for local reads.
    #[command(flatten)]
    pub kek: KekSourceArgs,
    /// Bearer token and Cloudflare Access flags for scoped local or remote requests.
    #[command(flatten)]
    pub remote_auth: RemoteAuthArgs,
    /// Optional actor label recorded in the local audit stream.
    #[arg(long, value_name = "ACTOR")]
    pub actor: Option<String>,
}

/// Arguments for `foundation-secrets vault bulk-put`.
#[derive(Debug, Args)]
pub struct VaultBulkPutArgs {
    /// Path to the local SQLite or Turso vault database file.
    #[arg(
        long,
        value_name = "PATH",
        conflicts_with = "url",
        required_unless_present = "url"
    )]
    pub db: Option<PathBuf>,
    /// Base HTTP or HTTPS URL of a deployed `foundation-secrets` Worker.
    #[arg(
        long,
        value_name = "BASE_URL",
        conflicts_with = "db",
        required_unless_present = "db"
    )]
    pub url: Option<String>,
    /// Validated target vault name.
    #[arg(long, value_name = "NAME")]
    pub vault: String,
    /// Target secret scope inside the vault.
    #[arg(long, default_value = "env", value_name = "SCOPE")]
    pub scope: String,
    /// Path to a read-only JSON object file (`{"KEY": "VALUE"}`).
    #[arg(long, value_name = "JSON_PATH")]
    pub file: PathBuf,
    /// Optional informational tags attached to every stored secret.
    #[arg(long = "tag", value_name = "TAG")]
    pub tags: Vec<String>,
    /// Optional Key Encryption Key (KEK) identifier override for local sealing.
    #[arg(long = "kek-id", value_name = "ID")]
    pub kek_id: Option<String>,
    /// Key Encryption Key (KEK) source flags for local sealing.
    #[command(flatten)]
    pub kek: KekSourceArgs,
    /// Bearer token and Cloudflare Access flags for remote `--url` requests.
    #[command(flatten)]
    pub remote_auth: RemoteAuthArgs,
    /// Optional actor label recorded in local audit events.
    #[arg(long, value_name = "ACTOR")]
    pub actor: Option<String>,
}

/// Key selection flags for `foundation-secrets vault copy`.
#[derive(Debug, Args, Clone, Default)]
#[group(id = "copy_selection", required = true, multiple = false)]
pub struct CopySelectionArgs {
    /// Explicit secret names to copy from the source scope.
    #[arg(long = "name", value_name = "KEY")]
    pub names: Vec<String>,
    /// Copy every secret present in the source scope.
    #[arg(long = "all-in-scope")]
    pub all_in_scope: bool,
}

/// Arguments for `foundation-secrets vault copy`.
#[derive(Debug, Args)]
pub struct VaultCopyArgs {
    /// Path to the local SQLite or Turso vault database file.
    #[arg(
        long,
        value_name = "PATH",
        conflicts_with = "url",
        required_unless_present = "url"
    )]
    pub db: Option<PathBuf>,
    /// Base HTTP or HTTPS URL of a deployed `foundation-secrets` Worker.
    #[arg(
        long,
        value_name = "BASE_URL",
        conflicts_with = "db",
        required_unless_present = "db"
    )]
    pub url: Option<String>,
    /// Validated source vault name.
    #[arg(long = "from-vault", value_name = "SRC")]
    pub from_vault: String,
    /// Validated destination vault name.
    #[arg(long = "to-vault", value_name = "DST")]
    pub to_vault: String,
    /// Source scope inside `--from-vault`.
    #[arg(long = "from-scope", default_value = "shared", value_name = "SCOPE")]
    pub from_scope: String,
    /// Destination scope inside `--to-vault` (defaults to `--from-scope`).
    #[arg(long = "to-scope", value_name = "SCOPE")]
    pub to_scope: Option<String>,
    /// Keys to copy from the source scope.
    #[command(flatten)]
    pub selection: CopySelectionArgs,
    /// Replace existing destination keys instead of failing closed.
    #[arg(long)]
    pub overwrite: bool,
    /// Optional Key Encryption Key (KEK) identifier override for local sealing.
    #[arg(long = "kek-id", value_name = "ID")]
    pub kek_id: Option<String>,
    /// Key Encryption Key (KEK) source flags for local sealing.
    #[command(flatten)]
    pub kek: KekSourceArgs,
    /// Bearer token and Cloudflare Access flags for remote `--url` requests.
    #[command(flatten)]
    pub remote_auth: RemoteAuthArgs,
    /// Optional actor label recorded in local audit events.
    #[arg(long, value_name = "ACTOR")]
    pub actor: Option<String>,
}

/// Arguments for `foundation-secrets vault delete`.
#[derive(Debug, Args)]
pub struct VaultDeleteArgs {
    /// Path to the local SQLite or Turso vault database file.
    #[arg(
        long,
        value_name = "PATH",
        conflicts_with = "url",
        required_unless_present = "url"
    )]
    pub db: Option<PathBuf>,
    /// Base HTTP or HTTPS URL of a deployed `foundation-secrets` Worker.
    #[arg(
        long,
        value_name = "BASE_URL",
        conflicts_with = "db",
        required_unless_present = "db"
    )]
    pub url: Option<String>,
    /// Validated target vault name.
    #[arg(long, value_name = "NAME")]
    pub vault: String,
    /// Target secret scope inside the vault.
    #[arg(long, value_name = "SCOPE")]
    pub scope: String,
    /// Target secret name inside the scope.
    #[arg(long, value_name = "KEY")]
    pub name: String,
    /// Bearer token and Cloudflare Access flags for remote `--url` requests.
    #[command(flatten)]
    pub remote_auth: RemoteAuthArgs,
    /// Optional actor label recorded in the audit stream.
    #[arg(long, value_name = "ACTOR")]
    pub actor: Option<String>,
}

/// Arguments for `foundation-secrets vault list-secrets`.
#[derive(Debug, Args)]
pub struct VaultListSecretsArgs {
    /// Path to the local SQLite or Turso vault database file.
    #[arg(
        long,
        value_name = "PATH",
        conflicts_with = "url",
        required_unless_present = "url"
    )]
    pub db: Option<PathBuf>,
    /// Base HTTP or HTTPS URL of a deployed `foundation-secrets` Worker.
    #[arg(
        long,
        value_name = "BASE_URL",
        conflicts_with = "db",
        required_unless_present = "db"
    )]
    pub url: Option<String>,
    /// Validated target vault name.
    #[arg(long, value_name = "NAME")]
    pub vault: String,
    /// Target secret scope inside the vault.
    #[arg(long, value_name = "SCOPE")]
    pub scope: String,
    /// Optional informational tag filter.
    #[arg(long, value_name = "TAG")]
    pub tag: Option<String>,
    /// Bearer token and Cloudflare Access flags for remote `--url` requests.
    #[command(flatten)]
    pub remote_auth: RemoteAuthArgs,
    /// Optional actor label recorded in the audit stream.
    #[arg(long, value_name = "ACTOR")]
    pub actor: Option<String>,
}

/// Arguments for `foundation-secrets vault audit`.
#[derive(Debug, Args)]
pub struct VaultAuditArgs {
    /// Path to the local SQLite or Turso vault database file.
    #[arg(
        long,
        value_name = "PATH",
        conflicts_with = "url",
        required_unless_present = "url"
    )]
    pub db: Option<PathBuf>,
    /// Base HTTP or HTTPS URL of a deployed `foundation-secrets` Worker.
    #[arg(
        long,
        value_name = "BASE_URL",
        conflicts_with = "db",
        required_unless_present = "db"
    )]
    pub url: Option<String>,
    /// Validated target vault name.
    #[arg(long, value_name = "NAME")]
    pub vault: String,
    /// Read events with sequence numbers strictly greater than this cursor.
    #[arg(long = "since-seq", default_value_t = 0, value_name = "SEQ")]
    pub since_seq: u64,
    /// Optional maximum number of audit events to return.
    #[arg(long, value_name = "N")]
    pub limit: Option<usize>,
    /// Bearer token and Cloudflare Access flags for remote `--url` requests.
    #[command(flatten)]
    pub remote_auth: RemoteAuthArgs,
}

/// Execute a parsed [`Cli`] command using injected context, configuration, and streams.
///
/// Returns the process exit code on success (0 for standard commands, or the
/// child exit code for `run`).
///
/// # Errors
/// Returns [`SecretsError`] when manifest parsing, vault authorization,
/// sealing, database access, remote HTTP transport, or input/output fails.
#[instrument(skip(cli, ctx, config, stdin, stdout, stderr))]
pub async fn execute_cli<R, W1, W2>(
    cli: Cli,
    ctx: &Ctx,
    config: &CliConfig,
    stdin: &mut R,
    stdout: &mut W1,
    stderr: &mut W2,
) -> Result<u8, SecretsError>
where
    R: Read,
    W1: Write + Send,
    W2: Write + Send,
{
    match cli.command {
        Command::Manifest(args) => match args.command {
            ManifestCommand::Check(check_args) => {
                run_manifest_check(&check_args, stdout)?;
                Ok(0)
            }
        },
        Command::ImportEnv(args) => {
            run_import_env(&args, ctx, config, stdout).await?;
            Ok(0)
        }
        Command::Run(args) => run_child_command(&args, ctx, config, stdout, stderr).await,
        Command::Export(args) => {
            run_export(&args, ctx, config, stdout).await?;
            Ok(0)
        }
        Command::Vault(args) => match args.command {
            VaultCommand::Create(create_args) => {
                run_vault_create(&create_args, ctx, config, stdout).await?;
                Ok(0)
            }
            VaultCommand::List(list_args) => {
                run_vault_list(&list_args, ctx, config, stdout).await?;
                Ok(0)
            }
            VaultCommand::Put(put_args) => {
                run_vault_put(&put_args, ctx, config, stdin, stdout).await?;
                Ok(0)
            }
            VaultCommand::Get(get_args) => {
                run_vault_get(&get_args, ctx, config, stdout).await?;
                Ok(0)
            }
            VaultCommand::BulkPut(bulk_args) => {
                run_vault_bulk_put(&bulk_args, ctx, config, stdout).await?;
                Ok(0)
            }
            VaultCommand::Copy(copy_args) => {
                run_vault_copy(&copy_args, ctx, config, stdout).await?;
                Ok(0)
            }
            VaultCommand::Delete(delete_args) => {
                run_vault_delete(&delete_args, ctx, config, stdout).await?;
                Ok(0)
            }
            VaultCommand::ListSecrets(list_args) => {
                run_vault_list_secrets(&list_args, ctx, config, stdout).await?;
                Ok(0)
            }
            VaultCommand::Audit(audit_args) => {
                run_vault_audit(&audit_args, ctx, config, stdout).await?;
                Ok(0)
            }
        },
    }
}

// ---------------------------------------------------------------------------
// Remote HTTP client (foundation_netio) with bounded streaming & CF Access
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum HttpVerb {
    Get,
    Post,
    Put,
    Delete,
}

struct RemoteHttpClient {
    base_url: String,
    bearer_token: Zeroizing<String>,
    cf_access_headers: Vec<(String, String)>,
    http: DynNetClient,
    max_error_bytes: usize,
    max_response_bytes: usize,
}

static VALTRON_POOL: OnceLock<PoolGuard> = OnceLock::new();

fn ensure_valtron_pool() {
    let _ = VALTRON_POOL.get_or_init(|| initialize_pool(42, None));
}

impl RemoteHttpClient {
    fn from_args(
        base_url: &str,
        auth: &RemoteAuthArgs,
        config: &CliConfig,
    ) -> Result<(Self, Vec<String>), SecretsError> {
        ensure_valtron_pool();
        let trimmed = base_url.trim().trim_end_matches('/');
        if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
            return Err(SecretsError::InvalidRequest(format!(
                "remote --url must start with http:// or https://, got {base_url:?}"
            )));
        }
        let (bearer_token, mut stripped_vars) = resolve_remote_bearer(auth)?;
        let cf_access_headers = build_cf_access_headers(&auth.cf_access);
        for env_name in [
            "CF_ACCESS_CLIENT_ID",
            "CF_ACCESS_CLIENT_SECRET",
            "CF_ACCESS_JWT",
        ] {
            if std::env::var_os(env_name).is_some() {
                stripped_vars.push(env_name.to_string());
            }
        }
        Ok((
            Self {
                base_url: trimmed.to_string(),
                bearer_token,
                cf_access_headers,
                http: HttpClientBuilder::new().build(),
                max_error_bytes: config.max_http_error_bytes,
                max_response_bytes: config.max_http_response_bytes,
            },
            stripped_vars,
        ))
    }

    async fn request_json(
        &self,
        verb: HttpVerb,
        path_and_query: &str,
        body: Option<&str>,
    ) -> Result<(u16, Zeroizing<String>), SecretsError> {
        let url = format!("{}{path_and_query}", self.base_url);
        let mut builder = match verb {
            HttpVerb::Get => PreparedRequestBuilder::get(&url),
            HttpVerb::Post => PreparedRequestBuilder::post(&url),
            HttpVerb::Put => PreparedRequestBuilder::put(&url),
            HttpVerb::Delete => PreparedRequestBuilder::delete(&url),
        }
        .map_err(|err| {
            SecretsError::InvalidRequest(format!("invalid remote URL {url:?}: {err}"))
        })?;

        builder = builder.header(
            SimpleHeader::AUTHORIZATION,
            format!("Bearer {}", self.bearer_token.as_str()),
        );
        for (header_name, header_value) in &self.cf_access_headers {
            builder = builder.header(header_name.clone(), header_value.clone());
        }
        if let Some(payload) = body {
            builder = builder
                .header(SimpleHeader::CONTENT_TYPE, "application/json")
                .body_text(payload);
        }

        let response =
            self.http.send_async(builder.build()).await.map_err(|err| {
                SecretsError::Storage(format!("remote HTTP request failed: {err}"))
            })?;
        let status_usize: usize = response.get_status().into();
        let status = u16::try_from(status_usize).unwrap_or(500);

        if !(200..=299).contains(&status) {
            let err_bytes =
                collect_bytes_bounded(response.take_async_body(), self.max_error_bytes).await;
            let message = extract_remote_error(&err_bytes, status);
            return Err(map_remote_status(status, message));
        }

        let cap = self.max_response_bytes.saturating_add(1);
        let bytes = collect_bytes_bounded(response.take_async_body(), cap).await;
        if bytes.len() > self.max_response_bytes {
            return Err(SecretsError::Storage(format!(
                "remote HTTP response exceeded limit of {} bytes",
                self.max_response_bytes
            )));
        }
        let text = String::from_utf8(bytes).map_err(|err| {
            SecretsError::Serialization(format!("remote HTTP response is not valid UTF-8: {err}"))
        })?;
        Ok((status, Zeroizing::new(text)))
    }
}

fn resolve_remote_bearer(
    auth: &RemoteAuthArgs,
) -> Result<(Zeroizing<String>, Vec<String>), SecretsError> {
    let mut stripped_vars = Vec::new();
    let count = usize::from(auth.owner_token_env.is_some())
        + usize::from(auth.token_env.is_some())
        + usize::from(auth.owner_token.is_some())
        + usize::from(auth.token.is_some());
    if count > 1 {
        return Err(SecretsError::InvalidRequest(
            "pass only one of --owner-token-env, --token-env, --owner-token, or --token"
                .to_string(),
        ));
    }

    if let Some(ref var_name) = auth.owner_token_env {
        let raw = std::env::var(var_name).map_err(|_| {
            SecretsError::Unauthorized(format!("owner token variable {var_name} is not set"))
        })?;
        let trimmed = raw.trim().to_string();
        if trimmed.is_empty() {
            return Err(SecretsError::Unauthorized(format!(
                "owner token variable {var_name} is empty"
            )));
        }
        stripped_vars.push(var_name.clone());
        return Ok((Zeroizing::new(trimmed), stripped_vars));
    }

    if let Some(ref var_name) = auth.token_env {
        let raw = std::env::var(var_name).map_err(|_| {
            SecretsError::Unauthorized(format!("token variable {var_name} is not set"))
        })?;
        let trimmed = raw.trim().to_string();
        if trimmed.is_empty() {
            return Err(SecretsError::Unauthorized(format!(
                "token variable {var_name} is empty"
            )));
        }
        stripped_vars.push(var_name.clone());
        return Ok((Zeroizing::new(trimmed), stripped_vars));
    }

    if let Some(ref raw) = auth.owner_token {
        let trimmed = raw.trim().to_string();
        if trimmed.is_empty() {
            return Err(SecretsError::Unauthorized(
                "owner token must not be empty".to_string(),
            ));
        }
        return Ok((Zeroizing::new(trimmed), stripped_vars));
    }

    if let Some(ref raw) = auth.token {
        let trimmed = raw.trim().to_string();
        if trimmed.is_empty() {
            return Err(SecretsError::Unauthorized(
                "bearer token must not be empty".to_string(),
            ));
        }
        return Ok((Zeroizing::new(trimmed), stripped_vars));
    }

    Err(SecretsError::Unauthorized(
        "remote --url requires --owner-token-env, --token-env, --owner-token, or --token"
            .to_string(),
    ))
}

fn build_cf_access_headers(args: &CloudflareAccessArgs) -> Vec<(String, String)> {
    let mut headers = Vec::new();
    if let Some(client_id) = args
        .cf_access_client_id
        .as_deref()
        .map(str::trim)
        .filter(|val| !val.is_empty())
    {
        headers.push(("CF-Access-Client-Id".to_string(), client_id.to_string()));
    }
    if let Some(client_secret) = args
        .cf_access_client_secret
        .as_deref()
        .map(str::trim)
        .filter(|val| !val.is_empty())
    {
        headers.push((
            "CF-Access-Client-Secret".to_string(),
            client_secret.to_string(),
        ));
    }
    if let Some(jwt) = args
        .cf_access_jwt
        .as_deref()
        .map(str::trim)
        .filter(|val| !val.is_empty())
    {
        headers.push(("Cf-Access-Jwt-Assertion".to_string(), jwt.to_string()));
    }
    headers
}

fn extract_remote_error(bytes: &[u8], status: u16) -> String {
    if let Ok(value) = serde_json::from_slice::<serde_json::Value>(bytes) {
        if let Some(msg) = value.get("error").and_then(serde_json::Value::as_str) {
            return msg.to_string();
        }
    }
    let text = String::from_utf8_lossy(bytes).trim().to_string();
    if text.is_empty() {
        format!("remote server returned HTTP {status}")
    } else {
        format!("remote server returned HTTP {status}: {text}")
    }
}

fn map_remote_status(status: u16, message: String) -> SecretsError {
    match status {
        400 | 404 => SecretsError::InvalidRequest(message),
        401 => SecretsError::Unauthorized(message),
        403 => SecretsError::Forbidden(message),
        409 => SecretsError::VaultAlreadyExists(message),
        _ => SecretsError::Storage(message),
    }
}

// ---------------------------------------------------------------------------
// Manifest & env/json file helpers (read-only on source files)
// ---------------------------------------------------------------------------

fn load_manifest_file(
    path: &Path,
    explicit_format: Option<CliManifestFormat>,
) -> Result<SecretManifest, SecretsError> {
    let format = if let Some(fmt) = explicit_format {
        ManifestFormat::from(fmt)
    } else {
        let ext = path
            .extension()
            .and_then(|value| value.to_str())
            .ok_or_else(|| {
                SecretsError::Manifest(format!(
                    "manifest {} has no file extension; pass --format toml or --format yaml",
                    path.display()
                ))
            })?;
        ManifestFormat::from_extension(ext)?
    };
    let content = std::fs::read_to_string(path).map_err(|err| {
        SecretsError::Manifest(format!("reading manifest {}: {err}", path.display()))
    })?;
    SecretManifest::parse_str(&content, format)
}

fn write_io_err(context: &str, err: &std::io::Error) -> SecretsError {
    SecretsError::Storage(format!("{context}: {err}"))
}

fn detect_import_format(path: &Path, explicit: Option<ImportFormat>) -> ImportFormat {
    if let Some(fmt) = explicit {
        return fmt;
    }
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("json") => ImportFormat::Json,
        _ => ImportFormat::Env,
    }
}

/// Parse a read-only shell `.env` / `.userenv` document into sorted key-value pairs.
///
/// Ignores empty lines and `#` comments, strips optional leading `export `,
/// splits on the first `=`, trims matching outer quotes, and validates each key.
fn parse_env_document(
    content: &str,
    vault_config: &VaultConfig,
) -> Result<BTreeMap<String, Zeroizing<String>>, SecretsError> {
    let mut entries = BTreeMap::new();
    for (idx, raw_line) in content.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let body = strip_export_prefix(trimmed);
        let Some((raw_key, raw_value)) = body.split_once('=') else {
            return Err(SecretsError::InvalidRequest(format!(
                "env file line {line_no} is missing '='"
            )));
        };
        let key = raw_key.trim();
        if key.is_empty() {
            return Err(SecretsError::InvalidRequest(format!(
                "env file line {line_no} has an empty key name"
            )));
        }
        let _ = SecretName::with_config(key, vault_config)?;
        let value = unquote_env_value(raw_value.trim());
        entries.insert(key.to_string(), Zeroizing::new(value));
    }
    if entries.is_empty() {
        return Err(SecretsError::InvalidRequest(
            "input file contains no secret entries".to_string(),
        ));
    }
    Ok(entries)
}

fn strip_export_prefix(line: &str) -> &str {
    if let Some(rest) = line.strip_prefix("export") {
        if rest.starts_with([' ', '\t']) {
            return rest.trim_start();
        }
    }
    line
}

fn unquote_env_value(raw: &str) -> String {
    if raw.len() >= 2 && raw.starts_with('"') && raw.ends_with('"') {
        let inner = &raw[1..raw.len() - 1];
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                match chars.next() {
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some('"') => out.push('"'),
                    Some('\\') | None => out.push('\\'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                }
            } else {
                out.push(ch);
            }
        }
        return out;
    }
    if raw.len() >= 2 && raw.starts_with('\'') && raw.ends_with('\'') {
        return raw[1..raw.len() - 1].to_string();
    }
    raw.to_string()
}

/// Parse a read-only flat JSON object `{"KEY": "VALUE"}` into sorted pairs.
fn parse_json_secret_map(
    content: &str,
    vault_config: &VaultConfig,
) -> Result<BTreeMap<String, Zeroizing<String>>, SecretsError> {
    let raw_obj: serde_json::Map<String, serde_json::Value> = serde_json::from_str(content)
        .map_err(|err| {
            SecretsError::InvalidRequest(format!("JSON secret file must be a flat object: {err}"))
        })?;
    let mut entries = BTreeMap::new();
    for (key, value) in raw_obj {
        let trimmed_key = key.trim();
        if trimmed_key.is_empty() {
            return Err(SecretsError::InvalidRequest(
                "JSON secret file contains an empty key name".to_string(),
            ));
        }
        let _ = SecretName::with_config(trimmed_key, vault_config)?;
        let Some(secret_str) = value.as_str() else {
            return Err(SecretsError::InvalidRequest(format!(
                "JSON secret entry {trimmed_key:?} must be a string"
            )));
        };
        entries.insert(
            trimmed_key.to_string(),
            Zeroizing::new(secret_str.to_string()),
        );
    }
    if entries.is_empty() {
        return Err(SecretsError::InvalidRequest(
            "JSON secret file contains no entries".to_string(),
        ));
    }
    Ok(entries)
}

fn load_bulk_secret_file(
    path: &Path,
    format: ImportFormat,
    vault_config: &VaultConfig,
) -> Result<BTreeMap<String, Zeroizing<String>>, SecretsError> {
    // Open strictly read-only so source files like `~/.userenv` are never modified.
    let content = Zeroizing::new(std::fs::read_to_string(path).map_err(|err| {
        SecretsError::Storage(format!("reading secret file {}: {err}", path.display()))
    })?);
    match format {
        ImportFormat::Env => parse_env_document(&content, vault_config),
        ImportFormat::Json => parse_json_secret_map(&content, vault_config),
    }
}

fn write_secret_free_manifest(
    path: &Path,
    vault_name: &VaultName,
    env_name: &str,
    scope: &SecretScope,
    keys: &[String],
) -> Result<(), SecretsError> {
    use std::fmt::Write as _;

    let trimmed_env = env_name.trim();
    let is_yaml = matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("yaml" | "yml")
    );
    let mut out = String::new();
    out.push_str("# Secret-free manifest generated by foundation-secrets import-env.\n");
    if trimmed_env == "shared" {
        // `SecretManifest` forbids `vault` inside `shared`; emit `vault` at top level.
        if is_yaml {
            let _ = writeln!(out, "vault: \"{}\"", vault_name.as_str());
            let _ = writeln!(out, "shared:");
            for key in keys {
                let _ = writeln!(out, "  {key}: \"{}/{key}\"", scope.as_str());
            }
        } else {
            let _ = writeln!(out, "vault = \"{}\"", vault_name.as_str());
            let _ = writeln!(out);
            let _ = writeln!(out, "[shared]");
            for key in keys {
                let _ = writeln!(out, "{key} = \"{}/{key}\"", scope.as_str());
            }
        }
    } else if is_yaml {
        let _ = writeln!(out, "{trimmed_env}:");
        let _ = writeln!(out, "  vault: \"{}\"", vault_name.as_str());
        for key in keys {
            let _ = writeln!(out, "  {key}: \"{}/{key}\"", scope.as_str());
        }
    } else {
        let _ = writeln!(out, "[{trimmed_env}]");
        let _ = writeln!(out, "vault = \"{}\"", vault_name.as_str());
        for key in keys {
            let _ = writeln!(out, "{key} = \"{}/{key}\"", scope.as_str());
        }
    }
    // Validate the emitted manifest before writing so it is guaranteed parseable.
    let fmt = if is_yaml {
        ManifestFormat::Yaml
    } else {
        ManifestFormat::Toml
    };
    let parsed = SecretManifest::parse_str(&out, fmt)?;
    let _ = parsed.resolve_for_env(trimmed_env)?;
    std::fs::write(path, out).map_err(|err| {
        SecretsError::Storage(format!("writing manifest {}: {err}", path.display()))
    })?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Command handlers
// ---------------------------------------------------------------------------

fn run_manifest_check<W: Write>(
    args: &ManifestCheckArgs,
    stdout: &mut W,
) -> Result<(), SecretsError> {
    let manifest = load_manifest_file(&args.manifest, args.format)?;
    let plan = manifest.resolve_for_env(&args.env)?;
    writeln!(stdout, "vault: {}", plan.vault).map_err(|e| write_io_err("writing output", &e))?;
    writeln!(stdout, "environment: {}", plan.env_name)
        .map_err(|e| write_io_err("writing output", &e))?;
    writeln!(stdout, "mappings ({}):", plan.mappings.len())
        .map_err(|e| write_io_err("writing output", &e))?;
    for (env_var, path) in &plan.mappings {
        writeln!(stdout, "  {env_var} -> {path}")
            .map_err(|e| write_io_err("writing output", &e))?;
    }
    Ok(())
}

async fn open_db_stores(
    db_path: &Path,
    ctx: &Ctx,
    audit_config: AuditStreamConfig,
) -> Result<
    (
        Arc<TursoStorage>,
        Arc<SqlSecretVaultStore<TursoStorage>>,
        Arc<SqlAuditStream<TursoStorage>>,
    ),
    SecretsError,
> {
    let db_str = db_path.to_str().ok_or_else(|| {
        SecretsError::InvalidRequest(format!(
            "database path is not valid UTF-8: {}",
            db_path.display()
        ))
    })?;
    let storage = TursoStorage::open(db_str, ctx.clone())
        .await
        .map_err(|e| SecretsError::Storage(format!("opening database {db_str}: {e}")))?;
    let db = Arc::new(storage);
    let vault_store = Arc::new(SqlSecretVaultStore::new(Arc::clone(&db)));
    vault_store.init_schema().await?;
    let audit = Arc::new(SqlAuditStream::new(Arc::clone(&db), audit_config));
    Ok((db, vault_store, audit))
}

async fn load_sealer_from_args(
    kek_args: &KekSourceArgs,
    kek_id: &str,
    ctx: &Ctx,
    config: &CliConfig,
) -> Result<(Arc<dyn KeySealer>, Option<String>), SecretsError> {
    let env = ctx
        .require_env()
        .map_err(|e| SecretsError::Seal(format!("missing context env: {e}")))?;

    if let Some(ref file_path) = kek_args.kek_file {
        let mut source = SecretFileKek::new(file_path);
        source.kek_id = kek_id.to_string();
        let sealer = source.load(&env).await?;
        return Ok((sealer, None));
    }

    let env_name = kek_args
        .kek_env
        .as_deref()
        .unwrap_or(&config.default_kek_env);
    let mut source = EnvironmentVariableKek::new(env_name, true);
    source.kek_id = kek_id.to_string();
    let sealer = source.load(&env).await?;
    Ok((sealer, Some(env_name.to_string())))
}

async fn load_two_sealers_from_args(
    kek_args: &KekSourceArgs,
    first_kek_id: &str,
    second_kek_id: &str,
    ctx: &Ctx,
    config: &CliConfig,
) -> Result<(Arc<dyn KeySealer>, Arc<dyn KeySealer>), SecretsError> {
    let env = ctx
        .require_env()
        .map_err(|e| SecretsError::Seal(format!("missing context env: {e}")))?;

    if let Some(ref file_path) = kek_args.kek_file {
        let mut first = SecretFileKek::new(file_path);
        first.kek_id = first_kek_id.to_string();
        let mut second = SecretFileKek::new(file_path);
        second.kek_id = second_kek_id.to_string();
        return Ok((first.load(&env).await?, second.load(&env).await?));
    }

    let env_name = kek_args
        .kek_env
        .as_deref()
        .unwrap_or(&config.default_kek_env);
    // Keep the variable intact during the first load, then scrub it on the second load.
    let mut first = EnvironmentVariableKek::new(env_name, false);
    first.kek_id = first_kek_id.to_string();
    let first_sealer = first.load(&env).await?;
    let mut second = EnvironmentVariableKek::new(env_name, true);
    second.kek_id = second_kek_id.to_string();
    let second_sealer = second.load(&env).await?;
    Ok((first_sealer, second_sealer))
}

struct ResolveDbRequest<'a> {
    manifest_path: &'a Path,
    manifest_format: Option<CliManifestFormat>,
    env_name: &'a str,
    db_path: &'a Path,
    kek_args: &'a KekSourceArgs,
    kek_id_override: Option<&'a str>,
    token_env: Option<&'a str>,
    actor_override: Option<&'a str>,
}

async fn resolve_manifest_from_db(
    request: &ResolveDbRequest<'_>,
    ctx: &Ctx,
    config: &CliConfig,
) -> Result<(ResolvedEnv, Vec<String>), SecretsError> {
    let manifest = load_manifest_file(request.manifest_path, request.manifest_format)?;
    let plan = manifest.resolve_for_env(request.env_name)?;

    let (db, vault_store, audit) =
        open_db_stores(request.db_path, ctx, config.audit_stream).await?;
    let Some(vault_record) = vault_store.get_vault(&plan.vault).await? else {
        return Err(SecretsError::VaultNotFound(plan.vault.as_str().to_string()));
    };
    vault_record.check_environment_lock(&plan.env_name)?;

    let effective_kek_id = request
        .kek_id_override
        .unwrap_or(&vault_record.active_kek_id);
    let (sealer, stripped_kek_var) =
        load_sealer_from_args(request.kek_args, effective_kek_id, ctx, config).await?;

    let mut stripped_vars = Vec::new();
    if let Some(var) = stripped_kek_var {
        stripped_vars.push(var);
    }

    let mut vault = SecretVault::new(
        vault_record.name.clone(),
        Arc::clone(&vault_store),
        sealer,
        Arc::clone(&audit),
        ctx.clone(),
    )
    .with_config(config.vault);
    if let Some(env_lock) = vault_record.environment {
        vault = vault.with_environment(env_lock);
    }

    let resolved = if let Some(token_var) = request.token_env {
        let raw_token = take_kek_variable(token_var)?;
        stripped_vars.push(token_var.to_string());
        let policy = SqlTokenPolicyStore::new(Arc::clone(&db));
        resolve_env_in_memory(&manifest, request.env_name, &vault, &policy, &raw_token).await?
    } else {
        let actor = request.actor_override.unwrap_or(&config.default_actor);
        resolve_env_in_memory_as_owner(&manifest, request.env_name, actor, &vault).await?
    };

    Ok((resolved, stripped_vars))
}

async fn resolve_manifest_from_remote(
    manifest_path: &Path,
    manifest_format: Option<CliManifestFormat>,
    env_name: &str,
    base_url: &str,
    remote_auth: &RemoteAuthArgs,
    config: &CliConfig,
) -> Result<(ResolvedEnv, Vec<String>), SecretsError> {
    let manifest = load_manifest_file(manifest_path, manifest_format)?;
    let plan = manifest.resolve_for_env(env_name)?;
    let payload = build_resolve_request_json(&manifest, env_name)?;
    let (client, stripped_vars) = RemoteHttpClient::from_args(base_url, remote_auth, config)?;
    let path = format!("/internal/vaults/{}/secrets/resolve", plan.vault.as_str());
    let (_, body) = client
        .request_json(HttpVerb::Post, &path, Some(&payload))
        .await?;
    let resolved = parse_resolve_response_json(&body)?;
    Ok((resolved, stripped_vars))
}

struct BulkLocalWriteRequest<'a> {
    db_path: &'a Path,
    vault_name: &'a VaultName,
    scope: &'a SecretScope,
    entries: &'a BTreeMap<String, Zeroizing<String>>,
    tags: &'a BTreeSet<String>,
    kek_id_override: Option<&'a str>,
    kek_args: &'a KekSourceArgs,
    actor_override: Option<&'a str>,
}

async fn store_bulk_entries_local(
    request: &BulkLocalWriteRequest<'_>,
    ctx: &Ctx,
    config: &CliConfig,
) -> Result<Option<String>, SecretsError> {
    let (_, vault_store, audit) = open_db_stores(request.db_path, ctx, config.audit_stream).await?;
    let Some(vault_record) = vault_store.get_vault(request.vault_name).await? else {
        return Err(SecretsError::VaultNotFound(
            request.vault_name.as_str().to_string(),
        ));
    };
    let effective_kek_id = request
        .kek_id_override
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .unwrap_or(&vault_record.active_kek_id);
    let (sealer, _) =
        load_sealer_from_args(request.kek_args, effective_kek_id, ctx, config).await?;
    let env_lock = vault_record.environment.clone();
    let mut vault = SecretVault::new(
        request.vault_name.clone(),
        vault_store,
        sealer,
        audit,
        ctx.clone(),
    )
    .with_config(config.vault);
    if let Some(lock) = vault_record.environment {
        vault = vault.with_environment(lock);
    }
    let actor = request.actor_override.unwrap_or(&config.default_actor);
    for (key, value) in request.entries {
        let secret_name = SecretName::with_config(key, &config.vault)?;
        let secret_value = SecretValue::new(value.as_str());
        let _ = vault
            .put_secret_with_tags(
                actor,
                request.scope,
                &secret_name,
                &secret_value,
                request.tags.clone(),
            )
            .await?;
    }
    Ok(env_lock)
}

async fn store_bulk_entries_remote(
    base_url: &str,
    remote_auth: &RemoteAuthArgs,
    vault_name: &VaultName,
    scope: &SecretScope,
    entries: &BTreeMap<String, Zeroizing<String>>,
    tags: &BTreeSet<String>,
    config: &CliConfig,
) -> Result<(), SecretsError> {
    let (client, _) = RemoteHttpClient::from_args(base_url, remote_auth, config)?;
    let bulk_path = format!("/internal/vaults/{}/secrets/bulk", vault_name.as_str());
    let mut secret_map = serde_json::Map::with_capacity(entries.len());
    for (key, value) in entries {
        secret_map.insert(key.clone(), serde_json::Value::String(value.to_string()));
    }
    let bulk_body = Zeroizing::new(
        json!({
            "scope": scope.as_str(),
            "tags": tags,
            "secrets": secret_map,
        })
        .to_string(),
    );
    match client
        .request_json(HttpVerb::Post, &bulk_path, Some(bulk_body.as_str()))
        .await
    {
        Ok(_) => Ok(()),
        Err(SecretsError::InvalidRequest(msg)) if msg.contains("route not found") => {
            // Fall back to individual PUT calls when talking to a server without `/bulk`.
            for (key, value) in entries {
                let put_path = format!(
                    "/internal/vaults/{}/secrets/{}/{}",
                    vault_name.as_str(),
                    scope.as_str(),
                    key
                );
                let put_body = Zeroizing::new(
                    json!({
                        "value": value.as_str(),
                        "tags": tags,
                    })
                    .to_string(),
                );
                let _ = client
                    .request_json(HttpVerb::Put, &put_path, Some(put_body.as_str()))
                    .await?;
            }
            Ok(())
        }
        Err(err) => Err(err),
    }
}

async fn fetch_remote_vault_environment(
    base_url: &str,
    remote_auth: &RemoteAuthArgs,
    vault_name: &VaultName,
    config: &CliConfig,
) -> Option<String> {
    let Ok((client, _)) = RemoteHttpClient::from_args(base_url, remote_auth, config) else {
        return None;
    };
    let Ok((_, resp_text)) = client
        .request_json(HttpVerb::Get, "/internal/vaults", None)
        .await
    else {
        return None;
    };
    let Ok(parsed) = serde_json::from_str::<ListVaultsRemoteResponse>(&resp_text) else {
        return None;
    };
    parsed
        .vaults
        .into_iter()
        .find(|record| record.name == *vault_name)
        .and_then(|record| record.environment)
}

async fn run_import_env<W: Write>(
    args: &ImportEnvArgs,
    ctx: &Ctx,
    config: &CliConfig,
    stdout: &mut W,
) -> Result<(), SecretsError> {
    let vault_name = VaultName::new(args.vault.trim())?;
    let scope = SecretScope::with_config(args.scope.trim(), &config.vault)?;
    let format = detect_import_format(&args.file, args.format);
    let entries = load_bulk_secret_file(&args.file, format, &config.vault)?;
    let tags: BTreeSet<String> = args
        .tags
        .iter()
        .map(|tag| tag.trim().to_string())
        .filter(|tag| !tag.is_empty())
        .collect();

    let local_env_lock = if let Some(ref db_path) = args.db {
        let write_req = BulkLocalWriteRequest {
            db_path,
            vault_name: &vault_name,
            scope: &scope,
            entries: &entries,
            tags: &tags,
            kek_id_override: args.kek_id.as_deref(),
            kek_args: &args.kek,
            actor_override: args.actor.as_deref(),
        };
        store_bulk_entries_local(&write_req, ctx, config).await?
    } else if let Some(ref base_url) = args.url {
        store_bulk_entries_remote(
            base_url,
            &args.remote_auth,
            &vault_name,
            &scope,
            &entries,
            &tags,
            config,
        )
        .await?;
        if args.emit_manifest.is_some()
            && args
                .environment
                .as_deref()
                .is_none_or(|env| env.trim().is_empty())
        {
            fetch_remote_vault_environment(base_url, &args.remote_auth, &vault_name, config).await
        } else {
            None
        }
    } else {
        return Err(SecretsError::InvalidRequest(
            "pass either --db or --url".to_string(),
        ));
    };

    let keys: Vec<String> = entries.keys().cloned().collect();
    if let Some(ref manifest_path) = args.emit_manifest {
        let env_section = args
            .environment
            .as_deref()
            .map(str::trim)
            .filter(|env| !env.is_empty())
            .or(local_env_lock.as_deref())
            .unwrap_or("default");
        write_secret_free_manifest(manifest_path, &vault_name, env_section, &scope, &keys)?;
    }

    writeln!(
        stdout,
        "imported {} secrets into {}/{}: {}",
        keys.len(),
        vault_name,
        scope,
        keys.join(", ")
    )
    .map_err(|e| write_io_err("writing output", &e))?;
    if let Some(ref manifest_path) = args.emit_manifest {
        writeln!(stdout, "emitted manifest {}", manifest_path.display())
            .map_err(|e| write_io_err("writing output", &e))?;
    }
    Ok(())
}

async fn run_vault_bulk_put<W: Write>(
    args: &VaultBulkPutArgs,
    ctx: &Ctx,
    config: &CliConfig,
    stdout: &mut W,
) -> Result<(), SecretsError> {
    let vault_name = VaultName::new(args.vault.trim())?;
    let scope = SecretScope::with_config(args.scope.trim(), &config.vault)?;
    let entries = load_bulk_secret_file(&args.file, ImportFormat::Json, &config.vault)?;
    let tags: BTreeSet<String> = args
        .tags
        .iter()
        .map(|tag| tag.trim().to_string())
        .filter(|tag| !tag.is_empty())
        .collect();

    if let Some(ref db_path) = args.db {
        let write_req = BulkLocalWriteRequest {
            db_path,
            vault_name: &vault_name,
            scope: &scope,
            entries: &entries,
            tags: &tags,
            kek_id_override: args.kek_id.as_deref(),
            kek_args: &args.kek,
            actor_override: args.actor.as_deref(),
        };
        let _ = store_bulk_entries_local(&write_req, ctx, config).await?;
    } else if let Some(ref base_url) = args.url {
        store_bulk_entries_remote(
            base_url,
            &args.remote_auth,
            &vault_name,
            &scope,
            &entries,
            &tags,
            config,
        )
        .await?;
    } else {
        return Err(SecretsError::InvalidRequest(
            "pass either --db or --url".to_string(),
        ));
    }

    let keys: Vec<&str> = entries.keys().map(String::as_str).collect();
    writeln!(
        stdout,
        "stored {} secrets in {}/{}: {}",
        keys.len(),
        vault_name,
        scope,
        keys.join(", ")
    )
    .map_err(|e| write_io_err("writing output", &e))?;
    Ok(())
}

#[allow(clippy::too_many_lines)]
async fn run_child_command<W1, W2>(
    args: &RunArgs,
    ctx: &Ctx,
    config: &CliConfig,
    stdout: &mut W1,
    stderr: &mut W2,
) -> Result<u8, SecretsError>
where
    W1: Write + Send,
    W2: Write + Send,
{
    let Some((program, program_args)) = args.command.split_first() else {
        return Err(SecretsError::InvalidRequest(
            "run requires a child command to execute".to_string(),
        ));
    };

    let (resolved, stripped_vars) = if let Some(ref db_path) = args.db {
        let request = ResolveDbRequest {
            manifest_path: &args.manifest,
            manifest_format: args.manifest_format,
            env_name: &args.env,
            db_path,
            kek_args: &args.kek,
            kek_id_override: args.kek_id.as_deref(),
            token_env: args.remote_auth.token_env.as_deref(),
            actor_override: args.actor.as_deref(),
        };
        resolve_manifest_from_db(&request, ctx, config).await?
    } else if let Some(ref base_url) = args.url {
        resolve_manifest_from_remote(
            &args.manifest,
            args.manifest_format,
            &args.env,
            base_url,
            &args.remote_auth,
            config,
        )
        .await?
    } else {
        return Err(SecretsError::InvalidRequest(
            "pass either --db or --url".to_string(),
        ));
    };

    let mut command = ProcessCommand::new(program);
    command.args(program_args);
    for var in &stripped_vars {
        command.env_remove(var);
    }
    apply_to_command(&mut command, &resolved);
    command
        .stdin(Stdio::inherit())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = command.spawn().map_err(|err| {
        SecretsError::Storage(format!("spawning child command {program:?}: {err}"))
    })?;

    let child_stdout = child.stdout.take();
    let child_stderr = child.stderr.take();

    let mut stdout_redactor = (!args.no_redact).then(|| {
        let mut redactor = StreamingRedactor::new(config.redactor.clone());
        for (_, value) in resolved.iter() {
            redactor.register_secret(value.as_bytes());
        }
        redactor
    });
    let mut stderr_redactor = (!args.no_redact).then(|| {
        let mut redactor = StreamingRedactor::new(config.redactor.clone());
        for (_, value) in resolved.iter() {
            redactor.register_secret(value.as_bytes());
        }
        redactor
    });

    let chunk_size = config.stream_chunk_bytes.max(1);
    let (stdout_res, stderr_res) = std::thread::scope(|scope| {
        let stderr_handle = scope.spawn(move || {
            if let Some(reader) = child_stderr {
                stream_pipe(reader, stderr, stderr_redactor.as_mut(), chunk_size)
            } else {
                Ok(())
            }
        });
        let stdout_result = if let Some(reader) = child_stdout {
            stream_pipe(reader, stdout, stdout_redactor.as_mut(), chunk_size)
        } else {
            Ok(())
        };
        let stderr_result = stderr_handle.join().unwrap_or_else(|_| {
            Err(SecretsError::Storage(
                "stderr streaming thread panicked".to_string(),
            ))
        });
        (stdout_result, stderr_result)
    });

    let status = child
        .wait()
        .map_err(|err| SecretsError::Storage(format!("waiting for child process: {err}")))?;
    stdout_res?;
    stderr_res?;

    Ok(exit_status_code(status))
}

fn stream_pipe<R: Read, W: Write>(
    mut reader: R,
    writer: &mut W,
    mut redactor: Option<&mut StreamingRedactor>,
    chunk_size: usize,
) -> Result<(), SecretsError> {
    let mut buffer = Zeroizing::new(vec![0u8; chunk_size]);
    loop {
        let bytes_read = reader
            .read(&mut buffer)
            .map_err(|e| write_io_err("reading child stream", &e))?;
        if bytes_read == 0 {
            break;
        }
        let chunk = &buffer[..bytes_read];
        if let Some(ref mut active_redactor) = redactor {
            let clean = active_redactor.push_chunk(chunk);
            if !clean.is_empty() {
                writer
                    .write_all(&clean)
                    .map_err(|e| write_io_err("writing redacted output", &e))?;
                writer
                    .flush()
                    .map_err(|e| write_io_err("flushing redacted output", &e))?;
            }
        } else {
            writer
                .write_all(chunk)
                .map_err(|e| write_io_err("writing child output", &e))?;
            writer
                .flush()
                .map_err(|e| write_io_err("flushing child output", &e))?;
        }
    }
    if let Some(active_redactor) = redactor {
        let tail = active_redactor.finish();
        if !tail.is_empty() {
            writer
                .write_all(&tail)
                .map_err(|e| write_io_err("writing redacted tail", &e))?;
            writer
                .flush()
                .map_err(|e| write_io_err("flushing redacted tail", &e))?;
        }
    }
    Ok(())
}

fn exit_status_code(status: ExitStatus) -> u8 {
    if let Some(code) = status.code() {
        return u8::try_from(code).unwrap_or(1);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt as _;
        if let Some(signal) = status.signal() {
            let code = 128i32.saturating_add(signal);
            return u8::try_from(code).unwrap_or(1);
        }
    }
    1
}

async fn run_export<W: Write>(
    args: &ExportArgs,
    ctx: &Ctx,
    config: &CliConfig,
    stdout: &mut W,
) -> Result<(), SecretsError> {
    let (resolved, _) = if let Some(ref db_path) = args.db {
        let request = ResolveDbRequest {
            manifest_path: &args.manifest,
            manifest_format: args.manifest_format,
            env_name: &args.env,
            db_path,
            kek_args: &args.kek,
            kek_id_override: args.kek_id.as_deref(),
            token_env: args.remote_auth.token_env.as_deref(),
            actor_override: args.actor.as_deref(),
        };
        resolve_manifest_from_db(&request, ctx, config).await?
    } else if let Some(ref base_url) = args.url {
        resolve_manifest_from_remote(
            &args.manifest,
            args.manifest_format,
            &args.env,
            base_url,
            &args.remote_auth,
            config,
        )
        .await?
    } else {
        return Err(SecretsError::InvalidRequest(
            "pass either --db or --url".to_string(),
        ));
    };

    let payload = match args.format {
        ExportFormat::WranglerBulk | ExportFormat::Json => resolved.to_wrangler_bulk_json()?,
    };
    writeln!(stdout, "{}", payload.as_str())
        .map_err(|e| write_io_err("writing export payload", &e))?;
    Ok(())
}

#[derive(Deserialize)]
struct CreateVaultRemoteResponse {
    vault: VaultRecord,
    table_name: String,
}

async fn run_vault_create<W: Write>(
    args: &VaultCreateArgs,
    ctx: &Ctx,
    config: &CliConfig,
    stdout: &mut W,
) -> Result<(), SecretsError> {
    let vault_name = VaultName::new(args.vault.trim())?;
    if let Some(ref base_url) = args.url {
        let (client, _) = RemoteHttpClient::from_args(base_url, &args.remote_auth, config)?;
        let body = json!({
            "name": vault_name.as_str(),
            "environment": args.environment,
            "active_kek_id": args.kek_id,
        })
        .to_string();
        let (_, resp_text) = client
            .request_json(HttpVerb::Post, "/internal/vaults", Some(&body))
            .await?;
        let parsed: CreateVaultRemoteResponse = serde_json::from_str(&resp_text).map_err(|e| {
            SecretsError::Serialization(format!("decoding remote create vault response: {e}"))
        })?;
        writeln!(
            stdout,
            "created vault {} (table={}, environment={}, active_kek_id={})",
            parsed.vault.name,
            parsed.table_name,
            parsed.vault.environment.as_deref().unwrap_or("none"),
            parsed.vault.active_kek_id
        )
        .map_err(|e| write_io_err("writing output", &e))?;
        return Ok(());
    }

    let Some(ref db_path) = args.db else {
        return Err(SecretsError::InvalidRequest(
            "pass either --db or --url".to_string(),
        ));
    };
    let kek_id = args.kek_id.as_deref().ok_or_else(|| {
        SecretsError::InvalidRequest("--kek-id is required for local vault creation".to_string())
    })?;
    let (_, vault_store, audit) = open_db_stores(db_path, ctx, config.audit_stream).await?;
    let manager =
        SecretVaultManager::new(vault_store, audit, ctx.clone()).with_config(config.vault);
    let actor = args.actor.as_deref().unwrap_or(&config.default_actor);
    let record = manager
        .create_vault(
            actor,
            vault_name,
            args.environment.clone(),
            Some(kek_id.to_string()),
        )
        .await?;
    writeln!(
        stdout,
        "created vault {} (table={}, environment={}, active_kek_id={})",
        record.name,
        record.name.sql_table_name(),
        record.environment.as_deref().unwrap_or("none"),
        record.active_kek_id
    )
    .map_err(|e| write_io_err("writing output", &e))?;
    Ok(())
}

#[derive(Deserialize)]
struct ListVaultsRemoteResponse {
    vaults: Vec<VaultRecord>,
}

async fn run_vault_list<W: Write>(
    args: &VaultListArgs,
    ctx: &Ctx,
    config: &CliConfig,
    stdout: &mut W,
) -> Result<(), SecretsError> {
    let vaults = if let Some(ref base_url) = args.url {
        let (client, _) = RemoteHttpClient::from_args(base_url, &args.remote_auth, config)?;
        let (_, resp_text) = client
            .request_json(HttpVerb::Get, "/internal/vaults", None)
            .await?;
        let parsed: ListVaultsRemoteResponse = serde_json::from_str(&resp_text).map_err(|e| {
            SecretsError::Serialization(format!("decoding remote list vaults response: {e}"))
        })?;
        parsed.vaults
    } else if let Some(ref db_path) = args.db {
        let (_, vault_store, _) =
            open_db_stores(db_path, ctx, AuditStreamConfig::default()).await?;
        vault_store.list_vaults().await?
    } else {
        return Err(SecretsError::InvalidRequest(
            "pass either --db or --url".to_string(),
        ));
    };

    if vaults.is_empty() {
        writeln!(stdout, "no vaults registered").map_err(|e| write_io_err("writing output", &e))?;
        return Ok(());
    }
    for record in vaults {
        writeln!(
            stdout,
            "{}\tenvironment={}\tactive_kek_id={}\ttable={}",
            record.name,
            record.environment.as_deref().unwrap_or("none"),
            record.active_kek_id,
            record.name.sql_table_name()
        )
        .map_err(|e| write_io_err("writing output", &e))?;
    }
    Ok(())
}

fn read_secret_input<R: Read>(
    source: &ValueSourceArgs,
    stdin: &mut R,
) -> Result<SecretValue, SecretsError> {
    if source.value_stdin {
        let mut raw = Zeroizing::new(String::new());
        stdin
            .read_to_string(&mut raw)
            .map_err(|e| write_io_err("reading secret from standard input", &e))?;
        if raw.ends_with('\n') {
            raw.pop();
            if raw.ends_with('\r') {
                raw.pop();
            }
        }
        if raw.is_empty() {
            return Err(SecretsError::InvalidRequest(
                "secret value from standard input is empty".to_string(),
            ));
        }
        return Ok(SecretValue::new(raw.as_str()));
    }

    if let Some(ref var_name) = source.value_env {
        let raw = std::env::var(var_name).map_err(|_| {
            SecretsError::InvalidRequest(format!("environment variable {var_name} is not set"))
        })?;
        let wrapped = Zeroizing::new(raw);
        if wrapped.is_empty() {
            return Err(SecretsError::InvalidRequest(format!(
                "environment variable {var_name} is empty"
            )));
        }
        return Ok(SecretValue::new(wrapped.as_str()));
    }

    Err(SecretsError::InvalidRequest(
        "pass --value-stdin or --value-env <VAR>".to_string(),
    ))
}

#[derive(Deserialize)]
struct PutSecretRemoteResponse {
    meta: SecretEntryMeta,
}

async fn run_vault_put<R: Read, W: Write>(
    args: &VaultPutArgs,
    ctx: &Ctx,
    config: &CliConfig,
    stdin: &mut R,
    stdout: &mut W,
) -> Result<(), SecretsError> {
    let vault_name = VaultName::new(args.vault.trim())?;
    let scope = SecretScope::with_config(args.scope.trim(), &config.vault)?;
    let name = SecretName::with_config(args.name.trim(), &config.vault)?;
    let secret_value = read_secret_input(&args.value_source, stdin)?;
    let tags: BTreeSet<String> = args
        .tags
        .iter()
        .map(|tag| tag.trim().to_string())
        .filter(|tag| !tag.is_empty())
        .collect();

    let meta = if let Some(ref base_url) = args.url {
        let (client, _) = RemoteHttpClient::from_args(base_url, &args.remote_auth, config)?;
        let path = format!(
            "/internal/vaults/{}/secrets/{}/{}",
            vault_name.as_str(),
            scope.as_str(),
            name.as_str()
        );
        let body = Zeroizing::new(
            json!({
                "value": secret_value.expose(),
                "tags": tags,
            })
            .to_string(),
        );
        let (_, resp_text) = client
            .request_json(HttpVerb::Put, &path, Some(body.as_str()))
            .await?;
        let parsed: PutSecretRemoteResponse = serde_json::from_str(&resp_text).map_err(|e| {
            SecretsError::Serialization(format!("decoding remote put response: {e}"))
        })?;
        parsed.meta
    } else if let Some(ref db_path) = args.db {
        let (_, vault_store, audit) = open_db_stores(db_path, ctx, config.audit_stream).await?;
        let Some(vault_record) = vault_store.get_vault(&vault_name).await? else {
            return Err(SecretsError::VaultNotFound(vault_name.as_str().to_string()));
        };
        let kek_id = args
            .kek_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .ok_or_else(|| SecretsError::InvalidRequest("kek-id must not be empty".to_string()))?;
        let (sealer, _) = load_sealer_from_args(&args.kek, kek_id, ctx, config).await?;
        let mut vault = SecretVault::new(vault_name, vault_store, sealer, audit, ctx.clone())
            .with_config(config.vault);
        if let Some(env_lock) = vault_record.environment {
            vault = vault.with_environment(env_lock);
        }
        let actor = args.actor.as_deref().unwrap_or(&config.default_actor);
        vault
            .put_secret_with_tags(actor, &scope, &name, &secret_value, tags)
            .await?
    } else {
        return Err(SecretsError::InvalidRequest(
            "pass either --db or --url".to_string(),
        ));
    };

    let tags_display: Vec<&str> = meta.tags.iter().map(String::as_str).collect();
    writeln!(
        stdout,
        "stored {}/{}/{} (version={}, kek_id={}, tags=[{}])",
        meta.vault,
        meta.scope,
        meta.name,
        meta.version,
        meta.kek_id,
        tags_display.join(",")
    )
    .map_err(|e| write_io_err("writing output", &e))?;
    Ok(())
}

#[derive(Deserialize)]
struct GetSecretRemoteResponse {
    value: String,
}

async fn run_vault_get<W: Write>(
    args: &VaultGetArgs,
    ctx: &Ctx,
    config: &CliConfig,
    stdout: &mut W,
) -> Result<(), SecretsError> {
    let vault_name = VaultName::new(args.vault.trim())?;
    let scope = SecretScope::with_config(args.scope.trim(), &config.vault)?;
    let name = SecretName::with_config(args.name.trim(), &config.vault)?;

    let secret_value: Zeroizing<String> = if let Some(ref base_url) = args.url {
        let (client, _) = RemoteHttpClient::from_args(base_url, &args.remote_auth, config)?;
        let path = format!(
            "/internal/vaults/{}/secrets/{}/{}",
            vault_name.as_str(),
            scope.as_str(),
            name.as_str()
        );
        let (_, resp_text) = client.request_json(HttpVerb::Get, &path, None).await?;
        let parsed: GetSecretRemoteResponse = serde_json::from_str(&resp_text).map_err(|e| {
            SecretsError::Serialization(format!("decoding remote get response: {e}"))
        })?;
        Zeroizing::new(parsed.value)
    } else if let Some(ref db_path) = args.db {
        let (db, vault_store, audit) = open_db_stores(db_path, ctx, config.audit_stream).await?;
        let Some(vault_record) = vault_store.get_vault(&vault_name).await? else {
            return Err(SecretsError::VaultNotFound(vault_name.as_str().to_string()));
        };
        let effective_kek_id = args
            .kek_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .unwrap_or(&vault_record.active_kek_id);
        let (sealer, _) = load_sealer_from_args(&args.kek, effective_kek_id, ctx, config).await?;
        let mut vault =
            SecretVault::new(vault_name.clone(), vault_store, sealer, audit, ctx.clone())
                .with_config(config.vault);
        if let Some(env_lock) = vault_record.environment {
            vault = vault.with_environment(env_lock);
        }
        let actor = if let Some(ref token_var) = args.remote_auth.token_env {
            let raw_token = take_kek_variable(token_var)?;
            let policy = SqlTokenPolicyStore::new(Arc::clone(&db));
            let record = crate::access::TokenPolicyStore::authorize(
                &policy,
                &raw_token,
                &vault_name,
                scope.as_str(),
            )
            .await?;
            record.subject
        } else {
            args.actor
                .clone()
                .unwrap_or_else(|| config.default_actor.clone())
        };
        vault
            .get_secret(&actor, &scope, &name)
            .await?
            .into_zeroizing()
    } else {
        return Err(SecretsError::InvalidRequest(
            "pass either --db or --url".to_string(),
        ));
    };

    if args.json {
        let encoded = Zeroizing::new(
            json!({
                "vault": vault_name.as_str(),
                "scope": scope.as_str(),
                "name": name.as_str(),
                "value": secret_value.as_str(),
            })
            .to_string(),
        );
        writeln!(stdout, "{}", encoded.as_str())
            .map_err(|e| write_io_err("writing secret JSON output", &e))?;
    } else {
        writeln!(stdout, "{}", secret_value.as_str())
            .map_err(|e| write_io_err("writing secret output", &e))?;
    }
    Ok(())
}

#[derive(Deserialize)]
struct ListScopeRemoteResponse {
    secrets: Vec<SecretEntryMeta>,
}

#[allow(clippy::too_many_lines)]
async fn run_vault_copy<W: Write>(
    args: &VaultCopyArgs,
    ctx: &Ctx,
    config: &CliConfig,
    stdout: &mut W,
) -> Result<(), SecretsError> {
    let from_vault = VaultName::new(args.from_vault.trim())?;
    let to_vault = VaultName::new(args.to_vault.trim())?;
    let from_scope = SecretScope::with_config(args.from_scope.trim(), &config.vault)?;
    let to_scope_raw = args
        .to_scope
        .as_deref()
        .map(str::trim)
        .filter(|scope| !scope.is_empty())
        .unwrap_or(from_scope.as_str());
    let to_scope = SecretScope::with_config(to_scope_raw, &config.vault)?;

    if from_vault == to_vault && from_scope == to_scope {
        return Err(SecretsError::InvalidRequest(
            "source and destination vault/scope must differ".to_string(),
        ));
    }

    let copied_keys: Vec<String> = if let Some(ref base_url) = args.url {
        let (client, _) = RemoteHttpClient::from_args(base_url, &args.remote_auth, config)?;
        let src_list_path = format!(
            "/internal/vaults/{}/secrets/{}",
            from_vault.as_str(),
            from_scope.as_str()
        );
        let (_, src_list_text) = client
            .request_json(HttpVerb::Get, &src_list_path, None)
            .await?;
        let src_list: ListScopeRemoteResponse = serde_json::from_str(&src_list_text)
            .map_err(|e| SecretsError::Serialization(format!("decoding source scope list: {e}")))?;
        let src_tags_by_name: BTreeMap<String, BTreeSet<String>> = src_list
            .secrets
            .iter()
            .map(|meta| (meta.name.as_str().to_string(), meta.tags.clone()))
            .collect();

        let target_names: Vec<SecretName> = if args.selection.all_in_scope {
            if src_list.secrets.is_empty() {
                return Err(SecretsError::InvalidRequest(format!(
                    "source scope {from_vault}/{from_scope} contains no secrets"
                )));
            }
            src_list
                .secrets
                .iter()
                .map(|meta| SecretName::with_config(meta.name.as_str(), &config.vault))
                .collect::<Result<Vec<_>, _>>()?
        } else {
            args.selection
                .names
                .iter()
                .map(|raw| SecretName::with_config(raw.trim(), &config.vault))
                .collect::<Result<Vec<_>, _>>()?
        };

        if !args.overwrite {
            let dst_list_path = format!(
                "/internal/vaults/{}/secrets/{}",
                to_vault.as_str(),
                to_scope.as_str()
            );
            let (_, dst_list_text) = client
                .request_json(HttpVerb::Get, &dst_list_path, None)
                .await?;
            let dst_list: ListScopeRemoteResponse =
                serde_json::from_str(&dst_list_text).map_err(|e| {
                    SecretsError::Serialization(format!("decoding destination scope list: {e}"))
                })?;
            let existing: BTreeSet<&str> = dst_list
                .secrets
                .iter()
                .map(|meta| meta.name.as_str())
                .collect();
            for key in &target_names {
                if existing.contains(key.as_str()) {
                    return Err(SecretsError::InvalidRequest(format!(
                        "destination secret {to_vault}/{to_scope}/{key} already exists; pass --overwrite to replace"
                    )));
                }
            }
        }

        let mut copied = Vec::with_capacity(target_names.len());
        for key in target_names {
            let get_path = format!(
                "/internal/vaults/{}/secrets/{}/{}",
                from_vault.as_str(),
                from_scope.as_str(),
                key.as_str()
            );
            let (_, get_text) = client.request_json(HttpVerb::Get, &get_path, None).await?;
            let got: GetSecretRemoteResponse = serde_json::from_str(&get_text)
                .map_err(|e| SecretsError::Serialization(format!("decoding copied secret: {e}")))?;
            let secret_val = Zeroizing::new(got.value);
            let tags = src_tags_by_name
                .get(key.as_str())
                .cloned()
                .unwrap_or_default();
            let put_path = format!(
                "/internal/vaults/{}/secrets/{}/{}",
                to_vault.as_str(),
                to_scope.as_str(),
                key.as_str()
            );
            let put_body = Zeroizing::new(
                json!({
                    "value": secret_val.as_str(),
                    "tags": tags,
                })
                .to_string(),
            );
            let _ = client
                .request_json(HttpVerb::Put, &put_path, Some(put_body.as_str()))
                .await?;
            copied.push(key.as_str().to_string());
        }
        copied
    } else if let Some(ref db_path) = args.db {
        let (_, vault_store, audit) = open_db_stores(db_path, ctx, config.audit_stream).await?;
        let Some(src_record) = vault_store.get_vault(&from_vault).await? else {
            return Err(SecretsError::VaultNotFound(from_vault.as_str().to_string()));
        };
        let Some(dst_record) = vault_store.get_vault(&to_vault).await? else {
            return Err(SecretsError::VaultNotFound(to_vault.as_str().to_string()));
        };
        let src_kek_id = args
            .kek_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .unwrap_or(&src_record.active_kek_id);
        let dst_kek_id = args
            .kek_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .unwrap_or(&dst_record.active_kek_id);
        let (src_sealer, dst_sealer) = if src_kek_id == dst_kek_id {
            let (sealer, _) = load_sealer_from_args(&args.kek, src_kek_id, ctx, config).await?;
            (Arc::clone(&sealer), sealer)
        } else {
            load_two_sealers_from_args(&args.kek, src_kek_id, dst_kek_id, ctx, config).await?
        };

        let src_items = vault_store
            .list_records_in_scope(&from_vault, &from_scope)
            .await?;
        let src_tags_by_name: BTreeMap<String, BTreeSet<String>> = src_items
            .iter()
            .map(|meta| (meta.name.as_str().to_string(), meta.tags.clone()))
            .collect();

        let target_names: Vec<SecretName> = if args.selection.all_in_scope {
            if src_items.is_empty() {
                return Err(SecretsError::InvalidRequest(format!(
                    "source scope {from_vault}/{from_scope} contains no secrets"
                )));
            }
            src_items
                .iter()
                .map(|meta| SecretName::with_config(meta.name.as_str(), &config.vault))
                .collect::<Result<Vec<_>, _>>()?
        } else {
            args.selection
                .names
                .iter()
                .map(|raw| SecretName::with_config(raw.trim(), &config.vault))
                .collect::<Result<Vec<_>, _>>()?
        };

        if !args.overwrite {
            let dst_existing = vault_store
                .list_records_in_scope(&to_vault, &to_scope)
                .await?;
            let existing_set: BTreeSet<&str> =
                dst_existing.iter().map(|meta| meta.name.as_str()).collect();
            for key in &target_names {
                if existing_set.contains(key.as_str()) {
                    return Err(SecretsError::InvalidRequest(format!(
                        "destination secret {to_vault}/{to_scope}/{key} already exists; pass --overwrite to replace"
                    )));
                }
            }
        }

        let mut src_vault_handle = SecretVault::new(
            from_vault.clone(),
            Arc::clone(&vault_store),
            src_sealer,
            Arc::clone(&audit),
            ctx.clone(),
        )
        .with_config(config.vault);
        if let Some(lock) = src_record.environment {
            src_vault_handle = src_vault_handle.with_environment(lock);
        }
        let mut dst_vault_handle = SecretVault::new(
            to_vault.clone(),
            Arc::clone(&vault_store),
            dst_sealer,
            Arc::clone(&audit),
            ctx.clone(),
        )
        .with_config(config.vault);
        if let Some(lock) = dst_record.environment {
            dst_vault_handle = dst_vault_handle.with_environment(lock);
        }

        let actor = args.actor.as_deref().unwrap_or(&config.default_actor);
        let mut copied = Vec::with_capacity(target_names.len());
        for key in target_names {
            let secret_value = src_vault_handle
                .get_secret(actor, &from_scope, &key)
                .await?;
            let tags = src_tags_by_name
                .get(key.as_str())
                .cloned()
                .unwrap_or_default();
            let _ = dst_vault_handle
                .put_secret_with_tags(actor, &to_scope, &key, &secret_value, tags)
                .await?;
            copied.push(key.as_str().to_string());
        }
        copied
    } else {
        return Err(SecretsError::InvalidRequest(
            "pass either --db or --url".to_string(),
        ));
    };

    writeln!(
        stdout,
        "copied {} secrets from {}/{} to {}/{}: {}",
        copied_keys.len(),
        from_vault,
        from_scope,
        to_vault,
        to_scope,
        copied_keys.join(", ")
    )
    .map_err(|e| write_io_err("writing output", &e))?;
    Ok(())
}

#[derive(Deserialize)]
struct DeleteSecretRemoteResponse {
    deleted: bool,
}

async fn run_vault_delete<W: Write>(
    args: &VaultDeleteArgs,
    ctx: &Ctx,
    config: &CliConfig,
    stdout: &mut W,
) -> Result<(), SecretsError> {
    let vault_name = VaultName::new(args.vault.trim())?;
    let scope = SecretScope::with_config(args.scope.trim(), &config.vault)?;
    let name = SecretName::with_config(args.name.trim(), &config.vault)?;

    let deleted = if let Some(ref base_url) = args.url {
        let (client, _) = RemoteHttpClient::from_args(base_url, &args.remote_auth, config)?;
        let path = format!(
            "/internal/vaults/{}/secrets/{}/{}",
            vault_name.as_str(),
            scope.as_str(),
            name.as_str()
        );
        let (_, resp_text) = client.request_json(HttpVerb::Delete, &path, None).await?;
        let parsed: DeleteSecretRemoteResponse = serde_json::from_str(&resp_text).map_err(|e| {
            SecretsError::Serialization(format!("decoding remote delete response: {e}"))
        })?;
        parsed.deleted
    } else if let Some(ref db_path) = args.db {
        let (_, vault_store, audit) = open_db_stores(db_path, ctx, config.audit_stream).await?;
        if vault_store.get_vault(&vault_name).await?.is_none() {
            return Err(SecretsError::VaultNotFound(vault_name.as_str().to_string()));
        }
        let deleted = vault_store
            .delete_record(&vault_name, &scope, &name)
            .await?;
        let actor = args.actor.as_deref().unwrap_or(&config.default_actor);
        let event = new_audit_event(
            ctx,
            vault_name.as_str(),
            actor,
            "secret.delete",
            scope.as_str(),
            Some(name.as_str().to_string()),
            if deleted { "ok" } else { "not_found" },
            None,
        );
        audit.append(event).await?;
        deleted
    } else {
        return Err(SecretsError::InvalidRequest(
            "pass either --db or --url".to_string(),
        ));
    };

    writeln!(
        stdout,
        "delete {vault_name}/{scope}/{name}: {}",
        if deleted { "deleted" } else { "not_found" }
    )
    .map_err(|e| write_io_err("writing output", &e))?;
    Ok(())
}

async fn run_vault_list_secrets<W: Write>(
    args: &VaultListSecretsArgs,
    ctx: &Ctx,
    config: &CliConfig,
    stdout: &mut W,
) -> Result<(), SecretsError> {
    let vault_name = VaultName::new(args.vault.trim())?;
    let scope = SecretScope::with_config(args.scope.trim(), &config.vault)?;
    let tag_filter = args
        .tag
        .as_deref()
        .map(str::trim)
        .filter(|tag| !tag.is_empty());

    let items = if let Some(ref base_url) = args.url {
        let (client, _) = RemoteHttpClient::from_args(base_url, &args.remote_auth, config)?;
        let path = match tag_filter {
            Some(tag) => format!(
                "/internal/vaults/{}/secrets/{}?tag={tag}",
                vault_name.as_str(),
                scope.as_str()
            ),
            None => format!(
                "/internal/vaults/{}/secrets/{}",
                vault_name.as_str(),
                scope.as_str()
            ),
        };
        let (_, resp_text) = client.request_json(HttpVerb::Get, &path, None).await?;
        let parsed: ListScopeRemoteResponse = serde_json::from_str(&resp_text).map_err(|e| {
            SecretsError::Serialization(format!("decoding remote list-secrets response: {e}"))
        })?;
        parsed.secrets
    } else if let Some(ref db_path) = args.db {
        let (_, vault_store, audit) = open_db_stores(db_path, ctx, config.audit_stream).await?;
        let mut items = vault_store
            .list_records_in_scope(&vault_name, &scope)
            .await?;
        if let Some(tag) = tag_filter {
            items.retain(|meta| meta.tags.contains(tag));
        }
        let actor = args.actor.as_deref().unwrap_or(&config.default_actor);
        let detail = tag_filter.map_or_else(
            || format!("count={}", items.len()),
            |tag| format!("count={} tag={tag}", items.len()),
        );
        let event = new_audit_event(
            ctx,
            vault_name.as_str(),
            actor,
            "secret.list",
            scope.as_str(),
            None,
            "ok",
            Some(detail),
        );
        audit.append(event).await?;
        items
    } else {
        return Err(SecretsError::InvalidRequest(
            "pass either --db or --url".to_string(),
        ));
    };

    if items.is_empty() {
        writeln!(stdout, "no secrets in {vault_name}/{scope}")
            .map_err(|e| write_io_err("writing output", &e))?;
        return Ok(());
    }
    for meta in items {
        let tags_display: Vec<&str> = meta.tags.iter().map(String::as_str).collect();
        writeln!(
            stdout,
            "{}/{}\tversion={}\tkek_id={}\ttags=[{}]",
            meta.scope,
            meta.name,
            meta.version,
            meta.kek_id,
            tags_display.join(",")
        )
        .map_err(|e| write_io_err("writing output", &e))?;
    }
    Ok(())
}

#[derive(Deserialize)]
struct AuditRemoteResponse {
    events: Vec<SecretAuditEvent>,
}

async fn run_vault_audit<W: Write>(
    args: &VaultAuditArgs,
    ctx: &Ctx,
    config: &CliConfig,
    stdout: &mut W,
) -> Result<(), SecretsError> {
    let vault_name = VaultName::new(args.vault.trim())?;
    let limit = args.limit.unwrap_or(config.audit_stream.default_read_limit);

    let events = if let Some(ref base_url) = args.url {
        let (client, _) = RemoteHttpClient::from_args(base_url, &args.remote_auth, config)?;
        let path = format!(
            "/internal/vaults/{}/audit?since_seq={}&limit={limit}",
            vault_name.as_str(),
            args.since_seq
        );
        let (_, resp_text) = client.request_json(HttpVerb::Get, &path, None).await?;
        let parsed: AuditRemoteResponse = serde_json::from_str(&resp_text).map_err(|e| {
            SecretsError::Serialization(format!("decoding remote audit response: {e}"))
        })?;
        parsed.events
    } else if let Some(ref db_path) = args.db {
        let (_, vault_store, audit) = open_db_stores(db_path, ctx, config.audit_stream).await?;
        if vault_store.get_vault(&vault_name).await?.is_none() {
            return Err(SecretsError::VaultNotFound(vault_name.as_str().to_string()));
        }
        audit
            .read_vault_events(
                AuditReaderRole::PlatformOwner,
                &vault_name,
                args.since_seq,
                limit,
            )
            .await?
    } else {
        return Err(SecretsError::InvalidRequest(
            "pass either --db or --url".to_string(),
        ));
    };

    if events.is_empty() {
        writeln!(stdout, "no audit events for vault {vault_name}")
            .map_err(|e| write_io_err("writing output", &e))?;
        return Ok(());
    }
    for event in events {
        let target = event.name.as_deref().map_or_else(
            || event.scope.clone(),
            |name| format!("{}/{name}", event.scope),
        );
        let detail = event.detail.as_deref().unwrap_or("");
        writeln!(
            stdout,
            "seq={}\tts={}\tactor={}\taction={}\ttarget={}\toutcome={}\tdetail={}",
            event.seq, event.timestamp_ms, event.actor, event.action, target, event.outcome, detail
        )
        .map_err(|e| write_io_err("writing output", &e))?;
    }
    Ok(())
}

/// Run the native `ewe_secrets` command-line process and return its exit code.
pub fn run_main() -> std::process::ExitCode {
    let cli = Cli::parse();
    let ctx = match Ctx::try_host() {
        Ok(ctx) => ctx,
        Err(err) => {
            let _ = writeln!(
                std::io::stderr(),
                "error: host context initialization failed: {err}"
            );
            return std::process::ExitCode::from(1);
        }
    };

    let mut stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    let mut stderr = std::io::stderr();
    let config = CliConfig::default();

    match foundation_core::valtron::block_on_future_scoped(execute_cli(
        cli,
        &ctx,
        &config,
        &mut stdin,
        &mut stdout,
        &mut stderr,
    )) {
        Ok(code) => std::process::ExitCode::from(code),
        Err(err) => {
            let _ = writeln!(stderr, "error: {err}");
            std::process::ExitCode::from(1)
        }
    }
}

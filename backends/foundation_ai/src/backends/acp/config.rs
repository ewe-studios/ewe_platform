//! Configuration, harness presets, and authentication preflight rules for the Agent Client Protocol (ACP) provider.

use std::collections::BTreeMap;
use std::path::PathBuf;

use foundation_auth::{AuthCredential, ConfidentialText};

use crate::types::base_types::AuthProvider;

use super::error::{AcpError, AcpRedactor};

/// Wire protocol dialect spoken by an Agent Client Protocol (ACP) subprocess.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AcpProtocolDialect {
    /// Standard ACP JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0 protocol.
    #[default]
    Acp,
    /// `OpenAI` Codex App-Server JSON-RPC dialect over `stdio`.
    CodexAppServer,
}

/// Supported Command Line Interface (CLI) coding harness targets for the Agent Client Protocol (ACP).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcpHarnessKind {
    /// Google Antigravity CLI harness running in ACP mode.
    Antigravity,
    /// Google Gemini CLI harness running in ACP mode.
    GeminiCli,
    /// Anthropic Claude Code harness running in ACP mode.
    ClaudeCode,
    /// `OpenAI` Codex harness running in ACP mode.
    Codex,
    /// `OpenAI` Codex harness running in native app-server mode over `stdio`.
    CodexAppServer,
    /// Caller-defined custom ACP harness executable.
    Custom {
        /// Stable display name for routing and diagnostics.
        name: String,
        /// Executable binary name or absolute path.
        command: String,
        /// Default command line arguments passed to the harness.
        default_args: Vec<String>,
    },
}

impl AcpHarnessKind {
    /// Returns the canonical harness name.
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::Antigravity => "antigravity",
            Self::GeminiCli => "gemini-cli",
            Self::ClaudeCode => "claude-code",
            Self::Codex => "codex",
            Self::CodexAppServer => "codex-app-server",
            Self::Custom { name, .. } => name.as_str(),
        }
    }

    /// Returns the default executable command for this harness.
    #[must_use]
    pub fn default_command(&self) -> &str {
        match self {
            Self::Antigravity => "agy",
            Self::GeminiCli => "gemini",
            Self::ClaudeCode => "claude",
            Self::Codex | Self::CodexAppServer => "codex",
            Self::Custom { command, .. } => command.as_str(),
        }
    }

    /// Returns the default command line arguments for this harness.
    #[must_use]
    pub fn default_args(&self) -> Vec<String> {
        match self {
            Self::Antigravity => vec![String::from("acp")],
            Self::GeminiCli => vec![String::from("--experimental-acp")],
            Self::ClaudeCode | Self::Codex => vec![String::from("--acp")],
            Self::CodexAppServer => vec![
                String::from("app-server"),
                String::from("--listen"),
                String::from("stdio://"),
                String::from("--forced-login-method"),
                String::from("chatgpt"),
            ],
            Self::Custom { default_args, .. } => default_args.clone(),
        }
    }

    /// Returns the default wire protocol dialect for this harness.
    #[must_use]
    pub const fn default_dialect(&self) -> AcpProtocolDialect {
        match self {
            Self::CodexAppServer => AcpProtocolDialect::CodexAppServer,
            Self::Antigravity
            | Self::GeminiCli
            | Self::ClaudeCode
            | Self::Codex
            | Self::Custom { .. } => AcpProtocolDialect::Acp,
        }
    }
}

/// Explicit authentication mode for an Agent Client Protocol (ACP) harness session.
///
/// The provider never reads local CLI credential files or operating system (OS) keychains.
#[derive(Clone, PartialEq, Eq)]
pub enum AcpAuthMode {
    /// The external CLI harness manages its own authenticated subscription inside its own process.
    HarnessManagedSubscription,
    /// The caller supplies one explicit application programming interface (API) key bound to one named environment variable.
    ExplicitApiKey {
        /// Target environment variable name injected into the child process.
        env_var: String,
        /// Secret API key value.
        key: ConfidentialText,
    },
}

impl std::fmt::Debug for AcpAuthMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::HarnessManagedSubscription => write!(f, "HarnessManagedSubscription"),
            Self::ExplicitApiKey { env_var, .. } => f
                .debug_struct("ExplicitApiKey")
                .field("env_var", env_var)
                .field("key", &"<redacted>")
                .finish(),
        }
    }
}

impl AcpAuthMode {
    /// Creates an [`AcpAuthMode::ExplicitApiKey`] from an environment variable name and secret value.
    #[must_use]
    pub fn explicit_api_key(env_var: impl Into<String>, key: impl Into<String>) -> Self {
        Self::ExplicitApiKey {
            env_var: env_var.into(),
            key: ConfidentialText::new(key.into()),
        }
    }

    /// Validates this authentication mode before launching a harness process.
    ///
    /// # Errors
    ///
    /// Returns [`AcpError::InvalidAuth`] when the variable name or key is empty, or
    /// [`AcpError::ForbiddenCredentialRead`] when a variable references a local credential file or keychain.
    pub fn validate_preflight(&self) -> Result<(), AcpError> {
        match self {
            Self::HarnessManagedSubscription => Ok(()),
            Self::ExplicitApiKey { env_var, key } => {
                let trimmed_var = env_var.trim();
                if trimmed_var.is_empty() {
                    return Err(AcpError::InvalidAuth {
                        message: String::from("explicit API key env_var must not be empty"),
                    });
                }
                if trimmed_var.contains('=') || trimmed_var.contains('\0') {
                    return Err(AcpError::InvalidAuth {
                        message: String::from(
                            "explicit API key env_var contains invalid characters",
                        ),
                    });
                }
                if is_forbidden_credential_marker(trimmed_var) {
                    return Err(AcpError::ForbiddenCredentialRead {
                        message: format!(
                            "env_var '{trimmed_var}' references a forbidden local CLI credential store or keychain"
                        ),
                    });
                }
                let raw_key = key.expose();
                if raw_key.trim().is_empty() {
                    return Err(AcpError::InvalidAuth {
                        message: String::from("explicit API key value must not be empty"),
                    });
                }
                if is_forbidden_credential_path(raw_key) {
                    return Err(AcpError::ForbiddenCredentialRead {
                        message: String::from(
                            "explicit API key must not reference a local CLI credential file or keychain",
                        ),
                    });
                }
                Ok(())
            }
        }
    }
}

/// Wire framing mode for JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0 over `stdio`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AcpFramingMode {
    /// Newline-delimited JSON objects (`\n` or `\r\n` terminated).
    #[default]
    Ndjson,
    /// Language Server Protocol (LSP)-style `Content-Length: <n>\r\n\r\n<body>` frames.
    ContentLength,
}

/// Configuration for [`crate::backends::acp::AcpProvider`].
///
/// Every timeout, frame byte cap, queue size, and stderr limit is configurable with
/// documented defaults derived from common server and Remote Procedure Call (RPC) limits.
pub struct AcpConfig {
    /// Selected CLI harness kind.
    pub harness: AcpHarnessKind,
    /// Optional command override replacing the harness default binary.
    pub command_override: Option<String>,
    /// Explicit command line arguments; when `None`, uses [`AcpHarnessKind::default_args`].
    pub args_override: Option<Vec<String>>,
    /// Optional working directory for the child harness process.
    pub working_dir: Option<PathBuf>,
    /// Explicit allowlist of environment variables injected into the child process.
    pub env_allowlist: BTreeMap<String, String>,
    /// Whether to forward only the host `PATH` variable for binary lookup (default `true`).
    pub inherit_path: bool,
    /// Controls whether the transport forwards non-secret operating system (OS) runtime locator variables.
    ///
    /// Forwards only `HOME`, `USER`, `TMPDIR`, `LANG`, `XDG_CONFIG_HOME`, `XDG_CACHE_HOME`,
    /// `XDG_DATA_HOME`, `USERPROFILE`, `APPDATA`, and `LOCALAPPDATA` when present.
    /// `HarnessManagedSubscription` harnesses use these directories to start inside their own
    /// process while `env_clear()` still blocks every ambient secret and API key. Default: `true`.
    pub inherit_host_runtime_env: bool,
    /// Explicit authentication mode required before starting any harness process.
    pub auth_mode: Option<AcpAuthMode>,
    /// Optional `foundation_auth` credential exposed through [`AuthProvider`].
    pub auth_credential: Option<AuthCredential>,
    /// JSON-RPC 2.0 wire framing mode over `stdio`.
    pub framing: AcpFramingMode,
    /// Wire protocol dialect spoken over `stdio`.
    pub protocol_dialect: AcpProtocolDialect,
    /// Timeout for the `initialize` and `session/new` handshake in milliseconds.
    ///
    /// Default: `15_000` ms (15 seconds, matching standard RPC startup budgets).
    pub initialize_timeout_ms: u64,
    /// Total timeout for one `session/prompt` execution in milliseconds.
    ///
    /// Default: `120_000` ms (2 minutes, matching nginx upstream read limits).
    pub prompt_timeout_ms: u64,
    /// Grace period after sending `session/cancel` before killing the child process in milliseconds.
    ///
    /// Default: `2_000` ms (2 seconds).
    pub cancel_grace_ms: u64,
    /// Maximum size of one JSON-RPC 2.0 line or framed message in bytes.
    ///
    /// Default: `4_194_304` bytes (4 MiB, matching gRPC default receive limit).
    pub max_frame_bytes: usize,
    /// Bounded Valtron `EventQueue` capacity for incremental stream items.
    ///
    /// Default: `64` items.
    pub queue_capacity: usize,
    /// Maximum captured child `stderr` diagnostic bytes kept in memory.
    ///
    /// Default: `65_536` bytes (64 KiB, matching Go `net/http` error drain cap).
    pub max_stderr_bytes: usize,
    /// Minimum character length for secret value redaction.
    ///
    /// Default: `6` characters.
    pub min_redaction_secret_len: usize,
}

impl std::fmt::Debug for AcpConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AcpConfig")
            .field("harness", &self.harness)
            .field("command_override", &self.command_override)
            .field("args_override", &self.args_override)
            .field("working_dir", &self.working_dir)
            .field(
                "env_allowlist_keys",
                &self.env_allowlist.keys().collect::<Vec<_>>(),
            )
            .field("inherit_path", &self.inherit_path)
            .field("inherit_host_runtime_env", &self.inherit_host_runtime_env)
            .field("auth_mode", &self.auth_mode)
            .field("framing", &self.framing)
            .field("protocol_dialect", &self.protocol_dialect)
            .field("initialize_timeout_ms", &self.initialize_timeout_ms)
            .field("prompt_timeout_ms", &self.prompt_timeout_ms)
            .field("cancel_grace_ms", &self.cancel_grace_ms)
            .field("max_frame_bytes", &self.max_frame_bytes)
            .field("queue_capacity", &self.queue_capacity)
            .field("max_stderr_bytes", &self.max_stderr_bytes)
            .field("min_redaction_secret_len", &self.min_redaction_secret_len)
            .finish_non_exhaustive()
    }
}

impl Clone for AcpConfig {
    fn clone(&self) -> Self {
        let auth_credential = match &self.auth_mode {
            Some(AcpAuthMode::ExplicitApiKey { key, .. }) => {
                Some(AuthCredential::SecretOnly(key.clone()))
            }
            Some(AcpAuthMode::HarnessManagedSubscription) | None => None,
        };
        Self {
            harness: self.harness.clone(),
            command_override: self.command_override.clone(),
            args_override: self.args_override.clone(),
            working_dir: self.working_dir.clone(),
            env_allowlist: self.env_allowlist.clone(),
            inherit_path: self.inherit_path,
            inherit_host_runtime_env: self.inherit_host_runtime_env,
            auth_mode: self.auth_mode.clone(),
            auth_credential,
            framing: self.framing,
            protocol_dialect: self.protocol_dialect,
            initialize_timeout_ms: self.initialize_timeout_ms,
            prompt_timeout_ms: self.prompt_timeout_ms,
            cancel_grace_ms: self.cancel_grace_ms,
            max_frame_bytes: self.max_frame_bytes,
            queue_capacity: self.queue_capacity,
            max_stderr_bytes: self.max_stderr_bytes,
            min_redaction_secret_len: self.min_redaction_secret_len,
        }
    }
}

impl Default for AcpConfig {
    fn default() -> Self {
        Self::new(AcpHarnessKind::GeminiCli)
    }
}

impl AcpConfig {
    /// Creates a configuration for `harness` with documented defaults and no auth mode yet set.
    #[must_use]
    pub fn new(harness: AcpHarnessKind) -> Self {
        let protocol_dialect = harness.default_dialect();
        Self {
            harness,
            command_override: None,
            args_override: None,
            working_dir: None,
            env_allowlist: BTreeMap::new(),
            inherit_path: true,
            inherit_host_runtime_env: true,
            auth_mode: None,
            auth_credential: None,
            framing: AcpFramingMode::Ndjson,
            protocol_dialect,
            initialize_timeout_ms: 15_000,
            prompt_timeout_ms: 120_000,
            cancel_grace_ms: 2_000,
            max_frame_bytes: 4 * 1024 * 1024,
            queue_capacity: 64,
            max_stderr_bytes: 64 * 1024,
            min_redaction_secret_len: 6,
        }
    }

    /// Sets an explicit command binary override.
    #[must_use]
    pub fn with_command(mut self, command: impl Into<String>) -> Self {
        self.command_override = Some(command.into());
        self
    }

    /// Sets explicit command line arguments replacing the harness defaults.
    #[must_use]
    pub fn with_args(mut self, args: Vec<String>) -> Self {
        self.args_override = Some(args);
        self
    }

    /// Sets the child process working directory.
    #[must_use]
    pub fn with_working_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.working_dir = Some(dir.into());
        self
    }

    /// Inserts one explicit environment variable binding into the child process allowlist.
    #[must_use]
    pub fn with_env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.env_allowlist.insert(key.into(), value.into());
        self
    }

    /// Controls whether the child process receives the host `PATH` variable.
    #[must_use]
    pub fn with_inherit_path(mut self, inherit: bool) -> Self {
        self.inherit_path = inherit;
        self
    }

    /// Controls whether the child process receives non-secret OS runtime locator variables.
    #[must_use]
    pub fn with_inherit_host_runtime_env(mut self, inherit: bool) -> Self {
        self.inherit_host_runtime_env = inherit;
        self
    }

    /// Sets the explicit [`AcpAuthMode`] for this harness.
    #[must_use]
    pub fn with_auth_mode(mut self, mode: AcpAuthMode) -> Self {
        if let AcpAuthMode::ExplicitApiKey { key, .. } = &mode {
            self.auth_credential = Some(AuthCredential::SecretOnly(key.clone()));
        }
        self.auth_mode = Some(mode);
        self
    }

    /// Sets the JSON-RPC 2.0 wire framing mode.
    #[must_use]
    pub fn with_framing(mut self, framing: AcpFramingMode) -> Self {
        self.framing = framing;
        self
    }

    /// Sets the wire protocol dialect spoken over `stdio`.
    #[must_use]
    pub fn with_protocol_dialect(mut self, dialect: AcpProtocolDialect) -> Self {
        self.protocol_dialect = dialect;
        self
    }

    /// Sets the handshake timeout in milliseconds.
    #[must_use]
    pub fn with_initialize_timeout_ms(mut self, timeout_ms: u64) -> Self {
        self.initialize_timeout_ms = timeout_ms;
        self
    }

    /// Sets the total prompt execution timeout in milliseconds.
    #[must_use]
    pub fn with_prompt_timeout_ms(mut self, timeout_ms: u64) -> Self {
        self.prompt_timeout_ms = timeout_ms;
        self
    }

    /// Sets the cancellation grace period in milliseconds before forced process kill.
    #[must_use]
    pub fn with_cancel_grace_ms(mut self, grace_ms: u64) -> Self {
        self.cancel_grace_ms = grace_ms;
        self
    }

    /// Sets the maximum allowed JSON-RPC 2.0 frame size in bytes.
    #[must_use]
    pub fn with_max_frame_bytes(mut self, bytes: usize) -> Self {
        self.max_frame_bytes = bytes;
        self
    }

    /// Sets the bounded Valtron `EventQueue` capacity.
    #[must_use]
    pub fn with_queue_capacity(mut self, capacity: usize) -> Self {
        self.queue_capacity = capacity;
        self
    }

    /// Sets the maximum captured stderr diagnostic size in bytes.
    #[must_use]
    pub fn with_max_stderr_bytes(mut self, bytes: usize) -> Self {
        self.max_stderr_bytes = bytes;
        self
    }

    /// Sets the minimum secret length threshold for redaction.
    #[must_use]
    pub fn with_min_redaction_secret_len(mut self, len: usize) -> Self {
        self.min_redaction_secret_len = len;
        self
    }

    /// Returns the resolved executable command name or path.
    #[must_use]
    pub fn resolved_command(&self) -> &str {
        self.command_override
            .as_deref()
            .unwrap_or_else(|| self.harness.default_command())
    }

    /// Returns the resolved command line arguments.
    #[must_use]
    pub fn resolved_args(&self) -> Vec<String> {
        self.args_override
            .clone()
            .unwrap_or_else(|| self.harness.default_args())
    }

    /// Builds an [`AcpRedactor`] seeded with configured credentials and explicit environment values.
    #[must_use]
    pub fn build_redactor(&self) -> AcpRedactor {
        let mut redactor = AcpRedactor::new(self.min_redaction_secret_len);
        if let Some(AcpAuthMode::ExplicitApiKey { key, .. }) = &self.auth_mode {
            redactor.add_secret(key.expose());
        }
        for value in self.env_allowlist.values() {
            redactor.add_secret(value);
        }
        redactor
    }

    /// Builds the explicit environment map passed to the child process.
    #[must_use]
    pub fn child_environment(&self) -> BTreeMap<String, String> {
        let mut env = self.env_allowlist.clone();
        if let Some(AcpAuthMode::ExplicitApiKey { env_var, key }) = &self.auth_mode {
            env.insert(env_var.clone(), key.expose().to_string());
        }
        env
    }

    /// Validates all configuration bounds, explicit authentication mode, and compliance rules.
    ///
    /// # Errors
    ///
    /// Returns [`AcpError::InvalidConfig`], [`AcpError::InvalidAuth`], or
    /// [`AcpError::ForbiddenCredentialRead`] when any preflight check fails.
    pub fn validate(&self) -> Result<(), AcpError> {
        if self.harness.name().trim().is_empty() {
            return Err(AcpError::InvalidConfig {
                message: String::from("harness name must not be empty"),
            });
        }
        if self.resolved_command().trim().is_empty() {
            return Err(AcpError::InvalidConfig {
                message: String::from("harness command must not be empty"),
            });
        }
        if self.initialize_timeout_ms == 0 {
            return Err(AcpError::InvalidConfig {
                message: String::from("initialize_timeout_ms must be greater than zero"),
            });
        }
        if self.prompt_timeout_ms == 0 {
            return Err(AcpError::InvalidConfig {
                message: String::from("prompt_timeout_ms must be greater than zero"),
            });
        }
        if self.cancel_grace_ms == 0 {
            return Err(AcpError::InvalidConfig {
                message: String::from("cancel_grace_ms must be greater than zero"),
            });
        }
        if self.max_frame_bytes == 0 {
            return Err(AcpError::InvalidConfig {
                message: String::from("max_frame_bytes must be greater than zero"),
            });
        }
        if self.queue_capacity == 0 {
            return Err(AcpError::InvalidConfig {
                message: String::from("queue_capacity must be greater than zero"),
            });
        }
        if self.max_stderr_bytes == 0 {
            return Err(AcpError::InvalidConfig {
                message: String::from("max_stderr_bytes must be greater than zero"),
            });
        }
        if self.min_redaction_secret_len == 0 {
            return Err(AcpError::InvalidConfig {
                message: String::from("min_redaction_secret_len must be greater than zero"),
            });
        }
        let Some(auth) = &self.auth_mode else {
            return Err(AcpError::InvalidAuth {
                message: String::from(
                    "explicit AcpAuthMode is required before starting an ACP harness",
                ),
            });
        };
        auth.validate_preflight()?;

        for (key, value) in &self.env_allowlist {
            if key.trim().is_empty() || key.contains('=') || key.contains('\0') {
                return Err(AcpError::InvalidConfig {
                    message: String::from("env_allowlist contains an invalid variable name"),
                });
            }
            if is_forbidden_credential_marker(key) || is_forbidden_credential_path(value) {
                return Err(AcpError::ForbiddenCredentialRead {
                    message: format!(
                        "env_allowlist entry '{key}' references a forbidden CLI credential store or keychain"
                    ),
                });
            }
        }
        for arg in self.resolved_args() {
            if is_forbidden_credential_path(&arg) {
                return Err(AcpError::ForbiddenCredentialRead {
                    message: String::from(
                        "harness arguments must not reference local CLI credential files or keychains",
                    ),
                });
            }
        }
        Ok(())
    }
}

impl AuthProvider for AcpConfig {
    fn auth(&self) -> Option<&AuthCredential> {
        self.auth_credential.as_ref()
    }
}

fn is_forbidden_credential_marker(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains("keychain")
        || lower.contains("credential_file")
        || lower.contains("oauth_creds")
        || lower.contains("cli_token_extract")
}

fn is_forbidden_credential_path(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.contains(".claude/.credentials.json")
        || lower.contains(".gemini/oauth_creds.json")
        || lower.contains(".codex/auth.json")
        || lower.contains("keychain://")
        || lower.contains("security find-generic-password")
}

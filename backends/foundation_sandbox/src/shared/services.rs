//! Checked service declarations for a sandbox guest.

use std::collections::HashSet;
use std::net::SocketAddr;
use std::time::Duration;

use serde::Deserialize;

use crate::shared::error::{SandboxError, SandboxResult};

/// The manifest that declares guest services.
#[derive(Clone, Debug, Deserialize)]
pub struct GuestServiceManifest {
    manifest_version: u32,
    #[serde(default = "default_response_head_timeout_ms")]
    response_head_timeout_ms: u64,
    entries: Vec<ServiceEntry>,
}

#[derive(Clone, Debug, Deserialize)]
struct ServiceEntry {
    #[serde(default)]
    services: Vec<GuestService>,
}

/// One program managed by the guest service supervisor.
#[derive(Clone, Debug, Deserialize)]
pub struct GuestService {
    name: String,
    command: Vec<String>,
    cwd: Option<String>,
    user: Option<String>,
    #[serde(default)]
    env: Vec<(String, String)>,
    endpoints: Vec<ServiceEndpoint>,
    #[serde(default)]
    allow_rpc: Vec<String>,
    #[serde(default)]
    restart: RestartPolicy,
}

/// When a service starts again after a process exit.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum RestartPolicy {
    /// Keep the exit result.
    Never,
    /// Start again only after failure.
    #[default]
    OnFailure,
    /// Start again after any exit.
    Always,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum ServiceEndpoint {
    Tcp { address: SocketAddr },
}

impl GuestServiceManifest {
    /// Parses and validates the service declarations.
    ///
    /// # Errors
    /// Rejects an invalid format, an unsupported schema, or unsafe settings.
    pub fn parse_json(text: &str) -> SandboxResult<Self> {
        let manifest: Self =
            serde_json::from_str(text).map_err(|error| invalid(&error.to_string()))?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Returns the service declarations in start order.
    pub fn services(&self) -> impl Iterator<Item = &GuestService> {
        self.entries.iter().flat_map(|entry| &entry.services)
    }

    /// Time to wait for response headers from a declared service.
    ///
    /// The default is 60 seconds, as in the nginx reverse proxy read timeout.
    #[must_use]
    pub fn response_head_timeout(&self) -> Duration {
        Duration::from_millis(self.response_head_timeout_ms)
    }

    fn validate(&self) -> SandboxResult<()> {
        if self.manifest_version != 2 {
            return Err(invalid("guest services require manifest version 2"));
        }
        if self.response_head_timeout().is_zero() {
            return Err(invalid("the response header timeout must be positive"));
        }
        let mut names = HashSet::new();
        let mut routes = HashSet::new();
        for service in self.services() {
            if !valid_name(&service.name) || !names.insert(service.name.as_str()) {
                return Err(invalid("each service needs a unique name"));
            }
            if service
                .command
                .first()
                .is_none_or(|program| !absolute_path(program))
                || service
                    .command
                    .iter()
                    .any(|argument| argument.contains('\0'))
            {
                return Err(invalid("a service needs an absolute program path"));
            }
            if service
                .cwd
                .as_deref()
                .is_some_and(|directory| !absolute_path(directory))
            {
                return Err(invalid("a service working directory must be absolute"));
            }
            if service.user.as_deref().is_some_and(str::is_empty) {
                return Err(invalid("a service user cannot be empty"));
            }
            if !matches!(&service.endpoints[..], [ServiceEndpoint::Tcp { address }] if address.ip().is_loopback() && address.port() != 0)
            {
                return Err(invalid("a guest service needs one loopback TCP endpoint"));
            }
            if service
                .allow_rpc
                .iter()
                .any(|route| !rpc_path(route) || !routes.insert(route.as_str()))
            {
                return Err(invalid(
                    "each allowed RPC route needs a unique service and method path",
                ));
            }
        }
        Ok(())
    }
}

impl GuestService {
    /// The manifest service name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The program and arguments.
    #[must_use]
    pub fn command(&self) -> &[String] {
        &self.command
    }

    /// The optional working directory.
    #[must_use]
    pub fn cwd(&self) -> Option<&str> {
        self.cwd.as_deref()
    }

    /// The optional process user.
    #[must_use]
    pub fn user(&self) -> Option<&str> {
        self.user.as_deref()
    }

    /// The environment entries.
    #[must_use]
    pub fn env(&self) -> &[(String, String)] {
        &self.env
    }

    /// The verified local TCP endpoint.
    #[must_use]
    pub fn endpoint(&self) -> Option<SocketAddr> {
        self.endpoints.first().map(|endpoint| match endpoint {
            ServiceEndpoint::Tcp { address } => *address,
        })
    }

    /// The accepted RPC paths.
    #[must_use]
    pub fn rpc_paths(&self) -> &[String] {
        &self.allow_rpc
    }

    /// The process restart rule.
    #[must_use]
    pub fn restart(&self) -> RestartPolicy {
        self.restart
    }
}

fn default_response_head_timeout_ms() -> u64 {
    60_000
}

fn valid_name(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

fn absolute_path(text: &str) -> bool {
    text.starts_with('/') && !text.contains('\0') && !text.split('/').any(|part| part == "..")
}

fn rpc_path(text: &str) -> bool {
    text.strip_prefix('/')
        .and_then(|path| path.split_once('/'))
        .is_some_and(|(service, method)| service.split('.').all(valid_name) && valid_name(method))
}

fn invalid(reason: &str) -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::InvalidSpec {
        field: "guest service manifest".into(),
        reason: reason.into(),
    }
    .into()
}

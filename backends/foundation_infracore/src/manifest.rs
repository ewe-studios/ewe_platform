//! The shared deployment manifest parser.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::Read as _;
use std::net::SocketAddr;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The latest manifest version.
pub const MANIFEST_VERSION: u32 = 2;

/// An unreadable or invalid manifest.
#[derive(Debug)]
pub enum ManifestError {
    /// A file could not be opened or read.
    Io {
        path: PathBuf,
        error: std::io::Error,
    },
    /// The file exceeds the configured size.
    TooLarge { path: PathBuf, size: u64, max: u64 },
    /// An unsupported contract version.
    Version { found: u32 },
    /// An invalid value at a path in the document.
    Field { path: String, reason: String },
}

impl fmt::Display for ManifestError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, error } => write!(output, "cannot read {}: {error}", path.display()),
            Self::TooLarge { path, size, max } => {
                write!(
                    output,
                    "{} is {size} bytes, over the limit of {max}",
                    path.display()
                )
            }
            Self::Version { found } => write!(output, "manifest version {found} is not supported"),
            Self::Field { path, reason } => write!(output, "{path}: {reason}"),
        }
    }
}

impl std::error::Error for ManifestError {}

/// The text format of a deployment manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManifestFormat {
    /// JavaScript Object Notation.
    Json,
    /// Tom's Obvious Minimal Language.
    Toml,
}

/// How a supervisor replaces a process.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RestartPolicy {
    /// Leave a stopped process stopped.
    Never,
    /// Replace a process after a failure.
    #[default]
    OnFailure,
    /// Replace a process after any exit.
    Always,
}

/// An address where a service accepts work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum ServiceEndpoint {
    /// A Unix domain socket.
    Unix { path: PathBuf },
    /// A Transmission Control Protocol listener.
    Tcp { address: SocketAddr },
}

/// A time value in a manifest. Text uses `ms`, `s`, or `m`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ServiceTime(pub Duration);

impl TryFrom<String> for ServiceTime {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let invalid = "expected a non-negative duration with ms, s, or m";
        let (number, multiplier) = if let Some(number) = text.strip_suffix("ms") {
            (number, 1)
        } else if let Some(number) = text.strip_suffix('s') {
            (number, 1000)
        } else if let Some(number) = text.strip_suffix('m') {
            (number, 60_000)
        } else {
            return Err(invalid);
        };
        let millis = number
            .parse::<u64>()
            .ok()
            .and_then(|number| number.checked_mul(multiplier))
            .ok_or(invalid)?;
        Ok(Self(Duration::from_millis(millis)))
    }
}

impl From<ServiceTime> for String {
    fn from(time: ServiceTime) -> Self {
        format!("{}ms", time.0.as_millis())
    }
}

/// A startup, readiness or liveness check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceProbe {
    /// Run this command.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exec: Option<Vec<String>>,
    /// Request this Hypertext Transfer Protocol URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub http: Option<String>,
    /// Connect to this Transmission Control Protocol address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tcp: Option<SocketAddr>,
    /// Time between checks.
    #[serde(default = "probe_period")]
    pub every: ServiceTime,
    /// Time before one check fails.
    #[serde(default = "probe_timeout")]
    pub timeout: ServiceTime,
    /// Consecutive failures before the probe reports failure.
    #[serde(default = "probe_failures")]
    pub failures: u32,
}

fn probe_period() -> ServiceTime {
    ServiceTime(Duration::from_secs(10))
}

fn probe_timeout() -> ServiceTime {
    ServiceTime(Duration::from_secs(1))
}

fn probe_failures() -> u32 {
    3
}

/// A process declared by a version 2 entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceSpec {
    /// The name of the service within its manifest entry.
    pub name: String,
    /// The executable and its arguments.
    pub command: Vec<String>,
    /// The operating-system user, when the service sets one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    /// The process working directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<PathBuf>,
    /// Values added to the process environment.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// Every endpoint to report.
    #[serde(default)]
    pub endpoints: Vec<ServiceEndpoint>,
    /// The startup check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub startup: Option<ServiceProbe>,
    /// The readiness check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub readiness: Option<ServiceProbe>,
    /// The liveness check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub liveness: Option<ServiceProbe>,
    /// The restart policy.
    #[serde(default)]
    pub restart: RestartPolicy,
    /// The largest captured log.
    #[serde(default = "service_log_cap")]
    pub log_cap_bytes: usize,
    /// The first delay after a failure.
    #[serde(default = "backoff_min")]
    pub backoff_min: ServiceTime,
    /// The largest restart delay.
    #[serde(default = "backoff_max")]
    pub backoff_max: ServiceTime,
    /// The time before shutdown forces the process to exit.
    #[serde(default = "stop_grace")]
    pub stop_grace: ServiceTime,
}

fn service_log_cap() -> usize {
    1024 * 1024
}

fn backoff_min() -> ServiceTime {
    ServiceTime(Duration::from_millis(200))
}

fn backoff_max() -> ServiceTime {
    ServiceTime(Duration::from_secs(30))
}

fn stop_grace() -> ServiceTime {
    ServiceTime(Duration::from_secs(30))
}

/// The active default manifest path. The JSON fallback applies to `manifest.toml`.
///
/// # Errors
/// A file-system error when the preferred file cannot be found safely.
pub fn preferred_path(path: &Path) -> std::io::Result<PathBuf> {
    if path.file_name().is_some_and(|name| name == "manifest.toml") && !path.try_exists()? {
        return Ok(path.with_extension("json"));
    }
    Ok(path.to_path_buf())
}

/// Read a bounded manifest file and parse its format.
///
/// # Errors
/// Returns the path, size limit, version or invalid field when parsing fails.
pub fn read(path: &Path, max_bytes: u64) -> Result<Value, ManifestError> {
    let path = preferred_path(path).map_err(|error| ManifestError::Io {
        path: path.to_path_buf(),
        error,
    })?;
    let io_error = |error| ManifestError::Io {
        path: path.clone(),
        error,
    };
    let file = std::fs::File::open(&path).map_err(io_error)?;
    let size = file.metadata().map_err(io_error)?.len();
    if size > max_bytes {
        return Err(ManifestError::TooLarge {
            path,
            size,
            max: max_bytes,
        });
    }
    let mut bytes = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(io_error)?;
    let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if size > max_bytes {
        return Err(ManifestError::TooLarge {
            path,
            size,
            max: max_bytes,
        });
    }
    let format = if path.extension().is_some_and(|name| name == "toml") {
        ManifestFormat::Toml
    } else {
        ManifestFormat::Json
    };
    let text = std::str::from_utf8(&bytes).map_err(|error| {
        field(
            "/",
            format!("the manifest must contain UTF-8 text: {error}"),
        )
    })?;
    parse(text, format)
}

/// Parse the shared document and validate the service declarations.
///
/// # Errors
/// Returns an invalid field path or an unsupported version.
pub fn parse(text: &str, format: ManifestFormat) -> Result<Value, ManifestError> {
    let mut value: Value = match format {
        ManifestFormat::Json => serde_json::from_str(text)
            .map_err(|error| field("/", format!("the manifest is not valid JSON: {error}")))?,
        ManifestFormat::Toml => toml::from_str(text)
            .map_err(|error| field("/", format!("the manifest is not valid TOML: {error}")))?,
    };
    let object = value
        .as_object_mut()
        .ok_or_else(|| field("/", "the manifest is not an object"))?;
    let version = object
        .get("manifest_version")
        .and_then(Value::as_u64)
        .and_then(|raw| u32::try_from(raw).ok())
        .ok_or_else(|| {
            field(
                "/manifest_version",
                "expected a non-negative 32-bit integer",
            )
        })?;
    if !matches!(version, 1 | MANIFEST_VERSION) {
        return Err(ManifestError::Version { found: version });
    }
    if let Some(entries) = object.get_mut("entries").and_then(Value::as_array_mut) {
        for (index, entry) in entries.iter_mut().enumerate() {
            if let Some(entry) = entry.as_object_mut() {
                if version == 1 {
                    entry.remove("services");
                } else {
                    normalize_services(entry, index)?;
                }
            }
        }
    }
    Ok(value)
}

fn normalize_services(entry: &mut Map<String, Value>, index: usize) -> Result<(), ManifestError> {
    let Some(services) = entry.remove("services") else {
        return Ok(());
    };
    let path = format!("/entries/{index}/services");
    let Value::Array(services) = services else {
        return Err(field(path, "expected a list"));
    };
    let mut normalized = Vec::with_capacity(services.len());
    let mut names = BTreeSet::new();
    for (index, service) in services.into_iter().enumerate() {
        let path = format!("{path}/{index}");
        let Value::Object(mut service) = service else {
            return Err(field(&path, "expected an object"));
        };
        inherit(entry, &mut service);
        let name = service
            .get("name")
            .and_then(Value::as_str)
            .filter(|name| {
                !name.is_empty()
                    && name
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            })
            .ok_or_else(|| field(format!("{path}/name"), "expected a service name"))?;
        if !names.insert(name.to_string()) {
            return Err(field(format!("{path}/name"), "duplicate service name"));
        }
        check_command(service.get("command"), &format!("{path}/command"))?;
        if let Some(endpoints) = service.get("endpoints") {
            let endpoints = endpoints
                .as_array()
                .ok_or_else(|| field(format!("{path}/endpoints"), "expected a list"))?;
            for (index, endpoint) in endpoints.iter().enumerate() {
                let path = format!("{path}/endpoints/{index}");
                let kind = endpoint.get("kind").and_then(Value::as_str);
                if !matches!(kind, Some("unix" | "tcp")) {
                    return Err(field(format!("{path}/kind"), "expected unix or tcp"));
                }
                let endpoint: ServiceEndpoint = decode(endpoint.clone(), &path)?;
                if let ServiceEndpoint::Unix { path: socket } = endpoint {
                    check_path(&socket, &format!("{path}/path"))?;
                }
            }
        }
        for probe in ["startup", "readiness", "liveness"] {
            if let Some(probe_value) = service.get(probe).filter(|value| !value.is_null()) {
                check_probe(probe_value, &format!("{path}/{probe}"))?;
            }
        }
        let spec: ServiceSpec = decode(Value::Object(service), &path)?;
        if let Some(cwd) = &spec.cwd {
            check_path(cwd, &format!("{path}/cwd"))?;
        }
        if spec.backoff_min.0.is_zero() || spec.backoff_min.0 > spec.backoff_max.0 {
            return Err(field(
                format!("{path}/backoff_min"),
                "invalid restart delay bounds",
            ));
        }
        if spec.log_cap_bytes == 0 {
            return Err(field(
                format!("{path}/log_cap_bytes"),
                "expected a positive limit",
            ));
        }
        if spec.stop_grace.0.is_zero() {
            return Err(field(
                format!("{path}/stop_grace"),
                "expected a positive duration",
            ));
        }
        normalized
            .push(serde_json::to_value(spec).map_err(|error| field(&path, error.to_string()))?);
    }
    entry.insert("services".to_string(), Value::Array(normalized));
    Ok(())
}

fn inherit(entry: &Map<String, Value>, service: &mut Map<String, Value>) {
    let deploy = entry.get("deploy");
    for key in ["command", "user", "cwd", "env"] {
        if let Some(value) = entry
            .get(key)
            .or_else(|| deploy.and_then(|deploy| deploy.get(key)))
        {
            service
                .entry(key.to_string())
                .or_insert_with(|| value.clone());
        }
    }
}

fn check_probe(value: &Value, path: &str) -> Result<(), ManifestError> {
    let probe: ServiceProbe = decode(value.clone(), path)?;
    let checks = [
        probe.exec.is_some(),
        probe.http.is_some(),
        probe.tcp.is_some(),
    ];
    if checks.into_iter().filter(|present| *present).count() != 1 {
        return Err(field(path, "expected one exec, http, or tcp check"));
    }
    if probe.exec.is_some() {
        check_command(value.get("exec"), &format!("{path}/exec"))?;
    }
    if let Some(http) = &probe.http {
        let valid = url::Url::parse(http).is_ok_and(|url| {
            url.scheme() == "http"
                && url.host().is_some()
                && url.port() != Some(0)
                && url.username().is_empty()
                && url.password().is_none()
                && url.fragment().is_none()
        });
        if !valid {
            return Err(field(format!("{path}/http"), "expected an HTTP URL"));
        }
    }
    if probe.tcp.is_some_and(|address| address.port() == 0) {
        return Err(field(
            format!("{path}/tcp"),
            "expected a port greater than zero",
        ));
    }
    if probe.every.0.is_zero() || probe.timeout.0.is_zero() || probe.failures == 0 {
        return Err(field(
            path,
            "probe times and failure counts must be positive",
        ));
    }
    Ok(())
}

fn check_command(value: Option<&Value>, path: &str) -> Result<(), ManifestError> {
    let command: Vec<String> = decode(value.cloned().unwrap_or(Value::Null), path)?;
    if command.first().is_none_or(String::is_empty) || command.iter().any(|arg| arg.contains('\0'))
    {
        return Err(field(path, "expected an executable and valid arguments"));
    }
    Ok(())
}

fn check_path(value: &Path, path: &str) -> Result<(), ManifestError> {
    if !(value.is_absolute() || value.to_string_lossy().starts_with('/'))
        || value.components().any(|part| part == Component::ParentDir)
    {
        return Err(field(
            path,
            "expected an absolute path without parent components",
        ));
    }
    Ok(())
}

fn decode<T: serde::de::DeserializeOwned>(value: Value, path: &str) -> Result<T, ManifestError> {
    serde_json::from_value(value).map_err(|error| field(path, error.to_string()))
}

fn field(path: impl Into<String>, reason: impl Into<String>) -> ManifestError {
    ManifestError::Field {
        path: path.into(),
        reason: reason.into(),
    }
}

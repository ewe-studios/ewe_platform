//! Sources that load a key encryption key (KEK) at host startup.
//!
//! Each platform supplies a safer custody path for the KEK: systemd encrypted
//! credentials, a Docker or Kubernetes secret file, a terminal passphrase, or
//! an explicit environment variable. WebAssembly Workers use
//! [`crate::webcrypto`] sources instead.

#[cfg(not(target_family = "wasm"))]
use std::path::PathBuf;
use std::sync::Arc;

#[cfg(not(target_family = "wasm"))]
use base64::Engine as _;
use foundation_context::env::Env;
#[cfg(not(target_family = "wasm"))]
use zeroize::Zeroizing;

#[cfg(not(target_family = "wasm"))]
use crate::keystore::KeyStoreError;
#[cfg(any(feature = "testing", not(target_family = "wasm")))]
use crate::sealing::KekSealer;
#[cfg(not(target_family = "wasm"))]
use crate::sealing::{Argon2Params, PassphraseSealer};
use crate::sealing::{KeySealer, SealFuture};

/// Public metadata that describes a [`KekSource`] without exposing key bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KekSourceInfo {
    /// Source category, such as `systemd-credential`, `secret-file`, or
    /// `secrets-store`.
    pub kind: &'static str,
    /// Credential name, file path, or binding name. Never holds key material.
    pub location: String,
    /// Key encryption key (KEK) identifier assigned by this source.
    pub kek_id: String,
    /// True when the master key stays outside this process, such as in a remote
    /// key management service (KMS).
    pub key_leaves_process: bool,
}

/// Loads a key encryption key (KEK) and constructs a [`KeySealer`].
pub trait KekSource: Send + Sync + 'static {
    /// Return metadata describing where the KEK lives without exposing it.
    fn describe(&self) -> KekSourceInfo;

    /// Read the KEK and construct a [`KeySealer`].
    ///
    /// # Errors
    /// Returns [`KeyStoreError::KekUnavailable`] when the backing file,
    /// credential, or binding is missing or malformed.
    fn load<'a>(&'a self, env: &'a Env) -> SealFuture<'a, Arc<dyn KeySealer>>;
}

/// Fixed 32-byte key encryption key (KEK) for tests and deterministic runs.
#[cfg(feature = "testing")]
#[derive(Clone)]
pub struct FixedKek {
    /// Identifier of this KEK.
    pub kek_id: String,
    key: [u8; 32],
}

#[cfg(feature = "testing")]
impl std::fmt::Debug for FixedKek {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FixedKek")
            .field("kek_id", &self.kek_id)
            .finish_non_exhaustive()
    }
}

#[cfg(feature = "testing")]
impl FixedKek {
    /// Create a fixed in-memory KEK source for testing.
    #[must_use]
    pub fn new(kek_id: impl Into<String>, key: [u8; 32]) -> Self {
        Self {
            kek_id: kek_id.into(),
            key,
        }
    }
}

#[cfg(feature = "testing")]
impl KekSource for FixedKek {
    fn describe(&self) -> KekSourceInfo {
        KekSourceInfo {
            kind: "fixed",
            location: "in memory".to_string(),
            kek_id: self.kek_id.clone(),
            key_leaves_process: false,
        }
    }

    fn load<'a>(&'a self, env: &'a Env) -> SealFuture<'a, Arc<dyn KeySealer>> {
        Box::pin(async move {
            Ok(
                Arc::new(KekSealer::new(self.kek_id.clone(), self.key, env.clone()))
                    as Arc<dyn KeySealer>,
            )
        })
    }
}

/// Parse 32 raw key bytes or a base64url-encoded 32-byte key.
#[cfg(not(target_family = "wasm"))]
fn fixed_key(value: &[u8], source: &str) -> Result<[u8; 32], KeyStoreError> {
    if value.len() == 32 {
        let mut key = [0u8; 32];
        key.copy_from_slice(value);
        return Ok(key);
    }
    let text = core::str::from_utf8(value)
        .map_err(|_| KeyStoreError::KekUnavailable(format!("{source}: not UTF-8")))?;
    let text = text.trim();
    for engine in [
        base64::engine::general_purpose::URL_SAFE_NO_PAD,
        base64::engine::general_purpose::URL_SAFE,
        base64::engine::general_purpose::STANDARD,
    ] {
        if let Ok(bytes) = engine.decode(text) {
            if bytes.len() == 32 {
                let mut key = [0u8; 32];
                key.copy_from_slice(&bytes);
                return Ok(key);
            }
        }
    }
    Err(KeyStoreError::KekUnavailable(format!(
        "{source}: the value is not 32 bytes or base64url for 32 bytes"
    )))
}

/// Read and remove a KEK environment variable at process start.
///
/// Call this function in `main` before spawning background threads because
/// modifying process environment variables is unsafe while other threads run.
///
/// # Errors
/// Returns [`KeyStoreError::KekUnavailable`] when `name` is not set.
#[cfg(not(target_family = "wasm"))]
pub fn take_kek_variable(name: &str) -> Result<Zeroizing<String>, KeyStoreError> {
    let value = std::env::var(name).map_err(|_| {
        KeyStoreError::KekUnavailable(format!("environment variable {name} is not set"))
    })?;
    // SAFETY: the host invokes this function before spawning worker threads.
    unsafe { std::env::remove_var(name) };
    Ok(Zeroizing::new(value))
}

/// Key encryption key (KEK) loaded from a systemd encrypted credential.
#[cfg(not(target_family = "wasm"))]
#[derive(Debug, Clone)]
pub struct SystemdCredentialKek {
    /// Credential name inside `CREDENTIALS_DIRECTORY`.
    pub name: String,
    /// Stable KEK identifier.
    pub kek_id: String,
}

#[cfg(not(target_family = "wasm"))]
impl SystemdCredentialKek {
    /// Build a source for the systemd credential `name`.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            kek_id: format!("systemd-credential:{name}"),
            name,
        }
    }
}

#[cfg(not(target_family = "wasm"))]
impl KekSource for SystemdCredentialKek {
    fn describe(&self) -> KekSourceInfo {
        KekSourceInfo {
            kind: "systemd-credential",
            location: format!("$CREDENTIALS_DIRECTORY/{}", self.name),
            kek_id: self.kek_id.clone(),
            key_leaves_process: false,
        }
    }

    fn load<'a>(&'a self, env: &'a Env) -> SealFuture<'a, Arc<dyn KeySealer>> {
        Box::pin(async move {
            let dir = std::env::var_os("CREDENTIALS_DIRECTORY").ok_or_else(|| {
                KeyStoreError::KekUnavailable(
                    "CREDENTIALS_DIRECTORY is not set; start under systemd with LoadCredentialEncrypted"
                        .to_string(),
                )
            })?;
            let path = PathBuf::from(dir).join(&self.name);
            let value = std::fs::read(&path).map_err(|e| {
                KeyStoreError::KekUnavailable(format!("credential {}: {e}", path.display()))
            })?;
            let key = fixed_key(&value, &format!("credential {}", path.display()))?;
            Ok(
                Arc::new(KekSealer::new(self.kek_id.clone(), key, env.clone()))
                    as Arc<dyn KeySealer>,
            )
        })
    }
}

/// Key encryption key (KEK) loaded from a mounted secret file.
#[cfg(not(target_family = "wasm"))]
#[derive(Debug, Clone)]
pub struct SecretFileKek {
    /// Path to the secret file, such as `/run/secrets/agent-rpc-kek`.
    pub path: PathBuf,
    /// Stable KEK identifier derived from the path.
    pub kek_id: String,
}

#[cfg(not(target_family = "wasm"))]
impl SecretFileKek {
    /// Build a source for the secret file at `path`.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        Self {
            kek_id: format!("secret-file:{}", path.display()),
            path,
        }
    }

    fn read_key(&self) -> Result<[u8; 32], KeyStoreError> {
        let value = std::fs::read(&self.path).map_err(|error| {
            KeyStoreError::KekUnavailable(format!("secret file {}: {error}", self.path.display()))
        })?;
        fixed_key(&value, &format!("secret file {}", self.path.display()))
    }

    /// Load the secret file and accept legacy relative `secret-file:` KEK IDs.
    ///
    /// # Errors
    /// Returns [`KeyStoreError::KekUnavailable`] when the file is missing or
    /// does not contain a valid 32-byte key.
    pub fn load_with_relative_ids<'a>(
        &'a self,
        env: &'a Env,
    ) -> SealFuture<'a, Arc<dyn KeySealer>> {
        Box::pin(futures_util::future::lazy(move |_| {
            let key = self.read_key()?;
            Ok(Arc::new(
                KekSealer::new(self.kek_id.clone(), key, env.clone()).with_relative_file_ids(),
            ) as Arc<dyn KeySealer>)
        }))
    }
}

#[cfg(not(target_family = "wasm"))]
impl KekSource for SecretFileKek {
    fn describe(&self) -> KekSourceInfo {
        KekSourceInfo {
            kind: "secret-file",
            location: self.path.display().to_string(),
            kek_id: self.kek_id.clone(),
            key_leaves_process: false,
        }
    }

    fn load<'a>(&'a self, env: &'a Env) -> SealFuture<'a, Arc<dyn KeySealer>> {
        Box::pin(async move {
            let key = self.read_key()?;
            Ok(
                Arc::new(KekSealer::new(self.kek_id.clone(), key, env.clone()))
                    as Arc<dyn KeySealer>,
            )
        })
    }
}

/// Key encryption key (KEK) read from an interactive terminal passphrase prompt.
#[cfg(not(target_family = "wasm"))]
#[derive(Debug, Clone)]
pub struct PassphrasePromptKek {
    /// Stable KEK identifier.
    pub kek_id: String,
}

#[cfg(not(target_family = "wasm"))]
impl Default for PassphrasePromptKek {
    fn default() -> Self {
        Self {
            kek_id: "passphrase-prompt".to_string(),
        }
    }
}

#[cfg(not(target_family = "wasm"))]
impl KekSource for PassphrasePromptKek {
    fn describe(&self) -> KekSourceInfo {
        KekSourceInfo {
            kind: "passphrase-prompt",
            location: "the terminal".to_string(),
            kek_id: self.kek_id.clone(),
            key_leaves_process: false,
        }
    }

    fn load<'a>(&'a self, env: &'a Env) -> SealFuture<'a, Arc<dyn KeySealer>> {
        Box::pin(async move {
            use std::io::IsTerminal as _;
            if !std::io::stdin().is_terminal() {
                return Err(KeyStoreError::KekUnavailable(
                    "standard input is not a terminal, so the passphrase cannot be typed"
                        .to_string(),
                ));
            }
            let passphrase = rpassword::prompt_password("agent-rpc key encryption passphrase: ")
                .map_err(|e| {
                    KeyStoreError::KekUnavailable(format!("reading the passphrase: {e}"))
                })?;
            Ok(Arc::new(PassphraseSealer::new(
                self.kek_id.clone(),
                Zeroizing::new(passphrase),
                Argon2Params::default(),
                env.clone(),
            )) as Arc<dyn KeySealer>)
        })
    }
}

/// Key encryption key (KEK) loaded from an explicitly allowed environment variable.
#[cfg(not(target_family = "wasm"))]
#[derive(Debug, Clone)]
pub struct EnvironmentVariableKek {
    /// Environment variable name.
    pub name: String,
    /// Operator confirmation that reading the KEK from the environment is allowed.
    pub allow_environment_variable: bool,
    /// Stable KEK identifier.
    pub kek_id: String,
}

#[cfg(not(target_family = "wasm"))]
impl EnvironmentVariableKek {
    /// Build a source for environment variable `name`.
    #[must_use]
    pub fn new(name: impl Into<String>, allow_environment_variable: bool) -> Self {
        let name = name.into();
        Self {
            kek_id: format!("environment-variable:{name}"),
            name,
            allow_environment_variable,
        }
    }
}

#[cfg(not(target_family = "wasm"))]
impl KekSource for EnvironmentVariableKek {
    fn describe(&self) -> KekSourceInfo {
        KekSourceInfo {
            kind: "environment-variable",
            location: self.name.clone(),
            kek_id: self.kek_id.clone(),
            key_leaves_process: false,
        }
    }

    fn load<'a>(&'a self, env: &'a Env) -> SealFuture<'a, Arc<dyn KeySealer>> {
        Box::pin(async move {
            if !self.allow_environment_variable {
                return Err(KeyStoreError::KekUnavailable(format!(
                    "environment variable {} needs allow_environment_variable = true",
                    self.name
                )));
            }
            let value = take_kek_variable(&self.name)?;
            match fixed_key(
                value.as_bytes(),
                &format!("environment variable {}", self.name),
            ) {
                Ok(key) => Ok(
                    Arc::new(KekSealer::new(self.kek_id.clone(), key, env.clone()))
                        as Arc<dyn KeySealer>,
                ),
                Err(_) => Ok(Arc::new(PassphraseSealer::new(
                    self.kek_id.clone(),
                    Zeroizing::new(value.to_string()),
                    Argon2Params::default(),
                    env.clone(),
                )) as Arc<dyn KeySealer>),
            }
        })
    }
}

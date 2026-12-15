//! Identify the same personal Worker on the client and in the Cloudflare account.

use super::{error::SandboxError, ids::SlaveName};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const PERSONAL_HOST_VERSION: u8 = 2;

/// The immutable account, owner, and plane of a personal Worker.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "PersonalHostFields")]
pub struct PersonalHostKey {
    version: u8,
    account: String,
    name: SlaveName,
    owner: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PersonalHostFields {
    version: u8,
    account: String,
    name: String,
    owner: String,
}

impl TryFrom<PersonalHostFields> for PersonalHostKey {
    type Error = SandboxError;

    fn try_from(fields: PersonalHostFields) -> Result<Self, Self::Error> {
        if fields.version != PERSONAL_HOST_VERSION {
            return Err(SandboxError::InvalidSpec {
                field: "personal host".into(),
                reason: "unsupported identity version".into(),
            });
        }
        Self::new(&fields.account, &fields.owner, &fields.name)
    }
}

impl PersonalHostKey {
    /// Construct a key from the verified account, owner email, and plane name.
    ///
    /// # Errors
    /// Returns an error if the account, owner email, or remote host name is invalid.
    pub fn new(account: &str, owner: &str, name: &str) -> Result<Self, SandboxError> {
        if account.len() != 32 || !account.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(SandboxError::InvalidSpec {
                field: "personal host account".into(),
                reason: "select a 32-digit hexadecimal Cloudflare account identifier".into(),
            });
        }
        let name: SlaveName = name.to_ascii_lowercase().parse()?;
        if name.as_str() == "local" || !valid_email(owner) {
            return Err(SandboxError::InvalidSpec {
                field: "personal host".into(),
                reason: "select a remote host name and an exact owner email".into(),
            });
        }
        Ok(Self {
            version: PERSONAL_HOST_VERSION,
            account: account.to_ascii_lowercase(),
            name,
            owner: owner.to_ascii_lowercase(),
        })
    }

    /// Return the Cloudflare account identifier.
    #[must_use]
    pub fn account(&self) -> &str {
        &self.account
    }

    /// Return the registered host name.
    #[must_use]
    pub fn name(&self) -> &str {
        self.name.as_str()
    }

    /// Return the owner email used for this personal host.
    #[must_use]
    pub fn owner(&self) -> &str {
        &self.owner
    }

    /// Hash the format identifier and all three fields with big-endian 64-bit byte lengths.
    #[must_use]
    pub fn digest(&self) -> String {
        let mut digest = Sha256::new();
        digest.update(b"ewe-sandbox-personal-host-v2");
        for field in [self.account(), self.owner(), self.name()] {
            digest.update((field.len() as u64).to_be_bytes());
            digest.update(field.as_bytes());
        }
        format!("{:x}", digest.finalize())
    }
}

pub(crate) fn valid_email(value: &str) -> bool {
    value.split_once('@').is_some_and(|(local, domain)| {
        !local.is_empty()
            && !domain.is_empty()
            && !domain.contains('@')
            && value
                .bytes()
                .all(|byte| byte.is_ascii_graphic() && byte != b'*')
    })
}

/// Identity returned only after the Worker verifies the caller's Access assertion.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersonalHostSession {
    /// The immutable personal host selected by its owner.
    pub host: PersonalHostKey,
    /// The verified email from this caller's assertion.
    pub signed_in_email: String,
    /// The immutable Access application identifier.
    pub application: String,
    /// The Access application audience the Worker required.
    pub audience: String,
}

/// Read the verified caller and owner identities from the personal Worker.
pub const SESSION_PATH: &str = "/ewe-sandbox/personal/v1/session";

/// Submit a grant to the coordinator for this Worker.
pub const GRANT_PATH: &str = "/ewe-sandbox/personal/v1/grants";

/// The exact email submitted to the coordinator and confirmed by provider readback.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersonalGrant {
    /// Email that is allowed to sign in to this application.
    pub email: String,
}

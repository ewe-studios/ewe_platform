//! Identify the same personal Worker on the client and in the Cloudflare account.

use super::{error::SandboxError, ids::SlaveName};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// A registered host name and the email of its owner.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "PersonalHostFields")]
pub struct PersonalHostKey {
    name: SlaveName,
    owner: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PersonalHostFields {
    name: String,
    owner: String,
}

impl TryFrom<PersonalHostFields> for PersonalHostKey {
    type Error = SandboxError;

    fn try_from(fields: PersonalHostFields) -> Result<Self, Self::Error> {
        Self::new(&fields.name, &fields.owner)
    }
}

impl PersonalHostKey {
    /// Construct a key from the host name and the exact email verified for its owner.
    ///
    /// # Errors
    /// Returns an error for the reserved local host, an invalid name, or an invalid email.
    pub fn new(name: &str, owner: &str) -> Result<Self, SandboxError> {
        let name: SlaveName = name.to_ascii_lowercase().parse()?;
        if name.as_str() == "local" || !valid_email(owner) {
            return Err(SandboxError::InvalidSpec {
                field: "personal host".into(),
                reason: "select a remote host name and an exact owner email".into(),
            });
        }
        Ok(Self {
            name,
            owner: owner.to_ascii_lowercase(),
        })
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

    /// Hash the format identifier and both fields with big-endian 64-bit byte lengths.
    #[must_use]
    pub fn digest(&self) -> String {
        let mut digest = Sha256::new();
        digest.update(b"ewe-sandbox-personal-host-v1");
        for field in [self.name.as_str(), self.owner()] {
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

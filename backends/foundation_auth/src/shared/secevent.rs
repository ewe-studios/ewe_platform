//! Request-for-Comments (RFC) 8417 Security Event Tokens (SETs).
//!
//! A SET describes a security event about a subject, such as account
//! disablement or an identifier change. Unlike an access token, a SET carries
//! no expiration (`exp`) claim and uses the JSON Web Signature (JWS) header
//! type `secevent+jwt`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Required JWS `typ` header value for an RFC 8417 Security Event Token.
pub const SECEVENT_TYP: &str = "secevent+jwt";

/// Event URI for a disabled account.
pub const EVENT_ACCOUNT_DISABLED: &str =
    "https://schemas.openid.net/secevent/risc/event-type/account-disabled";

/// Event URI for a re-enabled account.
pub const EVENT_ACCOUNT_ENABLED: &str =
    "https://schemas.openid.net/secevent/risc/event-type/account-enabled";

/// Event URI for a purged account.
pub const EVENT_ACCOUNT_PURGED: &str =
    "https://schemas.openid.net/secevent/risc/event-type/account-purged";

/// Event URI for a changed account identifier.
pub const EVENT_IDENTIFIER_CHANGED: &str =
    "https://schemas.openid.net/secevent/risc/event-type/identifier-changed";

/// Event URI for a merged identity pair.
pub const EVENT_IDENTITY_MERGED: &str =
    "https://schemas.ewe.dev/secevent/event-type/identity-merged";

/// Subject identifier format defined by RFC 8417 (`iss_sub`).
pub const SUBJECT_FORMAT_ISS_SUB: &str = "iss_sub";

/// Security event types supported by the identity provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecurityEventKind {
    /// The subject account is disabled.
    AccountDisabled,
    /// The subject account is enabled again.
    AccountEnabled,
    /// The subject account is permanently purged.
    AccountPurged,
    /// An account identifier (for example username or email) changed.
    IdentifierChanged {
        /// Optional new identifier value.
        #[serde(skip_serializing_if = "Option::is_none")]
        new_value: Option<String>,
    },
    /// Two identities merged into one primary subject.
    IdentityMerged {
        /// Surviving primary subject identifier.
        primary_sub: String,
        /// Merged secondary subject identifier.
        merged_sub: String,
    },
}

impl SecurityEventKind {
    /// Return the canonical event type URI for this event.
    #[must_use]
    pub const fn event_type_uri(&self) -> &'static str {
        match self {
            Self::AccountDisabled => EVENT_ACCOUNT_DISABLED,
            Self::AccountEnabled => EVENT_ACCOUNT_ENABLED,
            Self::AccountPurged => EVENT_ACCOUNT_PURGED,
            Self::IdentifierChanged { .. } => EVENT_IDENTIFIER_CHANGED,
            Self::IdentityMerged { .. } => EVENT_IDENTITY_MERGED,
        }
    }

    /// Encode this event payload as a JSON object.
    #[must_use]
    pub fn to_payload(&self) -> Value {
        match self {
            Self::AccountDisabled | Self::AccountEnabled | Self::AccountPurged => {
                serde_json::json!({})
            }
            Self::IdentifierChanged { new_value } => match new_value {
                Some(value) => serde_json::json!({ "new-value": value }),
                None => serde_json::json!({}),
            },
            Self::IdentityMerged {
                primary_sub,
                merged_sub,
            } => serde_json::json!({
                "primary_sub": primary_sub,
                "merged_sub": merged_sub,
            }),
        }
    }

    /// Decode an event from its URI and payload object.
    #[must_use]
    pub fn from_entry(uri: &str, payload: &Value) -> Option<Self> {
        match uri {
            EVENT_ACCOUNT_DISABLED => Some(Self::AccountDisabled),
            EVENT_ACCOUNT_ENABLED => Some(Self::AccountEnabled),
            EVENT_ACCOUNT_PURGED => Some(Self::AccountPurged),
            EVENT_IDENTIFIER_CHANGED => Some(Self::IdentifierChanged {
                new_value: payload
                    .get("new-value")
                    .and_then(Value::as_str)
                    .map(String::from),
            }),
            EVENT_IDENTITY_MERGED => {
                let primary_sub = payload.get("primary_sub")?.as_str()?.to_string();
                let merged_sub = payload.get("merged_sub")?.as_str()?.to_string();
                Some(Self::IdentityMerged {
                    primary_sub,
                    merged_sub,
                })
            }
            _ => None,
        }
    }
}

/// Subject claim (`sub_id`) using the RFC 8417 `iss_sub` format.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecurityEventSubject {
    /// Subject identifier format; must be `"iss_sub"`.
    pub format: String,
    /// Issuer URL of the subject.
    pub iss: String,
    /// Subject identifier inside the issuer.
    pub sub: String,
}

impl SecurityEventSubject {
    /// Create a subject identifier in the `iss_sub` format.
    #[must_use]
    pub fn iss_sub(iss: impl Into<String>, sub: impl Into<String>) -> Self {
        Self {
            format: SUBJECT_FORMAT_ISS_SUB.to_string(),
            iss: iss.into(),
            sub: sub.into(),
        }
    }
}

/// RFC 8417 Security Event Token payload.
///
/// This struct intentionally omits `exp` because SETs are statements of past
/// events and must never expire as authentication tokens do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecurityEventToken {
    /// Issuer URL that produced the event.
    pub iss: String,
    /// Unique event identifier.
    pub jti: String,
    /// Event issue time in Unix epoch seconds.
    pub iat: u64,
    /// Intended receiver audience.
    pub aud: String,
    /// Map of event type URIs to event payloads.
    pub events: Map<String, Value>,
    /// Optional subject identifier in `iss_sub` format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_id: Option<SecurityEventSubject>,
}

impl SecurityEventToken {
    /// Build a SET containing one [`SecurityEventKind`].
    #[must_use]
    pub fn new(
        iss: impl Into<String>,
        aud: impl Into<String>,
        jti: impl Into<String>,
        iat: u64,
        sub_id: Option<SecurityEventSubject>,
        kind: &SecurityEventKind,
    ) -> Self {
        let mut events = Map::new();
        events.insert(kind.event_type_uri().to_string(), kind.to_payload());
        Self {
            iss: iss.into(),
            jti: jti.into(),
            iat,
            aud: aud.into(),
            events,
            sub_id,
        }
    }

    /// Parse all recognized [`SecurityEventKind`] entries in `events`.
    #[must_use]
    pub fn event_kinds(&self) -> Vec<SecurityEventKind> {
        self.events
            .iter()
            .filter_map(|(uri, payload)| SecurityEventKind::from_entry(uri, payload))
            .collect()
    }

    /// Return the subject identifier (`sub`) if `sub_id` is present.
    #[must_use]
    pub fn subject_sub(&self) -> Option<&str> {
        self.sub_id.as_ref().map(|s| s.sub.as_str())
    }
}

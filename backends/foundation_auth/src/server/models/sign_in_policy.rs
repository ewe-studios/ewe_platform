//! Sign-in method and registration policy models for instance and tenant scopes.

use std::collections::BTreeMap;

use derive_more::{Display, Error};
use serde::{Deserialize, Serialize};

/// Canonical sign-in method supported by the identity provider.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SignInMethod {
    /// Email and password sign-in.
    Password,
    /// WebAuthn or FIDO2 passkey sign-in. Always enabled on every instance and tenant.
    Passkey,
    /// Passwordless sign-in link sent by email.
    EmailMagicLink,
    /// Passwordless one-time password (OTP) code sent by email.
    EmailOtp,
    /// Upstream Google OAuth 2.0 or `OpenID` Connect (OIDC) sign-in.
    SocialGoogle,
    /// Upstream Facebook OAuth 2.0 sign-in.
    SocialFacebook,
    /// Upstream X OAuth 2.0 sign-in.
    SocialX,
}

impl SignInMethod {
    /// All seven canonical sign-in methods in stable display order.
    pub const ALL: [Self; 7] = [
        Self::Passkey,
        Self::Password,
        Self::EmailMagicLink,
        Self::EmailOtp,
        Self::SocialGoogle,
        Self::SocialFacebook,
        Self::SocialX,
    ];

    /// Return the canonical wire and database slug for this method.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Password => "password",
            Self::Passkey => "passkey",
            Self::EmailMagicLink => "email_magic_link",
            Self::EmailOtp => "email_otp",
            Self::SocialGoogle => "google",
            Self::SocialFacebook => "facebook",
            Self::SocialX => "x",
        }
    }

    /// Return `true` when the method cannot be disabled.
    #[must_use]
    pub const fn is_always_enabled(self) -> bool {
        matches!(self, Self::Passkey)
    }

    /// Return the default enabled state when no override row exists.
    #[must_use]
    pub const fn default_enabled(self) -> bool {
        matches!(self, Self::Passkey)
    }

    /// Return `true` when the method delegates sign-in to an upstream social provider.
    #[must_use]
    pub const fn is_social(self) -> bool {
        matches!(
            self,
            Self::SocialGoogle | Self::SocialFacebook | Self::SocialX
        )
    }

    /// Parse a canonical method slug into a [`SignInMethod`].
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "password" => Some(Self::Password),
            "passkey" => Some(Self::Passkey),
            "email_magic_link" => Some(Self::EmailMagicLink),
            "email_otp" => Some(Self::EmailOtp),
            "google" => Some(Self::SocialGoogle),
            "facebook" => Some(Self::SocialFacebook),
            "x" => Some(Self::SocialX),
            _ => None,
        }
    }

    /// Map an upstream social provider identifier to its canonical [`SignInMethod`].
    ///
    /// Treats the legacy `"twitter"` slug as an alias for [`Self::SocialX`].
    #[must_use]
    pub fn from_social_provider(provider_id: &str) -> Option<Self> {
        match provider_id.trim().to_ascii_lowercase().as_str() {
            "google" => Some(Self::SocialGoogle),
            "facebook" => Some(Self::SocialFacebook),
            "x" | "twitter" => Some(Self::SocialX),
            _ => None,
        }
    }
}

impl core::fmt::Display for SignInMethod {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for SignInMethod {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for SignInMethod {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown sign-in method: {raw}")))
    }
}

/// Self-registration policy for the instance or one tenant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RegistrationMode {
    /// Only invited accounts and platform owner setup can register.
    #[default]
    InviteOnly,
    /// Public self-registration endpoints accept new accounts.
    Open,
}

impl RegistrationMode {
    /// Return the canonical database and wire string for this mode.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InviteOnly => "invite_only",
            Self::Open => "open",
        }
    }

    /// Parse a stored mode string into a [`RegistrationMode`].
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "invite_only" => Some(Self::InviteOnly),
            "open" => Some(Self::Open),
            _ => None,
        }
    }
}

impl core::fmt::Display for RegistrationMode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Instance-level toggle and configuration status for one sign-in method.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstanceSignInMethodStatus {
    /// Canonical sign-in method identifier.
    pub method: SignInMethod,
    /// Whether the instance allows this method.
    pub enabled: bool,
    /// Whether the method cannot be disabled.
    pub always_enabled: bool,
    /// Whether required provider credentials exist. Always `true` for non-social methods.
    pub configured: bool,
}

/// Instance-level sign-in method and registration policy response.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstanceSignInPolicy {
    /// Effective instance registration mode.
    pub registration_mode: RegistrationMode,
    /// Legacy combined view mapped to `tenant_allowed_methods`.
    pub methods: Vec<InstanceSignInMethodStatus>,
    /// Panel 1: Platform administrator sign-in methods. Passkey is always enabled.
    pub platform_methods: Vec<InstanceSignInMethodStatus>,
    /// Panel 2: Sign-in methods that tenants may see and enable. Passkey is always allowed.
    pub tenant_allowed_methods: Vec<InstanceSignInMethodStatus>,
    /// Identifier of the administrator who last changed instance settings, if any.
    pub updated_by: Option<String>,
    /// Last update timestamp in Unix milliseconds.
    pub updated_at: i64,
}

impl InstanceSignInPolicy {
    /// Return `true` when tenants are allowed to enable `method` (Panel 2).
    #[must_use]
    pub fn is_enabled(&self, method: SignInMethod) -> bool {
        if method.is_always_enabled() {
            return true;
        }
        self.tenant_allowed_methods
            .iter()
            .find(|entry| entry.method == method)
            .is_some_and(|entry| entry.enabled)
    }

    /// Return `true` when platform administrator sign-in allows `method` (Panel 1).
    #[must_use]
    pub fn is_platform_enabled(&self, method: SignInMethod) -> bool {
        if method.is_always_enabled() {
            return true;
        }
        self.platform_methods
            .iter()
            .find(|entry| entry.method == method)
            .is_some_and(|entry| entry.enabled)
    }
}

/// Per-tenant toggle, instance gate, and effective state for one sign-in method.
// Wire DTO exposes one explicit boolean flag per independent status bit.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TenantSignInMethodStatus {
    /// Canonical sign-in method identifier.
    pub method: SignInMethod,
    /// Stored tenant toggle (`true` for passkey; defaults to `false` for optional methods).
    pub tenant_enabled: bool,
    /// Tenant-allowed platform gate from Panel 2 (`true` for passkey).
    pub instance_enabled: bool,
    /// Final runtime decision (`tenant_enabled && instance_enabled`, always `true` for passkey).
    pub effective_enabled: bool,
    /// Whether the Tenant Portal displays this method (`false` when disallowed by `SuperAdmin`).
    pub visible_to_tenant: bool,
    /// Whether the method cannot be disabled.
    pub always_enabled: bool,
    /// Whether required provider credentials exist in this tenant scope. Always `true` for non-social methods.
    pub configured: bool,
}

/// Per-tenant sign-in method and registration policy response.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TenantSignInPolicy {
    /// Target tenant identifier.
    pub tenant_id: String,
    /// Effective registration mode after applying the instance ceiling.
    pub registration_mode: RegistrationMode,
    /// Stored tenant registration mode (defaults to `invite_only`).
    pub tenant_registration_mode: RegistrationMode,
    /// Current instance registration mode ceiling.
    pub instance_registration_mode: RegistrationMode,
    /// Status for each of the seven canonical sign-in methods, including `visible_to_tenant`.
    pub methods: Vec<TenantSignInMethodStatus>,
    /// Filtered list containing only methods allowed for tenants (`visible_to_tenant == true`).
    pub visible_methods: Vec<TenantSignInMethodStatus>,
    /// Identifier of the actor who last changed tenant settings, if any.
    pub updated_by: Option<String>,
    /// Last update timestamp in Unix milliseconds.
    pub updated_at: i64,
}

/// Public tenant branding summary returned by sign-in method discovery.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TenantBrandingSummary {
    /// Immutable tenant identifier.
    pub id: String,
    /// Tenant subdomain slug.
    pub subdomain: String,
    /// Display name for the tenant.
    pub name: String,
}

/// Public sign-in method entry returned by discovery.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoverySignInMethod {
    /// Canonical sign-in method identifier.
    pub method: SignInMethod,
    /// Always `true` because discovery returns only enabled methods.
    pub enabled: bool,
    /// Whether the method cannot be disabled.
    pub always_enabled: bool,
    /// Whether provider credentials exist.
    pub configured: bool,
}

/// Public discovery payload returned by `GET /api/auth/sign-in-methods`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignInMethodsDiscovery {
    /// Policy scope (`"instance"` or `"tenant"`).
    pub scope: String,
    /// Tenant branding summary when scoped to a tenant.
    pub tenant: Option<TenantBrandingSummary>,
    /// Effective registration mode for the target scope.
    pub registration_mode: RegistrationMode,
    /// Canonical identifiers of all effective enabled sign-in methods.
    pub enabled_methods: Vec<SignInMethod>,
    /// Detailed entries for effective enabled sign-in methods.
    pub methods: Vec<DiscoverySignInMethod>,
}

/// Request payload for `PUT /api/auth/admin/security/sign-in-methods` and
/// `PUT /api/auth/tenants/{tenant_id}/sign-in-methods`.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct UpdateSignInPolicyRequest {
    /// Optional legacy map that updates both panels on the instance endpoint,
    /// or tenant toggles on the tenant endpoint.
    #[serde(default)]
    pub methods: Option<BTreeMap<String, bool>>,
    /// Optional Panel 1 update for platform administrator sign-in methods.
    /// Ignored on tenant endpoints.
    #[serde(default)]
    pub platform_methods: Option<BTreeMap<String, bool>>,
    /// Optional Panel 2 update for tenant-allowed sign-in methods.
    /// Ignored on tenant endpoints.
    #[serde(default)]
    pub tenant_allowed_methods: Option<BTreeMap<String, bool>>,
    /// Optional registration mode update (`invite_only` or `open`).
    #[serde(default)]
    pub registration_mode: Option<RegistrationMode>,
}

/// Typed validation and storage errors for sign-in policy operations.
#[derive(Debug, Display, Error, PartialEq, Eq)]
pub enum SignInPolicyError {
    /// Attempted to disable the always-on `passkey` sign-in method.
    #[display("passkey sign-in is always enabled and cannot be disabled")]
    PasskeyAlwaysEnabled,
    /// Supplied an unrecognized sign-in method slug.
    #[display("unknown sign-in method: {_0}")]
    UnknownMethod(#[error(not(source))] String),
    /// Tenant tried to enable an optional method disabled at the instance level.
    #[display("sign-in method '{_0}' is disabled at the instance level")]
    MethodDisabledOnInstance(#[error(not(source))] SignInMethod),
    /// Tenant tried to set `open` registration while the instance is `invite_only`.
    #[display("open registration cannot be enabled while instance registration is invite_only")]
    OpenRegistrationNotAllowed,
    /// Request combined a tenant parameter and a client ID bound to a different tenant.
    #[display("client_id does not belong to the requested tenant")]
    TenantClientMismatch,
    /// Target tenant was not found.
    #[display("tenant not found: {_0}")]
    TenantNotFound(#[error(not(source))] String),
    /// Requested OAuth client identifier was not found.
    #[display("unknown client_id: {_0}")]
    ClientNotFound(#[error(not(source))] String),
    /// Underlying SQL storage failure.
    #[display("storage error: {_0}")]
    Storage(#[error(not(source))] String),
}

impl SignInPolicyError {
    /// Map this error to `(http_status, error_code)`.
    #[must_use]
    pub const fn http_status_and_code(&self) -> (u16, &'static str) {
        match self {
            Self::PasskeyAlwaysEnabled => (400, "passkey_always_enabled"),
            Self::UnknownMethod(_) => (400, "unknown_sign_in_method"),
            Self::MethodDisabledOnInstance(_) => (400, "sign_in_method_not_enabled_on_instance"),
            Self::OpenRegistrationNotAllowed => (400, "registration_open_not_allowed"),
            Self::TenantClientMismatch => (400, "tenant_client_mismatch"),
            Self::TenantNotFound(_) | Self::ClientNotFound(_) => (404, "not_found"),
            Self::Storage(_) => (500, "server_error"),
        }
    }
}

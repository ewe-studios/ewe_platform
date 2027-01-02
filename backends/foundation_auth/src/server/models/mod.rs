//! `IdP` server data models.

pub mod client;
pub mod code;
pub mod passkey;
pub mod sign_in_policy;
pub mod token;
pub mod tos;
pub mod user;
pub mod vault;

// Provider models are cross-platform (pure serde) and live in `shared/provider.rs`
// so the upstream broker client can run on wasm/Workers too. Re-exported here to
// preserve the `server::models::provider::*` path used across the server module.
pub use crate::shared::provider;

pub use client::OAuthClient;
pub use code::{AuthorizationCode, DeviceCode};
pub use passkey::Passkey;
pub use provider::{ProviderMapping, ProviderType, ProviderUpdate, UpstreamProvider};
pub use sign_in_policy::{
    DiscoverySignInMethod, InstanceSignInMethodStatus, InstanceSignInPolicy, RegistrationMode,
    SignInMethod, SignInMethodsDiscovery, SignInPolicyError, TenantBrandingSummary,
    TenantSignInMethodStatus, TenantSignInPolicy, UpdateSignInPolicyRequest,
};
pub use token::RefreshToken;
pub use tos::{PendingLogin, TosAcceptance, TosCodeRecord, TosVersion};
pub use user::User;
pub use vault::{
    AllVaultsResponse, SocialProviderSetupResponse, UpdateVaultSecretRequest,
    UpsertSocialProviderRequest, VaultError, VaultScope, VaultSecretMetadata, VaultSummary,
    WriteVaultSecretRequest, DEFAULT_SECRET_CATEGORY, MASKED_SECRET_VALUE,
};

//! `IdP` server business logic services.

pub mod audit_service;
pub mod client_service;
pub mod email_login_service;
pub mod mfa_service;
pub mod pending_sign_in_store;
pub mod platform_setup;
pub mod pow_service;
pub mod provider_service;
pub mod provisioning_service;
pub mod security_events_service;
pub mod session_service;
pub mod tenant_cedar;
pub mod token_service;
pub mod tos_service;
pub mod upstream_identity_provider;
pub mod user_service;
pub mod webauthn_service;

pub use audit_service::{
    AuditError, AuditOutcome, AuditRecord, AuditSink, MemoryAuditSink, NoopAuditSink, SqlAuditSink,
};
pub use client_service::{create_client_record, ClientServiceError};
pub use email_login_service::{EmailLoginError, EmailLoginService};
pub use mfa_service::{EncryptedSecret, MfaChallengeRecord, MfaService, TotpEnrollment};
pub use pending_sign_in_store::{PendingSignInStore, PENDING_SIGN_IN_PREFIX};
pub use platform_setup::{
    build_setup_link, complete_platform_ownership, constant_time_secret_eq,
    ensure_initial_setup_email_sent, is_ownership_path, platform_has_owner,
    pre_setup_api_lockdown_response, resend_setup_email, send_platform_setup_email,
    DirectOwnershipSetupRequest, MISSING_OWNER_EMAIL_MSG, MISSING_SETUP_SECRET_MSG,
    SETUP_EMAIL_SENT_KEY,
};
pub use pow_service::{PowChallenge, PowService, PowSolution};
pub use provider_service::{ProviderCrypto, ProviderService, ProviderServiceError};
pub use security_events_service::{
    InMemorySecurityEventPublisher, NoopSecurityEventPublisher, SecurityEventError,
    SecurityEventPublisher, SecurityEventsService,
};
pub use session_service::{SessionService, SessionServiceError};
pub use token_service::{TokenPair, TokenService, TokenServiceError};
pub use tos_service::{TosAcceptError, TosChallenge, TosService};
pub use upstream_identity_provider::UpstreamIdentityProvider;
pub use user_service::{hash_password, validate_password, verify_password, UserServiceError};
pub use webauthn_service::{
    PasskeyLoginFinishRequest, PasskeyLoginStartRequest, WebAuthnAuthFinishRequest,
    WebAuthnAuthOptions, WebAuthnRegisterFinishRequest, WebAuthnRegistrationOptions,
    WebAuthnService,
};

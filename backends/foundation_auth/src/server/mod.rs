pub mod config;
pub mod handlers;
pub mod idp_server;
pub mod models;
pub mod services;
pub mod storage;

pub use config::{normalize_origin, IdpConfig, PasswordPolicy, TotpKeyRing};
#[cfg(not(target_family = "wasm"))]
pub use handlers::ServeAdapter;
pub use handlers::{
    CallerIdentity, CredentialKind, DeviceAuthResponse, HandlerResponse, IdpError, IdpHandlerCore,
    OidcDiscoveryDocument, RouteAccessPolicy,
};
pub use idp_server::IdpServer;
pub use models::{AuthorizationCode, DeviceCode, OAuthClient, RefreshToken, User};
pub use services::{
    create_client_record, hash_password, validate_password, verify_password, AuditError,
    AuditOutcome, AuditRecord, AuditSink, ClientServiceError, EmailLoginError, EmailLoginService,
    InMemorySecurityEventPublisher, MemoryAuditSink, NoopAuditSink, NoopSecurityEventPublisher,
    PendingSignInStore, SecurityEventError, SecurityEventPublisher, SecurityEventsService,
    SessionService, SessionServiceError, SqlAuditSink, TokenPair, TokenService, TokenServiceError,
    UserServiceError, DirectOwnershipSetupRequest, MISSING_OWNER_EMAIL_MSG,
    MISSING_SETUP_SECRET_MSG, SETUP_EMAIL_SENT_KEY, build_setup_link, complete_platform_ownership,
    constant_time_secret_eq, ensure_initial_setup_email_sent, is_ownership_path,
    platform_has_owner, pre_setup_api_lockdown_response, resend_setup_email,
    send_platform_setup_email,
};
pub use storage::{
    count_active_admins, find_client_by_id, find_user_by_email, update_user_metadata,
    HandlerStorage, StorageOpError,
};

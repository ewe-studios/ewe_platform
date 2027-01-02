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
pub use models::{
    AuthorizationCode, DeviceCode, DiscoverySignInMethod, InstanceSignInMethodStatus,
    InstanceSignInPolicy, OAuthClient, RefreshToken, RegistrationMode, SignInMethod,
    SignInMethodsDiscovery, SignInPolicyError, TenantBrandingSummary, TenantSignInMethodStatus,
    TenantSignInPolicy, UpdateSignInPolicyRequest, User,
};
pub use services::{
    create_client_record, hash_password, validate_password, verify_password, AuditError,
    AuditOutcome, AuditRecord, AuditSink, ClientServiceError, EmailLoginError, EmailLoginService,
    InMemorySecurityEventPublisher, MemoryAuditSink, NoopAuditSink, NoopSecurityEventPublisher,
    PendingSignInStore, SecurityEventError, SecurityEventPublisher, SecurityEventsService,
    SessionService, SessionServiceError, SignInPolicyService, SqlAuditSink, TokenPair,
    TokenService, TokenServiceError,
    UserServiceError,
};
pub use storage::{
    count_active_admins, find_client_by_id, find_user_by_email, update_user_metadata,
    HandlerStorage, StorageOpError,
};

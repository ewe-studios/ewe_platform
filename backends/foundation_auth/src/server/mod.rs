pub mod config;
pub mod handlers;
pub mod idp_server;
pub mod models;
pub mod services;
pub mod storage;

pub use config::{normalize_origin, IdpConfig, PasswordPolicy, TotpKeyRing};
pub use handlers::{
    CallerIdentity, CredentialKind, DeviceAuthResponse, HandlerResponse, IdpError, IdpHandlerCore,
    OidcDiscoveryDocument, RouteAccessPolicy, ServeAdapter,
};
pub use idp_server::IdpServer;
pub use models::{AuthorizationCode, DeviceCode, OAuthClient, RefreshToken, User};
pub use services::{
    create_client_record, hash_password, validate_password, verify_password, AuditError,
    AuditOutcome, AuditRecord, AuditSink, ClientServiceError, InMemorySecurityEventPublisher,
    MemoryAuditSink, NoopAuditSink, NoopSecurityEventPublisher, PendingSignInStore,
    SecurityEventError, SecurityEventPublisher, SecurityEventsService, SessionService,
    SessionServiceError, SqlAuditSink, TokenPair, TokenService, TokenServiceError,
    UserServiceError,
};
pub use storage::{
    count_active_admins, find_client_by_id, find_user_by_email, update_user_metadata,
    HandlerStorage, StorageOpError,
};

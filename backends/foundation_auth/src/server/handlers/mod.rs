pub mod core;
pub mod multitenancy;
pub mod policy;
pub mod provider_admin;
pub mod routes;
#[cfg(not(target_family = "wasm"))]
pub mod serve_adapter;
pub mod sign_in_policy;
pub mod vault;

pub use self::core::{
    DeviceAuthResponse, HandlerResponse, IdpError, IdpHandlerCore, OidcDiscoveryDocument,
    TokenRequest, TokenResponse,
};
pub use policy::{CallerIdentity, CredentialKind, RouteAccessPolicy};
pub use routes::{route_for, Route, RouteDef, Verb, ROUTES};
#[cfg(not(target_family = "wasm"))]
pub use serve_adapter::ServeAdapter;

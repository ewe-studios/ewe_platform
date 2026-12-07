//! The trusted in-process caller of the agent host.
//!
//! WHY: a Worker or a Durable Object (DO) can host the agent runtime in its own
//! isolate. A caller inside that isolate must reach the service without the
//! network auth providers, and without a header that any other caller could
//! forge (issue #1367).
//!
//! WHAT: [`local_auth_info`] builds the checked [`AuthInfo`] from an explicit
//! [`Principal`]. The caller constructs the principal at the call site, so no
//! request header carries an identity.
//!
//! HOW: the auth interceptor keeps an [`AuthInfo`] that the request already
//! holds and does not run the transport providers (see
//! `foundation_connectrpc_auth::ClientAuthInner::check`). The local dispatch
//! inserts this value into the request extensions before it dispatches.

use foundation_auth::client_auth::{AuthInfo, AuthMethod, Principal};
use foundation_auth::AuthContext;

/// The checked identity of one local call.
///
/// `path` is the Connect procedure path, for the auth context. The caller
/// builds `principal`; a forged request header cannot reach this function.
#[must_use]
pub fn local_auth_info(path: &str, principal: Principal) -> AuthInfo {
    let mut context = AuthContext::new(path.to_string(), None, None);
    context.sub = Some(principal.subject.clone());
    AuthInfo::new(context).with_artifact(principal)
}

/// The principal of a same-isolate caller that names no credential.
///
/// A host uses it for its own calls into the agent runtime. The subject says
/// which host made the call, for the logs and the registry scope.
#[must_use]
pub fn local_principal(subject: impl Into<String>) -> Principal {
    Principal {
        subject: subject.into(),
        method: AuthMethod::Forwarded,
        roles: Vec::new(),
    }
}

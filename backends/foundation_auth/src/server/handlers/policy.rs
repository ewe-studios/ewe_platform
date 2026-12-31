//! Route access policies and caller identity types for the identity provider.
//!
//! Each route declares one [`RouteAccessPolicy`]. The dispatcher checks the
//! policy before it invokes any handler. This prevents new routes from
//! bypassing authentication by accident.

/// Credential class presented by a caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CredentialKind {
    /// Interactive browser session authenticated by a session cookie.
    BrowserSession,
    /// Standard OAuth 2.0 bearer access token.
    BearerToken,
    /// Model Context Protocol (MCP) scoped bearer token.
    McpToken,
    /// Service-to-service client credentials token.
    ServiceToken,
    /// Signed command-line interface (CLI) credential.
    SignedCli,
    /// Unauthenticated request.
    Anonymous,
}

impl CredentialKind {
    /// Return `true` when the credential is an interactive browser session.
    #[must_use]
    pub const fn is_session(self) -> bool {
        matches!(self, Self::BrowserSession)
    }

    /// Return `true` when the credential is anonymous.
    #[must_use]
    pub const fn is_anonymous(self) -> bool {
        matches!(self, Self::Anonymous)
    }
}

/// Verified identity of the caller for the current request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallerIdentity {
    /// Credential class used to authenticate the request.
    pub kind: CredentialKind,
    /// Subject identifier (user ID or client ID). Empty for anonymous callers.
    pub subject: String,
    /// Granted OAuth scopes for token credentials.
    pub scopes: Vec<String>,
    /// Audience claim (`aud`) for token credentials, if present.
    pub audience: Option<String>,
    /// Whether the caller holds active administrator privilege in primary storage.
    pub is_admin: bool,
    /// Session identifier when authenticated by [`CredentialKind::BrowserSession`].
    pub session_id: Option<String>,
}

impl CallerIdentity {
    /// Construct an unauthenticated caller identity.
    #[must_use]
    pub const fn anonymous() -> Self {
        Self {
            kind: CredentialKind::Anonymous,
            subject: String::new(),
            scopes: Vec::new(),
            audience: None,
            is_admin: false,
            session_id: None,
        }
    }

    /// Return `true` when the caller is unauthenticated.
    #[must_use]
    pub const fn is_anonymous(&self) -> bool {
        self.kind.is_anonymous()
    }

    /// Return `true` when the caller authenticated with a browser session cookie.
    #[must_use]
    pub const fn is_session(&self) -> bool {
        self.kind.is_session()
    }

    /// Return `true` when the caller holds the named OAuth scope.
    #[must_use]
    pub fn has_scope(&self, required: &str) -> bool {
        self.scopes.iter().any(|s| s == required)
    }

    /// Return `true` when the caller is an administrator or matches `target_user_id`.
    #[must_use]
    pub fn is_self_or_admin(&self, target_user_id: &str) -> bool {
        self.is_admin || (!self.subject.is_empty() && self.subject == target_user_id)
    }
}

/// Default-deny access policy attached to every [`super::routes::Route`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteAccessPolicy {
    /// Route accepts unauthenticated requests.
    Public,
    /// Route authenticates an OAuth client inside the handler.
    ClientAuth,
    /// Route requires an authenticated caller.
    Authenticated {
        /// Whether non-session bearer credentials may call this route.
        allow_bearer: bool,
        /// Scope required when authenticated with a non-session token.
        required_scope: Option<&'static str>,
        /// Whether the caller must match the path user ID or hold admin rights.
        require_self_or_admin: bool,
    },
    /// Route requires an administrator identity.
    Admin {
        /// Whether non-session bearer credentials may call this route.
        allow_bearer: bool,
    },
}

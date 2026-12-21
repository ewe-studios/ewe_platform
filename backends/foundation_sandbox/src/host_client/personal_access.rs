//! Register and renew personal host sessions with application-supplied storage.

use super::{HostCredentialStore, HostCredentials, HostEndpoint, NamedHostError};
use crate::shared::managed_oauth::{AccessClient, AccessGrant, AccessOAuthError};
use crate::shared::personal_host::{PersonalHostKey, PersonalHostSession};
use crate::shared::Secret;
use foundation_context::Ctx;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub(crate) fn named_oauth_error(error: &AccessOAuthError) -> super::NamedHostError {
    super::NamedHostError::TransportFailure {
        reason: error.to_string(),
    }
}

/// An Access grant bound to the Worker and user that verified it.
#[derive(Serialize, Deserialize)]
struct SavedGrant {
    session: PersonalHostSession,
    grant: AccessGrant,
}

/// The identity and grant to verify when registering a personal host.
pub struct PersonalAccessRegistration<'a> {
    /// The local host alias.
    pub name: super::HostName,
    /// The verified Worker endpoint.
    pub url: String,
    /// The host identity reported by the Worker.
    pub identity: super::HostIdentity,
    /// The account, owner, and plane that the Worker must report.
    pub expected_host: &'a PersonalHostKey,
    /// Whether the signed-in account must own the plane.
    pub require_owner: bool,
    /// The current Access grant.
    pub grant: AccessGrant,
}

/// Resolve private credentials with an application-supplied store and OAuth client.
pub struct ManagedAccessCredentials {
    ctx: Ctx,
    private: Arc<dyn HostCredentialStore>,
    oauth: AccessClient,
}

impl ManagedAccessCredentials {
    /// Use the host's credential backend and HTTP client.
    #[must_use]
    pub fn new(ctx: Ctx, private: Arc<dyn HostCredentialStore>, oauth: AccessClient) -> Self {
        Self {
            ctx,
            private,
            oauth,
        }
    }

    /// Bind a new grant to the identity returned by the protected Worker.
    ///
    /// # Errors
    /// Returns an error if the Worker's response or the grant is invalid.
    pub async fn encode_verified(
        &self,
        url: &str,
        grant: AccessGrant,
    ) -> Result<(PersonalHostSession, Secret), NamedHostError> {
        let session = self
            .oauth
            .personal_session(url, &grant)
            .await
            .map_err(|error| named_oauth_error(&error))?;
        let encoded = Self::encode(&SavedGrant {
            session: session.clone(),
            grant,
        })?;
        Ok((session, encoded))
    }

    fn encode(value: &SavedGrant) -> Result<Secret, NamedHostError> {
        serde_json::to_string(value)
            .map(Secret::new)
            .map_err(|_| NamedHostError::CredentialFailure)
    }

    /// Renew the selected credential even if its current access token is still valid.
    ///
    /// # Errors
    /// A direct or old registration needs a new sign-in. Stale writes preserve the current value.
    pub async fn refresh(
        &self,
        endpoint: &HostEndpoint,
        reference: &str,
    ) -> Result<(), NamedHostError> {
        let HostEndpoint::CloudflarePersonal { url, session } = endpoint else {
            return Err(match endpoint {
                HostEndpoint::CloudflareAccess { .. } => NamedHostError::PersonalSignInRequired,
                _ => NamedHostError::AccessEnrollmentRequired,
            });
        };
        self.access_for(url, session, reference, true)
            .await
            .map(|_| ())
    }

    async fn access_for(
        &self,
        url: &str,
        expected: &PersonalHostSession,
        reference: &str,
        force: bool,
    ) -> Result<Secret, NamedHostError> {
        let stored = self.private.read(reference).await?;
        let SavedGrant { session, grant } = serde_json::from_str(stored.expose())
            .map_err(|_| NamedHostError::PersonalSignInRequired)?;
        if &session != expected {
            return Err(NamedHostError::PersonalSignInRequired);
        }
        grant
            .verify_resource(url)
            .map_err(|error| named_oauth_error(&error))?;
        if !force
            && !grant
                .expires(&self.ctx)
                .map_err(|error| named_oauth_error(&error))?
        {
            return Ok(grant.access());
        }
        let renewed = self
            .oauth
            .refresh(&self.ctx, grant)
            .await
            .map_err(|error| named_oauth_error(&error))?;
        let refreshed = self
            .oauth
            .personal_session(url, &renewed)
            .await
            .map_err(|error| named_oauth_error(&error))?;
        if refreshed != session {
            return Err(NamedHostError::PersonalSignInRequired);
        }
        let access = renewed.access();
        let serialized = Self::encode(&SavedGrant {
            session,
            grant: renewed,
        })?;
        self.private
            .replace_if_current(&self.ctx, reference, &stored, &serialized)
            .await?;
        Ok(access)
    }

    /// Register an authenticated personal host with individual arguments.
    ///
    /// # Errors
    /// Returns an error for a conflicting host, changed credential scope, or storage failure.
    #[expect(
        clippy::too_many_arguments,
        reason = "preserve the published registration signature"
    )]
    pub async fn register(
        &self,
        registry: &dyn super::HostRegistry,
        name: super::HostName,
        url: String,
        identity: super::HostIdentity,
        expected_host: &PersonalHostKey,
        require_owner: bool,
        grant: AccessGrant,
    ) -> Result<super::RegisteredHost, NamedHostError> {
        self.register_personal(
            registry,
            PersonalAccessRegistration {
                name,
                url,
                identity,
                expected_host,
                require_owner,
                grant,
            },
        )
        .await
    }

    /// Register an authenticated personal host in the supplied host and credential stores.
    ///
    /// # Errors
    /// Returns an error for a conflicting host, changed credential scope, or storage failure.
    pub async fn register_personal(
        &self,
        registry: &dyn super::HostRegistry,
        request: PersonalAccessRegistration<'_>,
    ) -> Result<super::RegisteredHost, NamedHostError> {
        let PersonalAccessRegistration {
            name,
            url,
            identity,
            expected_host,
            require_owner,
            grant,
        } = request;
        let (session, saved) = self.encode_verified(&url, grant).await?;
        if name.is_local()
            || &session.host != expected_host
            || (require_owner
                && !session
                    .signed_in_email
                    .eq_ignore_ascii_case(expected_host.owner()))
        {
            return Err(NamedHostError::HostIdentityChanged { name });
        }
        let endpoint = HostEndpoint::CloudflarePersonal {
            url: url.clone(),
            session: session.clone(),
        };
        let mut registrations = registry
            .personal_hosts(&session.host)
            .await?
            .into_iter()
            .filter(|record| {
                matches!(&record.registration.endpoint,
                HostEndpoint::CloudflarePersonal { session: known, .. }
                    if known.signed_in_email == session.signed_in_email)
            });
        if let Some(previous) = registrations.next() {
            if registrations.next().is_some() {
                return Err(NamedHostError::AmbiguousHost { name });
            }
            if previous.identity != identity
                || previous.registration.name != name
                || previous.registration.endpoint != endpoint
            {
                return Err(NamedHostError::HostConflict { name });
            }
            self.replace_sign_in(&url, &previous.registration.credential, &saved)
                .await?;
            return Ok(previous);
        }

        let credential = self.private.insert(&self.ctx, &saved).await?;
        let registered = super::RegisteredHost {
            registration: super::HostRegistration {
                name,
                endpoint,
                credential,
            },
            identity,
        };
        if let Err(error) = registry.insert_host(registered.clone()).await {
            self.private
                .remove_if_current(&self.ctx, &registered.registration.credential, &saved)
                .await?;
            return Err(error);
        }
        Ok(registered)
    }

    /// Grant one email through the coordinator of the selected personal Worker.
    ///
    /// # Errors
    /// Returns an error for ambiguous hosts, invalid sign-ins, denied grants, or failed readback.
    pub async fn grant_selected(
        &self,
        registry: &dyn super::HostRegistry,
        name: &super::HostName,
        owner: Option<&str>,
        signed_in: Option<&str>,
        email: &str,
    ) -> Result<(), NamedHostError> {
        let host = registry.select_host(name, owner, signed_in).await?;
        let HostEndpoint::CloudflarePersonal { url, session } = &host.registration.endpoint else {
            return Err(NamedHostError::PersonalSignInRequired);
        };
        if !session
            .host
            .owner()
            .eq_ignore_ascii_case(&session.signed_in_email)
        {
            return Err(NamedHostError::TransportFailure {
                reason: "sign in as the personal Worker's owner to grant access".into(),
            });
        }
        let bearer = self
            .read_for(&host.registration.endpoint, &host.registration.credential)
            .await?;
        self.oauth
            .grant_email(url, &bearer, email)
            .await
            .map_err(|error| named_oauth_error(&error))
    }

    /// Renew the sign-in for a host from the application's registry.
    ///
    /// # Errors
    /// Returns an error for an unknown host or an invalid sign-in.
    pub async fn refresh_host(
        &self,
        registry: &dyn super::HostRegistry,
        name: &super::HostName,
    ) -> Result<(), NamedHostError> {
        self.refresh_selected(registry, name, None, None).await
    }

    /// Renew the selected identity when a registration name is ambiguous.
    ///
    /// # Errors
    /// Returns an error if the selection is ambiguous, unknown, or expired.
    pub async fn refresh_selected(
        &self,
        registry: &dyn super::HostRegistry,
        name: &super::HostName,
        owner: Option<&str>,
        signed_in: Option<&str>,
    ) -> Result<(), NamedHostError> {
        let host = registry.select_host(name, owner, signed_in).await?;
        self.refresh(&host.registration.endpoint, &host.registration.credential)
            .await
    }

    /// Update a verified sign-in without transferring a saved credential to a different user.
    ///
    /// # Errors
    /// Returns an error if the old session cannot be verified or another sign-in changed it.
    pub async fn replace_sign_in(
        &self,
        url: &str,
        reference: &str,
        saved: &Secret,
    ) -> Result<(), NamedHostError> {
        let old = self.private.read(reference).await?;
        let new: SavedGrant =
            serde_json::from_str(saved.expose()).map_err(|_| NamedHostError::CredentialFailure)?;
        let previous = if let Ok(scoped) = serde_json::from_str::<SavedGrant>(old.expose()) {
            scoped.session
        } else {
            let old_grant: AccessGrant = serde_json::from_str(old.expose())
                .map_err(|_| NamedHostError::PersonalSignInRequired)?;
            self.oauth
                .personal_session(url, &old_grant)
                .await
                .map_err(|error| named_oauth_error(&error))?
        };
        if previous != new.session {
            return Err(NamedHostError::PersonalSignInRequired);
        }
        self.private
            .replace_if_current(&self.ctx, reference, &old, saved)
            .await
    }
}

#[async_trait::async_trait]
impl HostCredentials for ManagedAccessCredentials {
    async fn read(&self, reference: &str) -> Result<Secret, NamedHostError> {
        self.private.read(reference).await
    }

    async fn read_for(
        &self,
        endpoint: &HostEndpoint,
        reference: &str,
    ) -> Result<Secret, NamedHostError> {
        match endpoint {
            HostEndpoint::CloudflarePersonal { url, session } => {
                self.access_for(url, session, reference, false).await
            }
            HostEndpoint::CloudflareAccess { .. } => Err(NamedHostError::PersonalSignInRequired),
            HostEndpoint::Cloudflare { .. } => Err(NamedHostError::AccessEnrollmentRequired),
            HostEndpoint::CloudflareToken { .. } => {
                self.private.read_for(endpoint, reference).await
            }
            _ => self.read(reference).await,
        }
    }
}

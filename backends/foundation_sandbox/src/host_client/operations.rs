//! Use verified hosts and saved routes for sandbox operations.

use std::sync::Arc;

use async_trait::async_trait;
use foundation_context::Ctx;
use serde::{Deserialize, Serialize};

use crate::shared::command::Command;
use crate::shared::control::{ExitReport, SandboxHandle, SandboxInfo, SandboxProvider};
use crate::shared::error::SandboxError;
use crate::shared::handles::ExecHandle;
use crate::shared::ids::SlaveName;
use crate::shared::rpc::messages::ProbeResponse;
use crate::shared::spec::SandboxSpec;
use crate::shared::task_history::{TaskCaller, TaskScope};
use crate::shared::Secret;

use super::{resolve_sandbox_route, HostIdentity, HostName, NamedHostError, SandboxRoute};

#[cfg(feature = "deploy-cloudflare-cli")]
pub(crate) fn probe_timeout(seconds: u64) -> std::time::Duration {
    std::time::Duration::from_secs(seconds)
}

/// Public routing data for an enrolled `WireGuard` peer.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct WireGuardRoute {
    /// Resolve this outer host address on each connection.
    pub address: String,
    /// The outer User Datagram Protocol port.
    pub port: u16,
    /// The verified public key of the host peer.
    pub peer: [u8; 32],
}

/// A retained HTTPS authority and its authentication mode.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct NativeTlsTrust {
    /// The HTTPS origin used for certificate validation.
    pub url: String,
    /// The trusted certificate authority.
    pub ca_pem: String,
    /// An enrolled client certificate. If absent, the operator uses a bearer credential.
    pub client_cert_pem: Option<String>,
}

/// The endpoint to use when a client opens a host session.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum HostEndpoint {
    /// A Cloudflare deployment that serves the sandbox control plane.
    Cloudflare {
        /// The web address of the deployed control plane.
        url: String,
    },
    /// A personal Worker protected by its control-plane token.
    CloudflareToken {
        /// The verified service address.
        url: String,
        /// The immutable owner identity in the authenticated Worker response.
        host: crate::shared::personal_host::PersonalHostKey,
    },
    /// A Cloudflare control plane protected by Access Managed OAuth.
    CloudflareAccess {
        /// The verified service address.
        url: String,
    },
    /// A personal Worker and the verified user who signs in to its Access application.
    CloudflarePersonal {
        /// The verified service address.
        url: String,
        /// The identity returned by that authenticated personal Worker.
        session: crate::shared::personal_host::PersonalHostSession,
    },
    /// A native control plane that uses a private certificate authority.
    Https {
        /// The verified service address.
        url: String,
        /// The trusted certificate authority in PEM format.
        ca_pem: String,
    },
    /// A native control plane with mutual certificate authentication.
    HttpsMtls {
        /// The verified service address.
        url: String,
        /// The trusted certificate authority in PEM format.
        ca_pem: String,
        /// The enrolled client certificate in PEM format.
        client_cert_pem: String,
    },
    /// A native HTTPS service reached only through an enrolled `WireGuard` route.
    WireGuardTls {
        /// The verified tunnel peer and its address.
        route: WireGuardRoute,
        /// The management service authority, trust, and certificate.
        trust: NativeTlsTrust,
    },
    /// A control plane reachable through a paired `WireGuard` device.
    WireGuard {
        /// The host name or address to resolve on each connection.
        address: String,
        /// The port for the `WireGuard` handshake.
        port: u16,
    },
}

impl HostEndpoint {
    /// Return the current identity and address of a personal plane.
    #[must_use]
    pub fn personal_plane(&self) -> Option<(&crate::shared::personal_host::PersonalHostKey, &str)> {
        match self {
            Self::CloudflarePersonal { session, url } => Some((&session.host, url)),
            Self::CloudflareToken { host, url } => Some((host, url)),
            _ => None,
        }
    }

    #[cfg(any(
        feature = "host-registry-db",
        all(not(target_family = "wasm"), feature = "deployment-registry-files")
    ))]
    pub(super) fn personal_user(&self) -> Option<&str> {
        match self {
            Self::CloudflarePersonal { session, .. } => Some(&session.signed_in_email),
            Self::CloudflareToken { .. } => Some(""),
            _ => None,
        }
    }

    #[cfg(any(
        feature = "host-registry-db",
        all(not(target_family = "wasm"), feature = "deployment-registry-files")
    ))]
    pub(super) fn same_personal_plane(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::CloudflarePersonal { session: left, .. },
                Self::CloudflarePersonal { session: right, .. },
            ) => {
                left.application == right.application
                    && left.audience == right.audience
                    && self.personal_plane() == other.personal_plane()
            }
            (Self::CloudflareToken { .. }, Self::CloudflareToken { .. }) => {
                self.personal_plane() == other.personal_plane()
            }
            _ => false,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct BoundPersonalToken {
    pub(super) host: crate::shared::personal_host::PersonalHostKey,
    pub(super) url: String,
    pub(super) token: Secret,
}

/// Connection settings and a reference to the credentials for one host.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct HostRegistration {
    /// The name to record in the registry.
    pub name: HostName,
    /// How to reach the control plane.
    pub endpoint: HostEndpoint,
    /// The reference used to read the secret for this host.
    pub credential: String,
}

/// The host settings and identity verified during registration.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RegisteredHost {
    /// The verified connection settings.
    pub registration: HostRegistration,
    /// The stable identity returned by the transport.
    pub identity: HostIdentity,
}

/// Select one personal Worker and user across operations on a shared registry.
#[derive(Clone, Default)]
pub struct PersonalHostSelection {
    /// Verified email of the Worker's owner.
    pub owner: Option<String>,
    /// Verified email of the user who enrolled this client.
    pub signed_in: Option<String>,
}

impl RegisteredHost {
    fn matches_personal(&self, owner: Option<&str>, signed_in: Option<&str>) -> bool {
        match &self.registration.endpoint {
            HostEndpoint::CloudflarePersonal { session, .. } => {
                owner.is_none_or(|owner| session.host.owner().eq_ignore_ascii_case(owner))
                    && signed_in
                        .is_none_or(|user| session.signed_in_email.eq_ignore_ascii_case(user))
            }
            HostEndpoint::CloudflareToken { host, .. } => {
                owner.is_none_or(|owner| host.owner().eq_ignore_ascii_case(owner))
                    && signed_in.is_none()
            }
            _ => owner.is_none() && signed_in.is_none(),
        }
    }
}

pub(super) fn select_registration(
    candidates: Vec<RegisteredHost>,
    name: &HostName,
    owner: Option<&str>,
    signed_in: Option<&str>,
) -> Result<RegisteredHost, NamedHostError> {
    let mut matches = candidates
        .into_iter()
        .filter(|host| &host.registration.name == name && host.matches_personal(owner, signed_in));
    let first = matches
        .next()
        .ok_or_else(|| NamedHostError::UnknownHost { name: name.clone() })?;
    if matches.next().is_some() {
        return Err(NamedHostError::AmbiguousHost { name: name.clone() });
    }
    Ok(first)
}

/// Store host registrations and routes for one client or central control plane.
#[async_trait]
pub trait HostRegistry: Send + Sync {
    /// Save a verified host under a previously unused name.
    ///
    /// # Errors
    /// Returns a registry failure or an error when the name is already in use.
    async fn insert_host(&self, host: RegisteredHost) -> Result<(), NamedHostError>;

    /// Read registrations bound to the complete current personal identity.
    ///
    /// # Errors
    /// Returns an error if the registry cannot verify its records.
    async fn personal_hosts(
        &self,
        key: &crate::shared::personal_host::PersonalHostKey,
    ) -> Result<Vec<RegisteredHost>, NamedHostError> {
        Ok(self
            .hosts()
            .await?
            .into_iter()
            .filter(|record| {
                record
                    .registration
                    .endpoint
                    .personal_plane()
                    .is_some_and(|(host, _)| host == key)
            })
            .collect())
    }

    /// Read the verified host with this name.
    ///
    /// # Errors
    /// Returns a registry failure or an error when the host is unknown.
    async fn host(&self, name: &HostName) -> Result<RegisteredHost, NamedHostError>;

    /// Select one registered host by name and optional verified identities.
    ///
    /// # Errors
    /// Returns an error when no host matches or the selection is ambiguous.
    async fn select_host(
        &self,
        name: &HostName,
        owner: Option<&str>,
        signed_in: Option<&str>,
    ) -> Result<RegisteredHost, NamedHostError> {
        select_registration(self.hosts().await?, name, owner, signed_in)
    }

    /// Read all saved host registrations.
    ///
    /// # Errors
    /// Returns a registry failure.
    async fn hosts(&self) -> Result<Vec<RegisteredHost>, NamedHostError>;

    /// Read the sandboxes with this name across the known hosts.
    ///
    /// # Errors
    /// Returns a registry failure.
    async fn routes(&self, name: &SlaveName) -> Result<Vec<SandboxRoute>, NamedHostError>;

    /// Save the route for a sandbox which the control plane creates.
    ///
    /// # Errors
    /// Returns a registry failure or an error when a different route exists.
    async fn insert_route(&self, route: SandboxRoute) -> Result<(), NamedHostError>;

    /// Replace the route if its earlier host identity and sandbox still match.
    ///
    /// # Errors
    /// Returns a registry error if the store cannot replace the route atomically.
    async fn replace_route(
        &self,
        previous: &SandboxRoute,
        replacement: SandboxRoute,
    ) -> Result<(), NamedHostError> {
        if previous == &replacement {
            return Ok(());
        }
        Err(NamedHostError::RegistryFailure)
    }

    /// Delete the route only if its saved identifiers still match.
    ///
    /// # Errors
    /// Returns a registry failure.
    async fn remove_route(&self, route: &SandboxRoute) -> Result<(), NamedHostError>;
}

/// Read credentials without exposing their values in the route registry.
#[async_trait]
pub trait HostCredentials: Send + Sync {
    /// Resolve the credential reference for one host connection.
    ///
    /// # Errors
    /// Returns a credential failure.
    async fn read(&self, reference: &str) -> Result<Secret, NamedHostError>;

    /// Resolve credentials for a specific endpoint.
    ///
    /// # Errors
    /// Returns a credential failure if the credential cannot be used.
    async fn read_for(
        &self,
        endpoint: &HostEndpoint,
        reference: &str,
    ) -> Result<Secret, NamedHostError> {
        match endpoint {
            HostEndpoint::Cloudflare { .. }
            | HostEndpoint::CloudflareAccess { .. }
            | HostEndpoint::CloudflarePersonal { .. } => Err(NamedHostError::CredentialFailure),
            HostEndpoint::CloudflareToken { host, url } => {
                let stored = self.read(reference).await?;
                let bound: BoundPersonalToken = serde_json::from_str(stored.expose())
                    .map_err(|_| NamedHostError::CredentialFailure)?;
                if &bound.host != host || &bound.url != url {
                    return Err(NamedHostError::CredentialFailure);
                }
                Ok(bound.token)
            }
            _ => self.read(reference).await,
        }
    }
}

/// Store private host credentials independently of route and deployment records.
#[async_trait]
pub trait HostCredentialStore: HostCredentials {
    /// Save a new private value and return its opaque reference.
    ///
    /// # Errors
    /// Returns an error when the store cannot create the value.
    async fn insert(&self, ctx: &Ctx, value: &Secret) -> Result<String, NamedHostError>;

    /// Replace a value only if the caller still holds the current revision.
    ///
    /// # Errors
    /// Returns an error for stale credentials, a missing reference, or a storage failure.
    async fn replace_if_current(
        &self,
        ctx: &Ctx,
        reference: &str,
        expected: &Secret,
        next: &Secret,
    ) -> Result<(), NamedHostError>;

    /// Remove one value only if it still equals the expected revision.
    ///
    /// # Errors
    /// Returns an error for stale credentials, a missing reference, or a storage failure.
    async fn remove_if_current(
        &self,
        ctx: &Ctx,
        reference: &str,
        expected: &Secret,
    ) -> Result<(), NamedHostError>;
}

/// An authenticated connection to a control plane.
pub struct HostSession {
    /// The control plane identity that the connection verifies.
    pub identity: HostIdentity,
    /// The capabilities returned by the authenticated control plane.
    pub probe: ProbeResponse,
    /// The provider bound to this authenticated connection.
    pub provider: Arc<dyn SandboxProvider>,
}

/// Open control plane connections with the host platform's transport.
#[async_trait]
pub trait HostTransport: Send + Sync {
    /// Open the control plane on the machine that runs the client.
    ///
    /// # Errors
    /// Returns a transport failure when the local control plane is unavailable.
    async fn local(&self) -> Result<HostSession, NamedHostError>;

    /// Open a control plane and verify its identity.
    ///
    /// # Errors
    /// Returns a transport or authorization failure before sandbox operations run.
    async fn connect(
        &self,
        endpoint: &HostEndpoint,
        credential: Secret,
    ) -> Result<HostSession, NamedHostError>;
}

/// The registry, secret storage, and routes supplied by the host application.
pub struct NamedHostServices {
    /// Registry records for this client.
    pub registry: Arc<dyn HostRegistry>,
    /// Secrets referenced by the registry.
    pub credentials: Arc<dyn HostCredentials>,
    /// The transport that authenticates each control plane.
    pub transport: Arc<dyn HostTransport>,
}

#[cfg(feature = "workload-client")]
pub(crate) struct WorkloadRoute {
    pub(crate) host: HostName,
    pub(crate) session: HostSession,
    pub(crate) saved: Option<SandboxRoute>,
    pub(crate) endpoint: Option<HostEndpoint>,
}

#[cfg(feature = "deploy-cloudflare-cli")]
impl WorkloadRoute {
    pub(crate) fn task_scope(&self) -> TaskScope {
        task_scope(&self.session.identity, self.endpoint.as_ref())
    }
}

/// Resolve names and send sandbox requests to verified control planes.
#[derive(Clone)]
pub struct NamedHostClient(
    Arc<NamedHostServices>,
    Option<Arc<PersonalHostSelection>>,
    Option<Arc<TaskScope>>,
);

impl NamedHostClient {
    /// Open the client with the services installed by the host application.
    ///
    /// # Errors
    /// Returns an error when the context has no named host services.
    pub fn from_ctx(ctx: &Ctx) -> Result<Self, NamedHostError> {
        Ok(Self(
            ctx.get().ok_or(NamedHostError::ServicesMissing)?,
            ctx.get(),
            ctx.get(),
        ))
    }

    /// Verify and save one registration.
    ///
    /// # Errors
    /// Returns a reserved name, identity, connection, or registry error.
    pub async fn register(
        &self,
        registration: HostRegistration,
        expected_identity: Option<&HostIdentity>,
    ) -> Result<RegisteredHost, NamedHostError> {
        if registration.name.is_local() {
            return Err(NamedHostError::ReservedName);
        }
        let session = self.authenticate(&registration).await?;
        if expected_identity.is_some_and(|expected| expected != &session.identity) {
            return Err(NamedHostError::HostIdentityChanged {
                name: registration.name,
            });
        }
        let host = RegisteredHost {
            registration,
            identity: session.identity,
        };
        self.0.registry.insert_host(host.clone()).await?;
        Ok(host)
    }

    /// Create a uniquely named sandbox and remember its exact identifiers.
    ///
    /// # Errors
    /// Returns a connection, sandbox, or registry error.
    pub async fn create(
        &self,
        host: HostName,
        name: SlaveName,
        spec: SandboxSpec,
    ) -> Result<SandboxHandle, NamedHostError> {
        let session = self.connect(&host).await?;
        let sandbox = session
            .provider
            .create(spec.with_name(name.clone()))
            .await?;
        self.save_created(host, name, session, sandbox).await
    }

    /// Create a named sandbox and display each advancing preparation stage.
    ///
    /// # Errors
    /// Returns a connection, create, or registry error.
    pub async fn create_with_progress(
        &self,
        host: HostName,
        name: SlaveName,
        spec: SandboxSpec,
        on_progress: impl Fn(crate::shared::driver::CreateProgress) + Send + 'static,
    ) -> Result<SandboxHandle, NamedHostError> {
        let session = self.connect(&host).await?;
        let sandbox = session
            .provider
            .create_with_progress(spec.with_name(name.clone()))
            .finish(on_progress)
            .await?;
        self.save_created(host, name, session, sandbox).await
    }

    async fn save_created(
        &self,
        host: HostName,
        name: SlaveName,
        session: HostSession,
        sandbox: SandboxHandle,
    ) -> Result<SandboxHandle, NamedHostError> {
        let route = SandboxRoute {
            host,
            identity: session.identity,
            name,
            id: sandbox.id().clone(),
        };
        if let Err(registry) = self.0.registry.insert_route(route).await {
            let id = sandbox.id().clone();
            if let Err(stop) = session.provider.stop(id.clone()).await {
                return Err(NamedHostError::RouteCleanupFailed {
                    id,
                    registry: Box::new(registry),
                    stop: stop.current_context().clone(),
                });
            }
            return Err(registry);
        }
        Ok(sandbox)
    }

    /// Find the sandbox with the specified name on a verified host.
    ///
    /// # Errors
    /// Returns a routing, connection, or sandbox error.
    pub async fn lookup(
        &self,
        host: Option<&HostName>,
        name: &SlaveName,
    ) -> Result<SandboxHandle, NamedHostError> {
        let (session, route) = self.open_route(host, name).await?;
        Ok(session.provider.get(route.id).await?)
    }

    /// Run a command in a named sandbox.
    ///
    /// # Errors
    /// Returns a routing, connection, or sandbox error.
    pub async fn exec(
        &self,
        host: Option<&HostName>,
        name: &SlaveName,
        command: Command,
    ) -> Result<ExecHandle, NamedHostError> {
        Ok(self.lookup(host, name).await?.exec(command).await?)
    }

    /// List the sandboxes on a verified host.
    ///
    /// # Errors
    /// Returns a connection or sandbox error.
    pub async fn list(&self, host: &HostName) -> Result<Vec<SandboxInfo>, NamedHostError> {
        Ok(self.connect(host).await?.provider.list().await?)
    }

    /// Read all registered hosts without opening a connection.
    ///
    /// # Errors
    /// Returns a registry failure.
    pub async fn hosts(&self) -> Result<Vec<RegisteredHost>, NamedHostError> {
        let mut hosts = self.0.registry.hosts().await?;
        if let Some(selection) = &self.1 {
            hosts.retain(|record| {
                record.matches_personal(selection.owner.as_deref(), selection.signed_in.as_deref())
            });
        }
        Ok(hosts)
    }

    /// Read one verified alias without opening its connection.
    ///
    /// # Errors
    /// Returns an error if the alias is unknown, ambiguous, or invalid.
    pub async fn registration(&self, name: &HostName) -> Result<RegisteredHost, NamedHostError> {
        self.0.registry.host(name).await
    }

    /// Read registered clients for the selected immutable personal plane.
    ///
    /// # Errors
    /// Returns an error if the registry cannot verify the selected records.
    pub async fn personal_hosts(
        &self,
        key: &crate::shared::personal_host::PersonalHostKey,
    ) -> Result<Vec<RegisteredHost>, NamedHostError> {
        self.0.registry.personal_hosts(key).await
    }

    /// Verify a current record without resolving its alias again.
    ///
    /// # Errors
    /// Returns an error if the host does not match its saved registration.
    pub async fn inspect_registration(
        &self,
        record: &RegisteredHost,
    ) -> Result<ProbeResponse, NamedHostError> {
        let session = self.authenticate(&record.registration).await?;
        if session.identity != record.identity {
            return Err(NamedHostError::HostIdentityChanged {
                name: record.registration.name.clone(),
            });
        }
        Ok(session.probe)
    }

    async fn matching_routes(&self, name: &SlaveName) -> Result<Vec<SandboxRoute>, NamedHostError> {
        let mut routes = self.0.registry.routes(name).await?;
        if self.1.is_some() {
            let hosts = self.hosts().await?;
            routes.retain(|route| {
                hosts.iter().any(|host| {
                    host.registration.name == route.host && host.identity == route.identity
                })
            });
        }
        Ok(routes)
    }

    /// Read the capabilities of a verified host before deployment.
    /// # Errors
    /// Returns an error when the host connection or its identity check fails.
    pub async fn inspect(&self, host: &HostName) -> Result<ProbeResponse, NamedHostError> {
        Ok(self.connect(host).await?.probe)
    }

    /// Open the provider on an authenticated host for an explicit identifier.
    /// # Errors
    /// Returns an error when the host connection or its identity check fails.
    pub async fn provider(
        &self,
        host: &HostName,
    ) -> Result<Arc<dyn SandboxProvider>, NamedHostError> {
        Ok(self.connect(host).await?.provider)
    }

    /// Stop the named sandbox and remove its saved route.
    ///
    /// # Errors
    /// Returns a routing, connection, sandbox, or registry error.
    pub async fn stop(
        &self,
        host: Option<&HostName>,
        name: &SlaveName,
    ) -> Result<ExitReport, NamedHostError> {
        self.finish(host, name, false).await
    }

    /// Kill the named sandbox and remove its saved route.
    /// # Errors
    /// Returns a routing, connection, sandbox, or registry error.
    pub async fn kill(
        &self,
        host: Option<&HostName>,
        name: &SlaveName,
    ) -> Result<ExitReport, NamedHostError> {
        self.finish(host, name, true).await
    }

    async fn finish(
        &self,
        host: Option<&HostName>,
        name: &SlaveName,
        kill: bool,
    ) -> Result<ExitReport, NamedHostError> {
        let (session, route) = self.open_route(host, name).await?;
        let report = if kill {
            session.provider.kill(route.id.clone()).await?
        } else {
            session.provider.stop(route.id.clone()).await?
        };
        self.0.registry.remove_route(&route).await?;
        Ok(report)
    }

    async fn open_route(
        &self,
        host: Option<&HostName>,
        name: &SlaveName,
    ) -> Result<(HostSession, SandboxRoute), NamedHostError> {
        let (session, route, _) = self.open_route_target(host, name).await?;
        Ok((session, route))
    }

    async fn open_route_target(
        &self,
        host: Option<&HostName>,
        name: &SlaveName,
    ) -> Result<(HostSession, SandboxRoute, Option<HostEndpoint>), NamedHostError> {
        let routes = self.matching_routes(name).await?;
        let route = resolve_sandbox_route(&routes, name, host)?.clone();
        let (session, endpoint) = self
            .connect_target(&route.host, Some(&route.identity), None, false)
            .await?;
        Ok((session, route, endpoint))
    }

    /// Open the service published by a saved workload through its verified host.
    ///
    /// The host selects the private guest port. The response body streams on the
    /// authenticated control connection.
    ///
    /// # Errors
    /// Returns a route, authentication, connection, or published service error.
    #[cfg(feature = "workload-client")]
    pub async fn workload_fetch(
        &self,
        host: Option<&HostName>,
        name: &SlaveName,
        request: crate::shared::container::PortRequest,
    ) -> Result<crate::shared::container::PortResponse, NamedHostError> {
        let (session, route) = self.open_route(host, name).await?;
        session
            .provider
            .workload_fetch(route.id, request)
            .await
            .map_err(Into::into)
    }

    /// Read the service root of the exact selected workload in this scope.
    ///
    /// # Errors
    /// Rejects a changed selection or scope before issuing the read.
    #[cfg(feature = "deploy-cloudflare-cli")]
    pub async fn workload_fetch_root(
        &self,
        host: &HostName,
        name: &SlaveName,
        selected: &crate::shared::ids::SandboxId,
        scope: &TaskScope,
    ) -> Result<crate::shared::container::PortResponse, NamedHostError> {
        let route = self.saved_workload_route(Some(host), name).await?;
        if route.task_scope() != *scope
            || route
                .saved
                .as_ref()
                .is_none_or(|saved| &saved.id != selected)
        {
            return Err(NamedHostError::Sandbox(SandboxError::Unauthorized));
        }
        route
            .session
            .provider
            .workload_fetch(
                selected.clone(),
                crate::shared::container::PortRequest {
                    method: "GET".to_owned(),
                    path: "/".to_owned(),
                    headers: Vec::new(),
                    body: Vec::new(),
                },
            )
            .await
            .map_err(Into::into)
    }

    #[cfg(feature = "workload-client")]
    pub(crate) async fn workload_route(
        &self,
        host: Option<&HostName>,
        name: &SlaveName,
    ) -> Result<WorkloadRoute, NamedHostError> {
        self.resolve_workload_route(host, name, false).await
    }

    #[cfg(feature = "deploy-cloudflare-cli")]
    pub(crate) async fn worker_workload_route(
        &self,
        host: Option<&HostName>,
        name: &SlaveName,
    ) -> Result<WorkloadRoute, NamedHostError> {
        self.resolve_workload_route(host, name, true).await
    }

    #[cfg(feature = "deploy-cloudflare-cli")]
    pub(crate) async fn saved_workload_route(
        &self,
        host: Option<&HostName>,
        name: &SlaveName,
    ) -> Result<WorkloadRoute, NamedHostError> {
        let (session, saved, endpoint) = self.open_route_target(host, name).await?;
        Ok(WorkloadRoute {
            host: saved.host.clone(),
            session,
            saved: Some(saved),
            endpoint,
        })
    }

    #[cfg(feature = "workload-client")]
    async fn resolve_workload_route(
        &self,
        host: Option<&HostName>,
        name: &SlaveName,
        verify_worker: bool,
    ) -> Result<WorkloadRoute, NamedHostError> {
        let routes = self.matching_routes(name).await?;
        let saved = match resolve_sandbox_route(&routes, name, host) {
            Ok(route) => Some(route.clone()),
            Err(NamedHostError::UnknownSandbox { .. }) => None,
            Err(error) => return Err(error),
        };
        let host = saved
            .as_ref()
            .map(|route| &route.host)
            .or(host)
            .cloned()
            .unwrap_or_else(HostName::local);
        let expected = saved.as_ref().map(|route| &route.identity);
        let (session, endpoint) = self
            .connect_target(&host, expected, None, verify_worker)
            .await?;
        Ok(WorkloadRoute {
            host,
            session,
            saved,
            endpoint,
        })
    }

    #[cfg(feature = "workload-client")]
    pub(crate) async fn reconnect_workload(
        &self,
        route: &WorkloadRoute,
    ) -> Result<HostSession, NamedHostError> {
        let (session, _) = self
            .connect_target(
                &route.host,
                Some(&route.session.identity),
                route.endpoint.as_ref(),
                false,
            )
            .await?;
        Ok(session)
    }

    #[cfg(feature = "deploy-cloudflare-cli")]
    pub(crate) async fn forget_workload_route(
        &self,
        route: &SandboxRoute,
    ) -> Result<(), NamedHostError> {
        self.0.registry.remove_route(route).await
    }

    #[cfg(feature = "workload-client")]
    pub(crate) async fn save_workload_route(
        &self,
        route: &WorkloadRoute,
        name: SlaveName,
        id: crate::shared::ids::SandboxId,
    ) -> Result<(), NamedHostError> {
        let replacement = SandboxRoute {
            host: route.host.clone(),
            identity: route.session.identity.clone(),
            name,
            id,
        };
        if let Some(previous) = &route.saved {
            return self.0.registry.replace_route(previous, replacement).await;
        }
        self.0.registry.insert_route(replacement).await
    }

    async fn connect(&self, host: &HostName) -> Result<HostSession, NamedHostError> {
        self.connect_target(host, None, None, false)
            .await
            .map(|(session, _)| session)
    }

    #[cfg(feature = "deploy-cloudflare-cli")]
    pub(crate) async fn task_host(
        &self,
        host: Option<&HostName>,
        name: Option<&SlaveName>,
    ) -> Result<(HostName, bool), NamedHostError> {
        if let Some(name) = name {
            let routes = self.matching_routes(name).await?;
            match resolve_sandbox_route(&routes, name, host) {
                Ok(route) => return Ok((route.host.clone(), true)),
                Err(NamedHostError::UnknownSandbox { .. }) => {}
                Err(error) => return Err(error),
            }
        }
        Ok((host.cloned().unwrap_or_else(HostName::local), false))
    }

    #[cfg(feature = "deploy-cloudflare-cli")]
    pub(crate) async fn task_session(
        &self,
        host: &HostName,
    ) -> Result<(HostSession, TaskScope, Option<HostEndpoint>), NamedHostError> {
        let (session, endpoint) = self.connect_target(host, None, None, false).await?;
        let scope = task_scope(&session.identity, endpoint.as_ref());
        Ok((session, scope, endpoint))
    }

    async fn connect_target(
        &self,
        host: &HostName,
        expected_identity: Option<&HostIdentity>,
        expected_endpoint: Option<&HostEndpoint>,
        verify_worker: bool,
    ) -> Result<(HostSession, Option<HostEndpoint>), NamedHostError> {
        let changed = || NamedHostError::HostIdentityChanged { name: host.clone() };
        if host.is_local() {
            if verify_worker {
                return Err(NamedHostError::Sandbox(SandboxError::Unauthorized));
            }
            let session = self.0.transport.local().await?;
            if expected_identity.is_some_and(|expected| expected != &session.identity)
                || expected_endpoint.is_some()
                || self
                    .2
                    .as_deref()
                    .is_some_and(|scope| scope != &task_scope(&session.identity, None))
            {
                return Err(changed());
            }
            return Ok((session, None));
        }
        let record = match &self.1 {
            Some(selected) => {
                self.0
                    .registry
                    .select_host(
                        host,
                        selected.owner.as_deref(),
                        selected.signed_in.as_deref(),
                    )
                    .await?
            }
            None => self.0.registry.host(host).await?,
        };
        if &record.registration.name != host {
            return Err(NamedHostError::RegistryFailure);
        }
        if expected_identity.is_some_and(|expected| expected != &record.identity)
            || expected_endpoint.is_some_and(|expected| expected != &record.registration.endpoint)
            || self.2.as_deref().is_some_and(|scope| {
                scope != &task_scope(&record.identity, Some(&record.registration.endpoint))
            })
        {
            return Err(changed());
        }
        if verify_worker {
            let endpoint = &record.registration.endpoint;
            let (plane, url) = endpoint
                .personal_plane()
                .ok_or(NamedHostError::Sandbox(SandboxError::Unauthorized))?;
            crate::shared::worker_workload::WorkerPublicationDestination::verify_plane(
                plane,
                &record.identity,
                url,
            )?;
            if let HostEndpoint::CloudflarePersonal { session, .. } = endpoint {
                if !session.signed_in_email.eq_ignore_ascii_case(plane.owner()) {
                    return Err(NamedHostError::Sandbox(SandboxError::Unauthorized));
                }
            }
        }
        let session = self.authenticate(&record.registration).await?;
        if session.identity != record.identity {
            return Err(changed());
        }
        if record
            .registration
            .endpoint
            .personal_plane()
            .is_some_and(|(host, _)| session.probe.personal_host.as_ref() != Some(host))
        {
            return Err(changed());
        }
        Ok((session, Some(record.registration.endpoint)))
    }

    async fn authenticate(
        &self,
        registration: &HostRegistration,
    ) -> Result<HostSession, NamedHostError> {
        let secret = self
            .0
            .credentials
            .read_for(&registration.endpoint, &registration.credential)
            .await?;
        self.0
            .transport
            .connect(&registration.endpoint, secret)
            .await
    }
}

fn task_scope(identity: &HostIdentity, endpoint: Option<&HostEndpoint>) -> TaskScope {
    let (personal, caller) = match endpoint {
        None => (None, TaskCaller::Local),
        Some(HostEndpoint::CloudflareToken { host, .. }) => {
            (Some(host.clone()), TaskCaller::TokenOwner)
        }
        Some(HostEndpoint::CloudflarePersonal { session, .. }) => (
            Some(session.host.clone()),
            TaskCaller::Access {
                email: session.signed_in_email.clone(),
            },
        ),
        Some(HostEndpoint::HttpsMtls { .. }) => (None, TaskCaller::Certificate),
        Some(HostEndpoint::WireGuardTls { trust, .. }) if trust.client_cert_pem.is_some() => {
            (None, TaskCaller::Certificate)
        }
        Some(_) => (None, TaskCaller::Bearer),
    };
    TaskScope {
        plane: identity.clone(),
        personal,
        caller,
    }
}

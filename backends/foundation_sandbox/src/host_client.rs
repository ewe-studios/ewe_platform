//! Resolve registered sandbox routes on a client or central control plane.

use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

use derive_more::{Display, Error};
use serde::{Deserialize, Serialize};

use crate::shared::error::SandboxError;
use crate::shared::ids::{SandboxId, SlaveName};

#[cfg(feature = "control")]
mod operations;
#[cfg(feature = "workload-client")]
pub(crate) use operations::WorkloadRoute;

#[cfg(all(
    not(target_family = "wasm"),
    feature = "deployment-registry-files",
    feature = "control"
))]
mod files;

#[cfg(all(
    not(target_family = "wasm"),
    feature = "deployment-registry-files",
    feature = "control"
))]
pub use files::FileHostRegistry;

#[cfg(all(
    not(target_family = "wasm"),
    feature = "deployment-registry-files",
    feature = "control"
))]
mod credentials;

#[cfg(all(
    not(target_family = "wasm"),
    feature = "deployment-registry-files",
    feature = "control"
))]
pub use credentials::FileHostCredentials;

#[cfg(all(feature = "control", feature = "host-registry-db"))]
mod database;

#[cfg(all(feature = "control", feature = "host-registry-db"))]
pub use database::{DatabaseHostCredentials, DatabaseHostRegistry};

#[cfg(feature = "control")]
#[cfg(feature = "deploy-cloudflare-cli")]
pub(crate) use operations::probe_timeout;

#[cfg(feature = "control")]
pub use operations::{
    HostCredentialStore, HostCredentials, HostEndpoint, HostRegistration, HostRegistry,
    HostSession, HostTransport, NamedHostClient, NamedHostServices, NativeTlsTrust,
    PersonalHostSelection, RegisteredHost, WireGuardRoute,
};

#[cfg(all(
    not(target_family = "wasm"),
    any(feature = "native-lan", feature = "deploy-cloudflare")
))]
pub(crate) mod https;

#[cfg(all(not(target_family = "wasm"), feature = "native-lan"))]
pub use https::{
    connect_native_https_host, register_native_https_host, register_native_https_host_with_stores,
    NativeHttpsRegistration,
};

#[cfg(all(not(target_family = "wasm"), feature = "native-lan"))]
pub(crate) mod enrollment;

#[cfg(all(not(target_family = "wasm"), feature = "native-lan"))]
pub use enrollment::{connect_native_mtls_host, enroll_native_https_host, enroll_with_stores};

#[cfg(all(unix, feature = "native-wireguard"))]
pub(crate) mod wireguard;

#[cfg(all(unix, feature = "native-wireguard", feature = "cli"))]
pub(crate) use wireguard::enroll_native_wireguard_device;
#[cfg(all(unix, feature = "native-wireguard"))]
pub use wireguard::{
    enroll_native_wireguard_device_with_stores, enroll_native_wireguard_host,
    NativeWireGuardEnrollment,
};

/// A name for one host registration.
#[derive(Clone, Debug, Display, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[display("{_0}")]
#[serde(try_from = "String", into = "String")]
pub struct HostName(SlaveName);

impl HostName {
    /// Return the reserved name for the machine that runs the client.
    /// # Panics
    /// Panics if the name rules reject the reserved name `local`.
    #[must_use]
    pub fn local() -> Self {
        Self("local".parse().expect("local is a valid name"))
    }

    /// Check whether the name refers to the machine that runs the client.
    #[must_use]
    pub fn is_local(&self) -> bool {
        self.0.as_str() == "local"
    }

    /// Return the registered name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl FromStr for HostName {
    type Err = SandboxError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.to_ascii_lowercase().parse().map(Self)
    }
}

impl TryFrom<String> for HostName {
    type Error = SandboxError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<HostName> for String {
    fn from(value: HostName) -> Self {
        value.0.into()
    }
}

/// The Worker binding that identifies one registered control plane.
pub const HOST_IDENTITY_BINDING: &str = "SANDBOX_HOST_IDENTITY";

/// The fingerprint of a verified control plane.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct HostIdentity([u8; 32]);

impl HostIdentity {
    /// Store the fingerprint returned by a transport.
    #[must_use]
    pub const fn new(fingerprint: [u8; 32]) -> Self {
        Self(fingerprint)
    }
}

impl fmt::Display for HostIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(formatter, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl FromStr for HostIdentity {
    type Err = SandboxError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let invalid = || SandboxError::InvalidSpec {
            field: "host_identity".to_string(),
            reason: "the fingerprint must have 64 lower-case hexadecimal characters".to_string(),
        };
        if value.len() != 64
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
        {
            return Err(invalid());
        }
        let mut fingerprint = [0; 32];
        for (byte, offset) in fingerprint.iter_mut().zip((0..value.len()).step_by(2)) {
            *byte = u8::from_str_radix(&value[offset..offset + 2], 16).map_err(|_| invalid())?;
        }
        Ok(Self(fingerprint))
    }
}

impl TryFrom<String> for HostIdentity {
    type Error = SandboxError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<HostIdentity> for String {
    fn from(value: HostIdentity) -> Self {
        value.to_string()
    }
}

/// The name and permanent identifiers of one known sandbox.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SandboxRoute {
    /// The host registration to use.
    pub host: HostName,
    /// The verified control-plane identity.
    pub identity: HostIdentity,
    /// The name given to the sandbox.
    pub name: SlaveName,
    /// The identifier assigned by the control plane.
    pub id: SandboxId,
}

/// A named host or sandbox request error.
#[derive(Clone, Debug, Display, Eq, Error, PartialEq)]
pub enum NamedHostError {
    /// The host did not install the named host services.
    #[display("the named host services are missing")]
    ServicesMissing,
    /// The alias local belongs to the machine that runs the client.
    #[display("the local host name is reserved")]
    ReservedName,
    /// The remote control plane has no identity for registration.
    #[display("the control plane does not report an identity")]
    HostIdentityMissing,
    /// The current control plane differs from the verified identity.
    #[display("host {name} has a different control plane identity")]
    HostIdentityChanged {
        /// The registration that requires the original identity.
        name: HostName,
    },
    /// A registered host is missing.
    #[display("host {name} is not registered")]
    UnknownHost {
        /// The requested host name.
        name: HostName,
    },
    /// More than one personal host or sign-in matches the selection.
    #[display("host {name} has multiple registrations; select its owner and signed-in email")]
    AmbiguousHost {
        /// The ambiguous registration name.
        name: HostName,
    },
    /// A registered host already uses this name.
    #[display("host {name} is already registered")]
    HostConflict {
        /// The host name that already exists.
        name: HostName,
    },
    /// A registry operation failed.
    #[display("the host registry operation failed")]
    RegistryFailure,
    /// Another process is changing the registry.
    #[display("the host registry is busy")]
    RegistryBusy,
    /// A credential could not be read.
    #[display("the host credential could not be read")]
    CredentialFailure,
    /// Another caller replaced the selected credential during this operation.
    #[display("the saved host credential changed; retry with the current registration")]
    CredentialChanged,
    /// The saved sign-in lacks a usable refresh credential for the verified identity.
    #[display(
        "the Cloudflare Access sign-in cannot be renewed; register this host again to sign in"
    )]
    PersonalSignInRequired,
    /// Cloudflare or the control plane rejected the registration probe.
    #[display("cannot verify Cloudflare host {name} for registration{}: {reason}", scope.as_deref().unwrap_or_default())]
    CloudflareRegistrationRejected {
        /// The requested local alias.
        name: HostName,
        /// The account and plane when a provisioning request supplies them.
        scope: Option<String>,
        /// The authentication or authorization diagnosis.
        reason: &'static str,
    },
    /// The legacy bearer registration must complete Access enrollment.
    #[display(
        "this Cloudflare host uses a legacy bearer; register its endpoint with Cloudflare Access"
    )]
    AccessEnrollmentRequired,
    /// The enrollment invitation is malformed, expired, or untrusted.
    #[display("the enrollment invitation is invalid or expired")]
    InvalidEnrollmentInvitation,
    /// The host rejected enrollment or returned an invalid response.
    #[display("the host enrollment did not authenticate")]
    EnrollmentRejected,
    /// A host transport operation failed.
    #[display("host transport failed: {reason}")]
    TransportFailure {
        /// The transport diagnostic without credentials.
        reason: String,
    },
    /// A new sandbox could not be recorded or stopped.
    #[display(
        "could not save the route for sandbox {id}: {registry}. Its stop also failed: {stop}"
    )]
    RouteCleanupFailed {
        /// The identifier the operator can use to recover the sandbox.
        id: SandboxId,
        /// The reason the route could not be saved.
        registry: Box<NamedHostError>,
        /// The reason the new sandbox could not be stopped.
        stop: SandboxError,
    },
    /// The selected control plane returned a sandbox error.
    #[display("{_0}")]
    Sandbox(SandboxError),
    /// The selected hosts have no saved route for the name.
    #[display("sandbox {name} has no saved route")]
    UnknownSandbox {
        /// The requested sandbox name.
        name: SlaveName,
    },
    /// More than one known host has a sandbox with the same name.
    #[display("more than one host has a sandbox named {name}")]
    AmbiguousSandbox {
        /// The requested sandbox name.
        name: SlaveName,
        /// The names of the hosts that match.
        hosts: BTreeSet<HostName>,
    },
    /// A host has multiple registry records for the same name.
    #[display("the registry contains more than one route for sandbox {name} on one host")]
    DuplicateRoute {
        /// The requested sandbox name.
        name: SlaveName,
    },
}

impl From<foundation_errstacks::ErrorTrace<SandboxError>> for NamedHostError {
    fn from(error: foundation_errstacks::ErrorTrace<SandboxError>) -> Self {
        Self::Sandbox(error.current_context().clone())
    }
}

/// Resolve a saved name before sending a request.
///
/// # Errors
/// Returns an error for a missing, ambiguous, or duplicate route.
pub fn resolve_sandbox_route<'a>(
    routes: &'a [SandboxRoute],
    name: &SlaveName,
    host: Option<&HostName>,
) -> Result<&'a SandboxRoute, NamedHostError> {
    let matches: Vec<_> = routes
        .iter()
        .filter(|route| &route.name == name && host.is_none_or(|host| &route.host == host))
        .collect();
    match matches.as_slice() {
        [] => Err(NamedHostError::UnknownSandbox { name: name.clone() }),
        [route] => Ok(route),
        routes => {
            let hosts: BTreeSet<_> = routes.iter().map(|route| route.host.clone()).collect();
            if hosts.len() != routes.len() {
                return Err(NamedHostError::DuplicateRoute { name: name.clone() });
            }
            Err(NamedHostError::AmbiguousSandbox {
                name: name.clone(),
                hosts,
            })
        }
    }
}

#[cfg(all(not(target_family = "wasm"), feature = "native-lan"))]
pub mod managed_oauth;

#[cfg(all(feature = "control", feature = "managed-oauth"))]
pub mod personal_access;

// The operator registration role and the managed sign-in use this header. A
// standalone `native-lan` library build compiles neither.
#[cfg(all(not(target_family = "wasm"), feature = "deploy-cloudflare-cli"))]
/// Identify native requests to the Cloudflare Worker edge.
pub(crate) const CLOUDFLARE_USER_AGENT: &str = concat!("ewe_sandbox/", env!("CARGO_PKG_VERSION"));

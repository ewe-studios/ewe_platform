//! Reconcile a changing public Internet Protocol (IP) address with a destination.
//!
//! The host puts the reporter effects in its context. The host owns service
//! supervision and can stop the run loop by dropping its future. Run one
//! service per destination and family. Checks that share an environment run
//! in sequence so an older check cannot overwrite a newer one.

mod manifest;
mod router_wan;

#[cfg(all(not(target_family = "wasm"), feature = "address-reporter-cloudflare"))]
mod cloudflare_dns;

#[cfg(not(target_family = "wasm"))]
mod gateway_https;

/// Native service setup and authenticated endpoint support.
#[cfg(all(not(target_family = "wasm"), feature = "address-reporter-service"))]
pub mod service;

use std::net::IpAddr;
use std::sync::Arc;

use async_trait::async_trait;
use derive_more::{Display, Error};
use foundation_auth::Secret;
use foundation_context::env::Timer;
use foundation_context::Ctx;
use futures::lock::Mutex;

#[cfg(all(not(target_family = "wasm"), feature = "address-reporter-cloudflare"))]
pub use cloudflare_dns::CloudflareDnsDestination;
#[cfg(not(target_family = "wasm"))]
pub use gateway_https::GatewayHttpsDiscovery;
pub use manifest::{AddressFamily, Destination, Discovery, Manifest, ManifestError};
pub use router_wan::{RouterDatagram, RouterWanDiscovery, RouterWanNetwork};

/// Discovery, storage, credentials or publication could not complete.
///
/// Adapters map errors to these reasons to keep values and remote bodies private.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, Error)]
#[non_exhaustive]
pub enum EffectError {
    /// The adapter cannot serve this request now.
    #[display("unavailable")]
    Unavailable,
    /// The configured gateway did not answer the address-only request.
    #[display("the gateway does not provide a NAT-PMP IPv4 address; use gateway-https")]
    RouterUnavailable,
    /// The source only supports IPv4.
    #[display("router-wan requires ipv4; use gateway-https for ipv6")]
    RouterIpv4Only,
    /// The configured source or required value does not exist.
    #[display("missing")]
    Missing,
    /// The adapter received invalid data or cannot serve this configuration.
    #[display("invalid data")]
    Invalid,
    /// The adapter refused the operation.
    #[display("refused")]
    Refused,
}

/// The operation that could not complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, Error)]
#[non_exhaustive]
pub enum ReporterError {
    /// The host did not install a reporter environment.
    #[display("missing address reporter environment")]
    MissingEnv,
    /// No clock deadline can represent the requested wait.
    #[display("address reporter clock deadline is out of range")]
    Deadline,
    /// Address discovery failed.
    #[display("address discovery failed: {_0}")]
    Discovery(EffectError),
    /// The discovered address had the wrong family.
    #[display("the discovered address has the wrong family")]
    Family,
    /// The discovered address is not suitable for public unicast traffic.
    #[display("the discovered address is not public unicast")]
    NonPublic,
    /// The credential could not be resolved or used.
    #[display("address reporter credential error: {_0}")]
    Credential(EffectError),
    /// The published address could not be read.
    #[display("read published address: {_0}")]
    ReadPublished(EffectError),
    /// The last confirmed address could not be read.
    #[display("read last confirmed address: {_0}")]
    ReadState(EffectError),
    /// The destination did not accept a report.
    #[display("report address: {_0}")]
    Publish(EffectError),
    /// The destination acknowledged a different address or mode.
    #[display("the destination acknowledged a different address or proxy mode")]
    Acknowledgement,
    /// The last confirmed address could not be saved.
    #[display("save last confirmed address: {_0}")]
    WriteState(EffectError),
}

/// Finds the current address at the selected source.
#[async_trait]
pub trait AddressDiscovery: Send + Sync {
    /// Return the address for the requested source and family.
    ///
    /// # Errors
    /// Return an [`EffectError`] if discovery cannot find or read the address.
    async fn discover(&self, source: &Discovery) -> Result<IpAddr, EffectError>;
}

/// Resolves a credential reference on the host.
#[async_trait]
pub trait CredentialSource: Send + Sync {
    /// Look up the current secret for an environment variable reference.
    ///
    /// # Errors
    /// Return an [`EffectError`] if the credential is missing or inaccessible.
    async fn read(&self, reference: &str) -> Result<Secret, EffectError>;
}

/// Credentials for the selected destination. These values have redacted debug output.
#[derive(Debug)]
pub enum Credentials {
    /// Cloudflare zone identifier and bearer token.
    CloudflareDns {
        /// The Cloudflare zone identifier.
        zone_id: Secret,
        /// The bearer token.
        token: Secret,
    },
    /// The bearer token for an HTTPS endpoint.
    Https {
        /// The bearer token.
        token: Secret,
    },
}

/// The address and proxy mode confirmed by a destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Publication {
    /// The published address.
    pub address: IpAddr,
    /// Whether the destination proxies traffic to the address.
    pub proxied: bool,
}

/// Reads and updates the configured destination.
#[async_trait]
pub trait ReportingDestination: Send + Sync {
    /// Read the destination's current address for the requested family.
    ///
    /// Return `None` only when the address does not exist at the destination.
    ///
    /// # Errors
    /// Return an [`EffectError`] if the destination cannot confirm its current state.
    async fn read(
        &self,
        destination: &Destination,
        credentials: &Credentials,
        family: AddressFamily,
    ) -> Result<Option<Publication>, EffectError>;

    /// Set the destination's address. Complete only when the destination acknowledges the write.
    ///
    /// Return the acknowledged address and mode. Repeating a write must be safe.
    ///
    /// # Errors
    /// Return an [`EffectError`] if the destination rejects or cannot confirm the write.
    async fn publish(
        &self,
        destination: &Destination,
        credentials: &Credentials,
        publication: Publication,
    ) -> Result<Publication, EffectError>;
}

/// Stores the last confirmed address for each destination and address family.
#[async_trait]
pub trait ReporterState: Send + Sync {
    /// Return the last confirmed address, if one exists.
    ///
    /// # Errors
    /// Return an [`EffectError`] if the saved state cannot be read.
    async fn read(
        &self,
        destination: &Destination,
        family: AddressFamily,
    ) -> Result<Option<IpAddr>, EffectError>;

    /// Replace the stored address only after the destination confirms it.
    ///
    /// # Errors
    /// Return an [`EffectError`] if the new state cannot be saved.
    async fn write(
        &self,
        destination: &Destination,
        family: AddressFamily,
        address: IpAddr,
    ) -> Result<(), EffectError>;
}

/// Reporter effects that a host installs as a typed entry in [`Ctx`].
pub struct ReporterEnv {
    discovery: Arc<dyn AddressDiscovery>,
    credentials: Arc<dyn CredentialSource>,
    reporting: Arc<dyn ReportingDestination>,
    state: Arc<dyn ReporterState>,
    timer: Arc<dyn Timer>,
    check: Mutex<()>,
}

impl ReporterEnv {
    /// Collect the effects used by the reporter. The context supplies the monotonic clock.
    #[must_use]
    pub fn new(
        discovery: Arc<dyn AddressDiscovery>,
        credentials: Arc<dyn CredentialSource>,
        reporting: Arc<dyn ReportingDestination>,
        state: Arc<dyn ReporterState>,
        timer: Arc<dyn Timer>,
    ) -> Self {
        Self {
            discovery,
            credentials,
            reporting,
            state,
            timer,
            check: Mutex::new(()),
        }
    }

    async fn credential(&self, reference: &str) -> Result<Secret, ReporterError> {
        let secret = self
            .credentials
            .read(reference)
            .await
            .map_err(ReporterError::Credential)?;
        // A valid bearer value has one or more visible ASCII bytes.
        if !valid_bearer_token(&secret) {
            return Err(ReporterError::Credential(EffectError::Invalid));
        }
        Ok(secret)
    }

    async fn credentials(&self, destination: &Destination) -> Result<Credentials, ReporterError> {
        match destination {
            Destination::CloudflareDns {
                zone_id_env,
                token_env,
                ..
            } => {
                let zone_id = self.credential(zone_id_env).await?;
                if !valid_cloudflare_identifier(zone_id.expose()) {
                    return Err(ReporterError::Credential(EffectError::Invalid));
                }
                Ok(Credentials::CloudflareDns {
                    zone_id,
                    token: self.credential(token_env).await?,
                })
            }
            Destination::Https { token_env, .. } => Ok(Credentials::Https {
                token: self.credential(token_env).await?,
            }),
        }
    }

    async fn reconcile(&self, manifest: &Manifest) -> Result<Outcome, ReporterError> {
        let _check = self.check.lock().await;
        let discovery = manifest.discovery();
        let destination = manifest.destination();
        let family = discovery.family();
        let address = self
            .discovery
            .discover(discovery)
            .await
            .map_err(ReporterError::Discovery)?;
        if !family.matches(address) {
            return Err(ReporterError::Family);
        }
        if !is_public_unicast(address) {
            return Err(ReporterError::NonPublic);
        }
        let desired = Publication {
            address,
            proxied: false,
        };
        let credentials = self.credentials(destination).await?;
        let last = self
            .state
            .read(destination, family)
            .await
            .map_err(ReporterError::ReadState)?;
        let current = self
            .reporting
            .read(destination, &credentials, family)
            .await
            .map_err(ReporterError::ReadPublished)?;
        let outcome = if current == Some(desired) {
            Outcome::Unchanged(address)
        } else {
            let confirmed = self
                .reporting
                .publish(destination, &credentials, desired)
                .await
                .map_err(ReporterError::Publish)?;
            if confirmed != desired {
                return Err(ReporterError::Acknowledgement);
            }
            Outcome::Published(address)
        };
        if last != Some(address) || matches!(outcome, Outcome::Published(_)) {
            self.state
                .write(destination, family, address)
                .await
                .map_err(ReporterError::WriteState)?;
        }
        Ok(outcome)
    }
}

/// The result of a completed check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The destination already held this public address.
    Unchanged(IpAddr),
    /// The destination acknowledged a write of this public address.
    Published(IpAddr),
}

/// Read the address and reconcile it with the selected destination.
///
/// Always check the destination, including after restart. The saved address records
/// confirmation and cannot hide a failed write or an outside change.
///
/// # Errors
/// Return a [`ReporterError`] if any effect or address check fails.
pub async fn reconcile(ctx: &Ctx, manifest: &Manifest) -> Result<Outcome, ReporterError> {
    ctx.get::<ReporterEnv>()
        .ok_or(ReporterError::MissingEnv)?
        .reconcile(manifest)
        .await
}

/// Run the reporter until the host stops it. The first check starts immediately.
///
/// Check again at the configured interval after success. After a failure, start
/// at the initial retry wait and double each wait up to the configured maximum.
/// Each retry checks the current address and the destination again.
///
/// # Errors
/// Return a [`ReporterError`] if the host did not install the effects or the clock cannot represent a wait.
pub async fn run(ctx: &Ctx, manifest: &Manifest) -> Result<(), ReporterError> {
    let env = ctx.get::<ReporterEnv>().ok_or(ReporterError::MissingEnv)?;
    let (initial, maximum) = manifest.retry_bounds();
    let mut retry = initial;
    loop {
        let wait = match env.reconcile(manifest).await {
            Ok(_) => {
                retry = initial;
                manifest.interval()
            }
            Err(error) => {
                tracing::warn!(%error, retry_seconds = retry.as_secs(), "Address reporter will retry");
                let wait = retry;
                retry = retry.saturating_mul(2).min(maximum);
                wait
            }
        };
        let deadline = ctx
            .clock()
            .now()
            .checked_add(wait)
            .ok_or(ReporterError::Deadline)?;
        env.timer.sleep_until(ctx.clone(), deadline).await;
    }
}

fn valid_bearer_token(secret: &Secret) -> bool {
    !secret.is_empty()
        && secret
            .expose()
            .bytes()
            .all(|byte| (0x21..=0x7e).contains(&byte))
}

fn valid_cloudflare_identifier(value: &str) -> bool {
    value.len() == 32 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

// Use ordinary global unicast space. Exclude special-use blocks that cannot
// serve a host address. See the IANA IPv4 and IPv6 special-purpose registries.
fn is_public_unicast(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(address) => !matches!(
            address.octets(),
            [0 | 10 | 127 | 224..=255, ..]
                | [100, 64..=127, ..]
                | [169, 254, ..]
                | [172, 16..=31, ..]
                | [192, 0, 0 | 2, _]
                | [192, 88, 99, _]
                | [192, 168, ..]
                | [198, 18 | 19, ..]
                | [198, 51, 100, _]
                | [203, 0, 113, _]
        ),
        IpAddr::V6(address) => {
            matches!(address.segments()[0], 0x2000..=0x3fff)
                && !matches!(
                    address.segments(),
                    [0x2001, 0..=0x01ff | 0x0db8, ..] | [0x2002, ..] | [0x3fff, 0..=0x0fff, ..]
                )
        }
    }
}

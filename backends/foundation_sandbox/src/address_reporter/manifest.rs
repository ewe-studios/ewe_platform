use std::net::IpAddr;
use std::time::Duration;

use derive_more::{Display, Error};
use serde::Deserialize;
use url::Url;

/// The address family selected for discovery and publication.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AddressFamily {
    /// Internet Protocol version 4, which uses a DNS A record.
    Ipv4,
    /// Internet Protocol version 6, which uses a DNS AAAA record.
    Ipv6,
}

impl AddressFamily {
    pub(crate) fn matches(self, address: IpAddr) -> bool {
        matches!(
            (self, address),
            (Self::Ipv4, IpAddr::V4(_)) | (Self::Ipv6, IpAddr::V6(_))
        )
    }
}

/// The configured source of an address.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "source", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Discovery {
    /// Ask the router for its wide area network (WAN) address.
    RouterWan {
        /// The address family to request.
        family: AddressFamily,
    },
    /// Read the address from a configured HTTPS endpoint on the gateway.
    GatewayHttps {
        /// The address family that the endpoint supplies.
        family: AddressFamily,
        /// The endpoint that returns the gateway address as plain text.
        url: String,
    },
    /// Look up an address on a named host interface.
    Interface {
        /// The address family to request.
        family: AddressFamily,
        /// The interface name that the host recognizes.
        interface: String,
    },
}

impl Discovery {
    /// Return the family selected for discovery.
    #[must_use]
    pub fn family(&self) -> AddressFamily {
        match self {
            Self::RouterWan { family }
            | Self::GatewayHttps { family, .. }
            | Self::Interface { family, .. } => *family,
        }
    }
}

/// The destination and its run-time credential references.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Destination {
    /// Update a Domain Name System (DNS) record without Cloudflare proxying.
    CloudflareDns {
        /// The fully qualified DNS record name.
        record: String,
        /// The environment variable name that refers to the Cloudflare zone identifier.
        zone_id_env: String,
        /// The environment variable name that refers to the bearer token.
        token_env: String,
    },
    /// Report the address to an endpoint over Hypertext Transfer Protocol Secure (HTTPS).
    Https {
        /// The HTTPS endpoint address.
        url: String,
        /// The environment variable name that refers to the bearer token.
        token_env: String,
    },
}

/// A validated reporter configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    service: Service,
    discovery: Discovery,
    destination: Destination,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Service {
    interval: Duration,
    retry_initial: Duration,
    retry_max: Duration,
    router_timeout: Duration,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawManifest {
    service: RawService,
    discovery: Discovery,
    destination: Destination,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawService {
    #[serde(rename = "interval_seconds")]
    interval: u32,
    #[serde(rename = "retry_initial_seconds")]
    initial_retry: Option<u32>,
    #[serde(rename = "retry_max_seconds")]
    maximum_retry: Option<u32>,
    #[serde(rename = "router_timeout_milliseconds")]
    router_timeout: Option<u32>,
}

/// A manifest error with no input text or credential values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, Error)]
#[non_exhaustive]
pub enum ManifestError {
    /// The document does not match the expected TOML schema.
    #[display("invalid address reporter manifest syntax or fields")]
    Syntax,
    /// The poll interval or retry bounds are invalid.
    #[display("address reporter intervals must satisfy 0 < retry initial <= retry maximum <= poll interval")]
    Interval,
    /// The router address query timeout is zero.
    #[display("router_timeout_milliseconds must be greater than zero")]
    RouterTimeout,
    /// The selected router address family is unsupported.
    #[display("router-wan requires ipv4; use gateway-https for ipv6")]
    RouterFamily,
    /// The configured interface name is invalid.
    #[display("invalid network interface name")]
    Interface,
    /// The configured DNS record name is invalid.
    #[display("invalid fully qualified DNS record name")]
    Record,
    /// A reference is not an environment variable name.
    #[display("invalid credential environment variable name")]
    CredentialReference,
    /// The endpoint address is invalid.
    #[display("invalid HTTPS endpoint address")]
    Endpoint,
}

impl Manifest {
    /// Parse and validate a reporter manifest in Tom's Obvious, Minimal Language (TOML).
    ///
    /// If retry bounds are omitted, the first retry waits one second. The maximum
    /// wait is 60 seconds or the poll interval, whichever is smaller.
    ///
    /// # Errors
    /// Return a [`ManifestError`] if the input is invalid.
    pub fn from_toml(input: &str) -> Result<Self, ManifestError> {
        toml::from_str::<RawManifest>(input)
            .map_err(|_| ManifestError::Syntax)?
            .try_into()
    }

    /// Return the wait after a successful check.
    #[must_use]
    pub fn interval(&self) -> Duration {
        self.service.interval
    }

    /// Return the bounded router query timeout. The default is two seconds.
    #[must_use]
    pub fn router_timeout(&self) -> Duration {
        self.service.router_timeout
    }

    /// Return the initial and maximum retry waits.
    #[must_use]
    pub fn retry_bounds(&self) -> (Duration, Duration) {
        (self.service.retry_initial, self.service.retry_max)
    }

    /// Return the validated source.
    #[must_use]
    pub fn discovery(&self) -> &Discovery {
        &self.discovery
    }

    /// Return the validated destination.
    #[must_use]
    pub fn destination(&self) -> &Destination {
        &self.destination
    }
}

impl TryFrom<RawManifest> for Manifest {
    type Error = ManifestError;

    fn try_from(raw: RawManifest) -> Result<Self, Self::Error> {
        let interval = raw.service.interval;
        let initial = raw.service.initial_retry.unwrap_or(1);
        let maximum = raw.service.maximum_retry.unwrap_or(interval.min(60));
        if initial == 0 || initial > maximum || maximum > interval {
            return Err(ManifestError::Interval);
        }
        let router_timeout = raw.service.router_timeout.unwrap_or(2_000);
        if router_timeout == 0 {
            return Err(ManifestError::RouterTimeout);
        }
        let discovery = match raw.discovery {
            Discovery::RouterWan {
                family: AddressFamily::Ipv6,
            } => {
                return Err(ManifestError::RouterFamily);
            }
            Discovery::Interface { ref interface, .. }
                if interface.is_empty()
                    || interface.trim() != interface
                    || interface.contains(char::is_control) =>
            {
                return Err(ManifestError::Interface);
            }
            Discovery::GatewayHttps { family, url } => Discovery::GatewayHttps {
                family,
                url: validate_endpoint(&url)?.into(),
            },
            source => source,
        };
        let destination = match raw.destination {
            Destination::CloudflareDns {
                record,
                zone_id_env,
                token_env,
            } => {
                validate_reference(&zone_id_env)?;
                validate_reference(&token_env)?;
                let record = record.strip_suffix('.').unwrap_or(&record);
                validate_record(record)?;
                Destination::CloudflareDns {
                    record: record.to_ascii_lowercase(),
                    zone_id_env,
                    token_env,
                }
            }
            Destination::Https { url, token_env } => {
                validate_reference(&token_env)?;
                let endpoint = validate_endpoint(&url)?;
                Destination::Https {
                    url: endpoint.into(),
                    token_env,
                }
            }
        };
        Ok(Self {
            service: Service {
                interval: Duration::from_secs(interval.into()),
                retry_initial: Duration::from_secs(initial.into()),
                retry_max: Duration::from_secs(maximum.into()),
                router_timeout: Duration::from_millis(router_timeout.into()),
            },
            discovery,
            destination,
        })
    }
}

fn validate_reference(reference: &str) -> Result<(), ManifestError> {
    let mut bytes = reference.bytes();
    if bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'_')
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        Ok(())
    } else {
        Err(ManifestError::CredentialReference)
    }
}

fn validate_record(record: &str) -> Result<(), ManifestError> {
    if record.len() > 253 || !record.contains('.') || record.parse::<IpAddr>().is_ok() {
        return Err(ManifestError::Record);
    }
    for label in record.split('.') {
        if label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
            || !label
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return Err(ManifestError::Record);
        }
    }
    Ok(())
}

pub(crate) fn validate_endpoint(input: &str) -> Result<Url, ManifestError> {
    let (scheme, rest) = input.split_once("://").ok_or(ManifestError::Endpoint)?;
    let authority = rest
        .split_once('/')
        .map_or(rest, |(authority, _)| authority);
    if !scheme.eq_ignore_ascii_case("https")
        || authority.is_empty()
        || authority.contains('@')
        || input.contains(|c: char| c.is_whitespace() || c.is_control() || c == '\\')
    {
        return Err(ManifestError::Endpoint);
    }
    let endpoint = Url::parse(input).map_err(|_| ManifestError::Endpoint)?;
    if endpoint.host().is_none() || endpoint.query().is_some() || endpoint.fragment().is_some() {
        return Err(ManifestError::Endpoint);
    }
    Ok(endpoint)
}

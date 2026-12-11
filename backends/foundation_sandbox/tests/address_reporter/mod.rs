#[cfg(all(not(target_family = "wasm"), feature = "address-reporter-cloudflare"))]
mod cloudflare_dns;
#[cfg(not(target_family = "wasm"))]
mod gateway_https;
#[cfg(not(target_family = "wasm"))]
mod http_fixture;
#[cfg(all(not(target_family = "wasm"), feature = "address-reporter-service"))]
mod native_service;
mod router_wan;
#[cfg(all(not(target_family = "wasm"), feature = "address-reporter-cloudflare"))]
mod zone_types;

use std::collections::VecDeque;
use std::future::pending;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use foundation_auth::Secret;
use foundation_context::env::{Timer, TimerFuture};
use foundation_context::{Ctx, Instant};
use foundation_core::valtron::SimulatedClock;
use foundation_sandbox::address_reporter::{
    reconcile, run, AddressDiscovery, AddressFamily, CredentialSource, Credentials, Destination,
    Discovery, EffectError, Manifest, ManifestError, Outcome, Publication, ReporterEnv,
    ReporterError, ReporterState, ReportingDestination,
};
use futures::{executor::block_on, FutureExt};

const ADDRESS_A: IpAddr = IpAddr::V4(Ipv4Addr::new(8, 8, 4, 4));
const ADDRESS_B: IpAddr = IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1));
const DNS: &str = r#"
[service]
interval_seconds = 300

[discovery]
source = "router-wan"
family = "ipv4"

[destination]
kind = "cloudflare-dns"
record = "Tower.Example.Net."
zone_id_env = "CF_ZONE_ID"
token_env = "CF_DNS_TOKEN"
"#;
const HTTPS: &str = r#"
[service]
interval_seconds = 15
retry_initial_seconds = 3
retry_max_seconds = 7

[discovery]
source = "interface"
family = "ipv6"
interface = "Ethernet Adapter"

[destination]
kind = "https"
url = "https://registry.example.net/hosts/tower/address"
token_env = "REGISTRY_TOKEN"
"#;

#[test]
fn validates_and_normalizes_manifest() {
    let dns = Manifest::from_toml(DNS).unwrap();
    assert_eq!(dns.interval(), Duration::from_secs(300));
    assert_eq!(
        dns.retry_bounds(),
        (Duration::from_secs(1), Duration::from_secs(60))
    );
    assert!(matches!(
        dns.discovery(),
        Discovery::RouterWan {
            family: AddressFamily::Ipv4
        }
    ));
    assert!(
        matches!(dns.destination(), Destination::CloudflareDns { record, .. } if record == "tower.example.net")
    );

    let https = Manifest::from_toml(&HTTPS.replace("https://", "HTTPS://")).unwrap();
    assert_eq!(
        https.retry_bounds(),
        (Duration::from_secs(3), Duration::from_secs(7))
    );
    assert!(
        matches!(https.discovery(), Discovery::Interface { family: AddressFamily::Ipv6, interface } if interface == "Ethernet Adapter")
    );
    assert!(
        matches!(https.destination(), Destination::Https { url, .. } if url == "https://registry.example.net/hosts/tower/address")
    );
}

#[test]
fn rejects_invalid_or_inline_credentials_without_showing_input() {
    let samples = [
        (DNS.replace("300", "0"), ManifestError::Interval),
        (
            HTTPS.replace("retry_max_seconds = 7", "retry_max_seconds = 2"),
            ManifestError::Interval,
        ),
        (
            HTTPS.replace("retry_max_seconds = 7", "retry_max_seconds = 16"),
            ManifestError::Interval,
        ),
        (
            DNS.replace("Tower.Example.Net.", "bad..example"),
            ManifestError::Record,
        ),
        (
            DNS.replace("CF_ZONE_ID", "bad/zone"),
            ManifestError::CredentialReference,
        ),
        (
            HTTPS.replace("Ethernet Adapter", ""),
            ManifestError::Interface,
        ),
        (HTTPS.replace("ipv6", "any"), ManifestError::Syntax),
        (
            DNS.replace("token_env = \"CF_DNS_TOKEN\"", "token = \"secret-value\""),
            ManifestError::Syntax,
        ),
        (
            HTTPS.replace("https://", "http://"),
            ManifestError::Endpoint,
        ),
        (
            HTTPS.replace("https://", "https://token:secret-value@"),
            ManifestError::Endpoint,
        ),
        (
            HTTPS.replace("/address\"", "/address?key=secret-value\""),
            ManifestError::Endpoint,
        ),
        (
            HTTPS.replace("/address\"", "/address#secret-value\""),
            ManifestError::Endpoint,
        ),
    ];
    for (input, expected) in samples {
        let error = Manifest::from_toml(&input).unwrap_err();
        assert_eq!(error, expected);
        assert!(!format!("{error} {error:?}").contains("secret-value"));
    }
}

struct AddressSequence(Mutex<VecDeque<IpAddr>>);

#[async_trait]
impl AddressDiscovery for AddressSequence {
    async fn discover(&self, _source: &Discovery) -> Result<IpAddr, EffectError> {
        self.0
            .lock()
            .unwrap()
            .pop_front()
            .ok_or(EffectError::Missing)
    }
}

#[derive(Default)]
struct TestSecrets(Mutex<Vec<String>>);

#[async_trait]
impl CredentialSource for TestSecrets {
    async fn read(&self, reference: &str) -> Result<Secret, EffectError> {
        self.0.lock().unwrap().push(reference.to_owned());
        match reference {
            "CF_ZONE_ID" => Ok(Secret::new("0123456789abcdef0123456789abcdef")),
            "CF_DNS_TOKEN" => Ok(Secret::new("test-dns-secret")),
            "REGISTRY_TOKEN" => Ok(Secret::new("test-registry-secret")),
            "INVALID_TOKEN" => Ok(Secret::new("bad\nvalue")),
            _ => Err(EffectError::Missing),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum ReportAction {
    Confirm,
    Fail,
    LoseAcknowledgement,
    WrongAcknowledgement,
}

#[derive(Default)]
struct ExternalState {
    current_dns: Option<Publication>,
    current_https: Option<Publication>,
    attempts: Vec<(Destination, Publication)>,
    actions: VecDeque<ReportAction>,
}

// This memory service models two external providers that need accounts to run live.
#[derive(Default)]
struct ExternalService(Mutex<ExternalState>);

#[async_trait]
impl ReportingDestination for ExternalService {
    async fn read(
        &self,
        destination: &Destination,
        credentials: &Credentials,
        family: AddressFamily,
    ) -> Result<Option<Publication>, EffectError> {
        let state = self.0.lock().unwrap();
        match (destination, credentials) {
            (Destination::CloudflareDns { .. }, Credentials::CloudflareDns { token, .. }) => {
                assert_eq!(token.expose(), "test-dns-secret");
                assert_eq!(family, AddressFamily::Ipv4);
                Ok(state.current_dns)
            }
            (Destination::Https { .. }, Credentials::Https { token }) => {
                assert_eq!(token.expose(), "test-registry-secret");
                assert_eq!(family, AddressFamily::Ipv6);
                Ok(state.current_https)
            }
            _ => Err(EffectError::Refused),
        }
    }

    async fn publish(
        &self,
        destination: &Destination,
        credentials: &Credentials,
        publication: Publication,
    ) -> Result<Publication, EffectError> {
        let mut state = self.0.lock().unwrap();
        state.attempts.push((destination.clone(), publication));
        let action = state.actions.pop_front().unwrap_or(ReportAction::Confirm);
        let current = match (destination, credentials) {
            (Destination::CloudflareDns { .. }, Credentials::CloudflareDns { .. }) => {
                &mut state.current_dns
            }
            (Destination::Https { .. }, Credentials::Https { .. }) => &mut state.current_https,
            _ => return Err(EffectError::Refused),
        };
        match action {
            ReportAction::Confirm => {
                *current = Some(publication);
                Ok(publication)
            }
            ReportAction::Fail => Err(EffectError::Unavailable),
            ReportAction::LoseAcknowledgement => {
                *current = Some(publication);
                Err(EffectError::Unavailable)
            }
            ReportAction::WrongAcknowledgement => Ok(Publication {
                proxied: true,
                ..publication
            }),
        }
    }
}

#[derive(Default)]
struct State {
    history: Mutex<Vec<(Destination, AddressFamily, IpAddr)>>,
    fail_write: AtomicBool,
}

#[async_trait]
impl ReporterState for State {
    async fn read(
        &self,
        destination: &Destination,
        family: AddressFamily,
    ) -> Result<Option<IpAddr>, EffectError> {
        Ok(self
            .history
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find(|(key, value, _)| key == destination && *value == family)
            .map(|(_, _, address)| *address))
    }

    async fn write(
        &self,
        destination: &Destination,
        family: AddressFamily,
        address: IpAddr,
    ) -> Result<(), EffectError> {
        if self.fail_write.load(Ordering::Relaxed) {
            return Err(EffectError::Unavailable);
        }
        self.history
            .lock()
            .unwrap()
            .push((destination.clone(), family, address));
        Ok(())
    }
}

struct TestTimer {
    waits: Mutex<Vec<Duration>>,
    clock: Arc<SimulatedClock>,
    stop_after: usize,
}

impl Timer for TestTimer {
    fn sleep_until(&self, ctx: Ctx, deadline: Instant) -> TimerFuture {
        let wait = deadline.duration_since(ctx.clock().now());
        let mut waits = self.waits.lock().unwrap();
        waits.push(wait);
        if waits.len() >= self.stop_after {
            return Box::pin(pending());
        }
        self.clock.advance(wait);
        Box::pin(async {})
    }
}

struct Fixture {
    ctx: Ctx,
    secrets: Arc<TestSecrets>,
    external: Arc<ExternalService>,
    state: Arc<State>,
    timer: Arc<TestTimer>,
}

impl Fixture {
    fn new(addresses: impl IntoIterator<Item = IpAddr>, stop_after: usize) -> Self {
        let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
        let ctx = Ctx::fixed(clock.clone());
        let secrets = Arc::new(TestSecrets::default());
        let external = Arc::new(ExternalService::default());
        let state = Arc::new(State::default());
        let timer = Arc::new(TestTimer {
            waits: Mutex::default(),
            clock,
            stop_after,
        });
        ctx.store(ReporterEnv::new(
            Arc::new(AddressSequence(Mutex::new(addresses.into_iter().collect()))),
            secrets.clone(),
            external.clone(),
            state.clone(),
            timer.clone(),
        ));
        Self {
            ctx,
            secrets,
            external,
            state,
            timer,
        }
    }

    fn saved(&self) -> Vec<IpAddr> {
        self.state
            .history
            .lock()
            .unwrap()
            .iter()
            .map(|entry| entry.2)
            .collect()
    }
}

fn dns_only(address: IpAddr) -> Publication {
    Publication {
        address,
        proxied: false,
    }
}

#[test]
fn reports_only_changes_and_repairs_the_saved_address() {
    let manifest = Manifest::from_toml(DNS).unwrap();
    let fixture = Fixture::new([ADDRESS_A, ADDRESS_A, ADDRESS_B], 0);
    fixture.external.0.lock().unwrap().current_dns = Some(dns_only(ADDRESS_A));
    block_on(
        fixture
            .state
            .write(manifest.destination(), AddressFamily::Ipv4, ADDRESS_B),
    )
    .unwrap();

    assert_eq!(
        block_on(reconcile(&fixture.ctx, &manifest)),
        Ok(Outcome::Unchanged(ADDRESS_A))
    );
    assert_eq!(
        block_on(reconcile(&fixture.ctx, &manifest)),
        Ok(Outcome::Unchanged(ADDRESS_A))
    );
    assert_eq!(
        block_on(reconcile(&fixture.ctx, &manifest)),
        Ok(Outcome::Published(ADDRESS_B))
    );
    assert_eq!(fixture.saved(), [ADDRESS_B, ADDRESS_A, ADDRESS_B]);
    let external = fixture.external.0.lock().unwrap();
    assert_eq!(
        external.attempts,
        [(manifest.destination().clone(), dns_only(ADDRESS_B))]
    );
    assert_eq!(external.current_dns, Some(dns_only(ADDRESS_B)));
}

#[test]
fn retries_with_bounded_waits_and_resets_after_success() {
    let manifest = Manifest::from_toml(&DNS.replace(
        "300",
        "15\nretry_initial_seconds = 3\nretry_max_seconds = 7",
    ))
    .unwrap();
    let fixture = Fixture::new(
        [
            ADDRESS_B, ADDRESS_B, ADDRESS_B, ADDRESS_B, ADDRESS_B, ADDRESS_A,
        ],
        6,
    );
    {
        let mut external = fixture.external.0.lock().unwrap();
        external.actions = [
            ReportAction::Fail,
            ReportAction::Fail,
            ReportAction::Fail,
            ReportAction::Fail,
            ReportAction::Confirm,
            ReportAction::Fail,
        ]
        .into();
    }
    assert_eq!(run(&fixture.ctx, &manifest).now_or_never(), None);
    assert_eq!(
        *fixture.timer.waits.lock().unwrap(),
        [3, 6, 7, 7, 15, 3].map(Duration::from_secs)
    );
    assert_eq!(fixture.saved(), [ADDRESS_B]);
    let external = fixture.external.0.lock().unwrap();
    assert_eq!(
        external
            .attempts
            .iter()
            .map(|entry| entry.1.address)
            .collect::<Vec<_>>(),
        [ADDRESS_B, ADDRESS_B, ADDRESS_B, ADDRESS_B, ADDRESS_B, ADDRESS_A]
    );
    assert_eq!(external.current_dns, Some(dns_only(ADDRESS_B)));
}

#[test]
fn uses_only_the_selected_https_destination_and_credential() {
    let manifest = Manifest::from_toml(HTTPS).unwrap();
    let address = "2606:4700:4700::1111".parse().unwrap();
    let fixture = Fixture::new([address], 0);
    fixture.external.0.lock().unwrap().current_dns = Some(dns_only(ADDRESS_A));

    assert_eq!(
        block_on(reconcile(&fixture.ctx, &manifest)),
        Ok(Outcome::Published(address))
    );
    assert_eq!(fixture.saved(), [address]);
    assert_eq!(*fixture.secrets.0.lock().unwrap(), ["REGISTRY_TOKEN"]);
    let external = fixture.external.0.lock().unwrap();
    assert_eq!(
        external.attempts,
        [(manifest.destination().clone(), dns_only(address))]
    );
    assert_eq!(external.current_dns, Some(dns_only(ADDRESS_A)));
    assert_eq!(external.current_https, Some(dns_only(address)));
}

#[test]
fn reconciles_a_lost_acknowledgement_after_restart() {
    let manifest = Manifest::from_toml(DNS).unwrap();
    let first = Fixture::new([ADDRESS_B], 0);
    first
        .external
        .0
        .lock()
        .unwrap()
        .actions
        .push_back(ReportAction::LoseAcknowledgement);
    assert_eq!(
        block_on(reconcile(&first.ctx, &manifest)),
        Err(ReporterError::Publish(EffectError::Unavailable))
    );
    assert_eq!(first.saved(), [] as [IpAddr; 0]);

    let restarted = Ctx::fixed(first.timer.clock.clone());
    restarted.store(ReporterEnv::new(
        Arc::new(AddressSequence(Mutex::new([ADDRESS_B].into()))),
        first.secrets.clone(),
        first.external.clone(),
        first.state.clone(),
        first.timer.clone(),
    ));
    assert_eq!(
        block_on(reconcile(&restarted, &manifest)),
        Ok(Outcome::Unchanged(ADDRESS_B))
    );
    assert_eq!(first.saved(), [ADDRESS_B]);
    assert_eq!(first.external.0.lock().unwrap().attempts.len(), 1);
}

#[test]
fn requires_the_destination_to_confirm_unproxied_mode() {
    let manifest = Manifest::from_toml(DNS).unwrap();
    let fixture = Fixture::new([ADDRESS_B, ADDRESS_B], 0);
    {
        let mut external = fixture.external.0.lock().unwrap();
        external.current_dns = Some(Publication {
            address: ADDRESS_B,
            proxied: true,
        });
        external
            .actions
            .push_back(ReportAction::WrongAcknowledgement);
    }
    assert_eq!(
        block_on(reconcile(&fixture.ctx, &manifest)),
        Err(ReporterError::Acknowledgement)
    );
    assert_eq!(fixture.saved(), [] as [IpAddr; 0]);
    assert_eq!(
        block_on(reconcile(&fixture.ctx, &manifest)),
        Ok(Outcome::Published(ADDRESS_B))
    );
    assert_eq!(fixture.saved(), [ADDRESS_B]);
    assert_eq!(
        fixture.external.0.lock().unwrap().current_dns,
        Some(dns_only(ADDRESS_B))
    );
}

#[test]
fn filters_nonpublic_addresses_before_credentials_or_publication() {
    for (config, samples) in [
        (
            DNS,
            &[
                "0.0.0.0",
                "10.0.0.1",
                "100.64.0.1",
                "127.0.0.1",
                "169.254.0.1",
                "172.31.0.1",
                "192.168.0.1",
                "192.0.2.1",
                "198.18.0.1",
                "198.51.100.1",
                "203.0.113.1",
                "224.0.0.1",
                "255.255.255.255",
            ][..],
        ),
        (
            HTTPS,
            &[
                "::",
                "::1",
                "::ffff:8.8.4.4",
                "2001:db8::1",
                "3fff:10::1",
                "fd00::1",
                "fe80::1",
                "ff00::1",
            ][..],
        ),
    ] {
        let manifest = Manifest::from_toml(config).unwrap();
        let fixture = Fixture::new(samples.iter().map(|sample| sample.parse().unwrap()), 0);
        for address in samples {
            assert_eq!(
                block_on(reconcile(&fixture.ctx, &manifest)),
                Err(ReporterError::NonPublic),
                "{address}"
            );
        }
        assert_eq!(fixture.saved(), [] as [IpAddr; 0]);
        assert!(fixture.secrets.0.lock().unwrap().is_empty());
        assert_eq!(
            fixture.external.0.lock().unwrap().attempts,
            [] as [(Destination, Publication); 0]
        );
    }
}

#[test]
fn returns_typed_errors_for_missing_effects_family_and_credentials() {
    let manifest = Manifest::from_toml(DNS).unwrap();
    let fixture = Fixture::new(
        [
            "2606:4700:4700::1111".parse().unwrap(),
            ADDRESS_B,
            ADDRESS_B,
        ],
        0,
    );
    assert_eq!(
        block_on(reconcile(
            &Ctx::fixed(fixture.timer.clock.clone()),
            &manifest
        )),
        Err(ReporterError::MissingEnv)
    );
    assert_eq!(
        block_on(reconcile(&fixture.ctx, &manifest)),
        Err(ReporterError::Family)
    );
    for (reference, error) in [
        ("UNKNOWN", EffectError::Missing),
        ("INVALID_TOKEN", EffectError::Invalid),
    ] {
        let manifest = Manifest::from_toml(&DNS.replace("CF_DNS_TOKEN", reference)).unwrap();
        assert_eq!(
            block_on(reconcile(&fixture.ctx, &manifest)),
            Err(ReporterError::Credential(error))
        );
    }
    assert_eq!(fixture.saved(), [] as [IpAddr; 0]);
    assert_eq!(
        fixture.external.0.lock().unwrap().attempts,
        [] as [(Destination, Publication); 0]
    );
}

#[test]
fn repairs_state_after_an_acknowledged_write_without_republishing() {
    let manifest = Manifest::from_toml(DNS).unwrap();
    let fixture = Fixture::new([ADDRESS_B, ADDRESS_B], 0);
    fixture.state.fail_write.store(true, Ordering::Relaxed);
    assert_eq!(
        block_on(reconcile(&fixture.ctx, &manifest)),
        Err(ReporterError::WriteState(EffectError::Unavailable))
    );
    assert_eq!(fixture.saved(), [] as [IpAddr; 0]);

    fixture.state.fail_write.store(false, Ordering::Relaxed);
    assert_eq!(
        block_on(reconcile(&fixture.ctx, &manifest)),
        Ok(Outcome::Unchanged(ADDRESS_B))
    );
    assert_eq!(fixture.saved(), [ADDRESS_B]);
    assert_eq!(fixture.external.0.lock().unwrap().attempts.len(), 1);
}

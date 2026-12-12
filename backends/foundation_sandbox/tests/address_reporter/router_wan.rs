use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use foundation_sandbox::address_reporter::{
    reconcile, AddressDiscovery, AddressFamily, Discovery, EffectError, Manifest, ManifestError,
    ReporterEnv, ReporterError, RouterDatagram, RouterWanDiscovery, RouterWanNetwork,
};
use futures::executor::block_on;

use super::{Fixture, DNS};

const GATEWAY: Ipv4Addr = Ipv4Addr::new(192, 168, 42, 1);
const SOURCE: Discovery = Discovery::RouterWan {
    family: AddressFamily::Ipv4,
};

struct Network {
    sender: SocketAddr,
    reply: Option<Vec<u8>>,
}

#[async_trait]
impl RouterWanNetwork for Network {
    async fn gateway_ipv4(&self) -> Result<Ipv4Addr, EffectError> {
        Ok(GATEWAY)
    }

    async fn exchange(
        &self,
        gateway: SocketAddr,
        request: [u8; 2],
    ) -> Result<RouterDatagram, EffectError> {
        assert_eq!(gateway, SocketAddr::from((GATEWAY, 5351)));
        assert_eq!(request, [0, 0]);
        if let Some(bytes) = &self.reply {
            return Ok(RouterDatagram {
                sender: self.sender,
                bytes: bytes.clone(),
            });
        }
        std::future::pending().await
    }
}

fn reply(address: Ipv4Addr) -> Vec<u8> {
    let mut bytes = vec![0, 128, 0, 0, 0, 0, 1, 2];
    bytes.extend_from_slice(&address.octets());
    bytes
}

fn discovery(fixture: &Fixture, reply: Option<Vec<u8>>, sender: SocketAddr) -> RouterWanDiscovery {
    RouterWanDiscovery::new(
        &fixture.ctx,
        Arc::new(Network { sender, reply }),
        fixture.timer.clone(),
        Duration::from_secs(2),
    )
}

#[test]
fn checks_address_packet_shape_and_sender() {
    let fixture = Fixture::new([], 0);
    let sender = SocketAddr::from((GATEWAY, 5351));
    let endpoint = Ipv4Addr::new(1, 1, 1, 1);
    let valid = reply(endpoint);
    assert_eq!(
        block_on(discovery(&fixture, Some(valid.clone()), sender).discover(&SOURCE)),
        Ok(IpAddr::V4(endpoint))
    );

    let mut bad_version = valid.clone();
    bad_version[0] = 1;
    let mut bad_operation = valid.clone();
    bad_operation[1] = 129;
    let mut denied = valid.clone();
    denied[3] = 2;
    let mut extra = valid.clone();
    extra.push(0);
    for (packet, source, failure) in [
        (
            valid.clone(),
            SocketAddr::from((GATEWAY, 5350)),
            EffectError::Invalid,
        ),
        (valid[..11].to_vec(), sender, EffectError::Invalid),
        (bad_version, sender, EffectError::Invalid),
        (bad_operation, sender, EffectError::Invalid),
        (denied, sender, EffectError::Refused),
        (extra, sender, EffectError::Invalid),
    ] {
        assert_eq!(
            block_on(discovery(&fixture, Some(packet), source).discover(&SOURCE)),
            Err(failure)
        );
    }
}

#[test]
fn missing_reply_uses_the_injected_deadline() {
    let fixture = Fixture::new([], 2);
    let sender = SocketAddr::from((GATEWAY, 5351));
    let source = discovery(&fixture, None, sender);
    assert_eq!(
        block_on(source.discover(&SOURCE)),
        Err(EffectError::RouterUnavailable)
    );
    assert_eq!(
        *fixture.timer.waits.lock().unwrap(),
        [Duration::from_secs(2)]
    );
}

#[test]
fn private_router_reply_is_never_published() {
    let fixture = Fixture::new([], 0);
    let sender = SocketAddr::from((GATEWAY, 5351));
    let source = discovery(&fixture, Some(reply(Ipv4Addr::new(100, 64, 10, 2))), sender);
    fixture.ctx.store(ReporterEnv::new(
        Arc::new(source),
        fixture.secrets.clone(),
        fixture.external.clone(),
        fixture.state.clone(),
        fixture.timer.clone(),
    ));
    let manifest = Manifest::from_toml(DNS).unwrap();
    assert_eq!(
        block_on(reconcile(&fixture.ctx, &manifest)),
        Err(ReporterError::NonPublic)
    );
    assert!(fixture.secrets.0.lock().unwrap().is_empty());
    assert_eq!(fixture.saved(), [] as [IpAddr; 0]);
    assert_eq!(
        fixture.external.0.lock().unwrap().attempts,
        [] as [(
            foundation_sandbox::address_reporter::Destination,
            foundation_sandbox::address_reporter::Publication
        ); 0]
    );
}

#[test]
fn router_family_and_timeout_are_validated() {
    assert_eq!(
        Manifest::from_toml(&DNS.replace("ipv4", "ipv6")),
        Err(ManifestError::RouterFamily)
    );
    let options = DNS.replace(
        "interval_seconds = 300",
        "interval_seconds = 300\nrouter_timeout_milliseconds = 125",
    );
    let manifest = Manifest::from_toml(&options).unwrap();
    assert_eq!(manifest.router_timeout(), Duration::from_millis(125));
    assert_eq!(
        Manifest::from_toml(&options.replace("125", "0")),
        Err(ManifestError::RouterTimeout)
    );
}

#[cfg(all(target_os = "linux", feature = "address-reporter-service"))]
#[test]
fn linux_default_gateway_can_supply_a_public_address() {
    use foundation_context::Ctx;
    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_sandbox::address_reporter::service::linux_router_wan_discovery;

    if std::env::var("EWE_TEST_ROUTER_WAN").as_deref() != Ok("1") {
        return;
    }
    let ctx = Ctx::host();
    let env = foundation_core::env::system(&ctx).expect("native clock and timer");
    let files = NativeFs::for_host("/").expect("native route access");
    let adapter = linux_router_wan_discovery(
        &ctx,
        files,
        env.timer().expect("the Env timer is installed"),
        Duration::from_secs(2),
        32 * 1024,
    );
    let address = block_on(adapter.discover(&SOURCE)).expect("gateway reports its IPv4 address");
    let fixture = Fixture::new([address], 0);
    assert!(block_on(reconcile(&fixture.ctx, &Manifest::from_toml(DNS).unwrap())).is_ok());
}

use std::{net::SocketAddr, sync::Arc, time::Duration};

use foundation_context::Ctx;
use foundation_core::env;
use foundation_http::ShutdownSignal;
use foundation_sandbox::{
    host_client::{connect_native_https_host, HostIdentity},
    native::{
        connect::ConnectAddr,
        serve::{bind_control_pipe, bind_control_tls, start_bound, ServeConfig, TlsControl},
        windows_pipe::WindowsPipeName,
    },
    shared::{
        control::{
            testing::{in_memory_connector, spec, ScriptedSlave, SimDriver},
            ManagerConfig, MemoryRecordStore, SandboxManager, SandboxProvider, SandboxRpcClient,
        },
        ids::DriverId,
        limits::SandboxLimits,
        Secret,
    },
};
use zeroize::Zeroizing;

struct StopOnDrop(Arc<ShutdownSignal>);

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        self.0.turn_on();
    }
}

#[test]
fn windows_pipe_and_https_share_the_manager() {
    let _serial = crate::control::support::serial();
    crate::pool::pool();
    let ctx = Ctx::host();
    ctx.store(env::system(&ctx).expect("the host environment builds"));
    let identity = HostIdentity::new([19; 32]);
    ctx.store(identity.clone());
    let driver = SimDriver::new(DriverId::Firecracker);
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_shutdown_exit(driver.substrate());
    let manager = Arc::new(SandboxManager::new(
        ctx.clone(),
        vec![Arc::new(driver)],
        in_memory_connector(slave),
        Arc::new(MemoryRecordStore::default()),
        ManagerConfig::default(),
    ));
    let shutdown = StopOnDrop(Arc::new(ShutdownSignal::new()));
    let limits = SandboxLimits::default().with_rpc_timeout(Duration::from_secs(20));
    let name = WindowsPipeName::new(format!("ewe-win-manager-{}", std::process::id())).unwrap();
    let pipe = bind_control_pipe(
        name.clone(),
        Arc::clone(&shutdown.0),
        &ServeConfig::default().with_limits(limits.clone()),
    )
    .expect("bind the private control pipe");
    let token = Secret::new("windows-fixture-token");
    let tls = TlsControl::from_pem(
        include_bytes!("../../../foundation_netio/tests/fixtures/quic_cert.pem").to_vec(),
        Zeroizing::new(
            include_bytes!("../../../foundation_netio/tests/fixtures/quic_key.pem").to_vec(),
        ),
        token.clone(),
        identity,
    )
    .expect("configure the fixture's authenticated network listener");
    let network = bind_control_tls(
        SocketAddr::from(([127, 0, 0, 1], 0)),
        Arc::clone(&shutdown.0),
        tls,
    )
    .expect("bind the fixture's network listener");
    let uri = format!("https://{}", network.local_addr().unwrap());
    let pipe_done = start_bound(ctx.clone(), manager.clone(), pipe, None, limits.clone()).unwrap();
    let network_done = start_bound(ctx.clone(), manager, network, None, limits.clone()).unwrap();

    crate::pool::block_on(async move {
        let local =
            SandboxRpcClient::connect(ctx.clone(), ConnectAddr::NamedPipe(name), limits.clone())
                .unwrap();
        let sandbox = local
            .create(spec())
            .await
            .expect("create through the private pipe");
        let ca = include_str!("../../../foundation_netio/tests/fixtures/quic_ca.pem");
        let network = connect_native_https_host(ctx, &uri, ca, token, limits)
            .await
            .expect("authenticate on the network listener");
        let listed = network
            .provider
            .list()
            .await
            .expect("list over the network listener");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, sandbox.id().as_str());
        sandbox
            .stop()
            .await
            .expect("stop the same sandbox through the private pipe");
    });
    shutdown.0.turn_on();
    crate::pool::block_on(pipe_done).expect("the private pipe stops");
    crate::pool::block_on(network_done).expect("the network listener stops");
}

//! Re-open a real saved `WireGuard` host in fresh operator processes.

use super::{Running, TlsControl};
use foundation_context::{Clock, Ctx};
use foundation_sandbox::native::enrollment::{
    EnrollmentConfig, EnrollmentInvite, EnrollmentServer,
};
use foundation_sandbox::native::serve::TlsSurface;
use foundation_sandbox::native::storage::NativeDeploymentStore;
use foundation_sandbox::native::wireguard::WireGuardHost;
use foundation_sandbox::shared::control::testing::{ScriptedSlave, SimDriver};
use foundation_sandbox::shared::ids::DriverId;
use foundation_wireguard::native::overlay_acceptor::OverlayAcceptor;
use std::io::Write as _;
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::Arc;
use std::time::Duration;

fn command(
    operator: &Path,
    clock: &dyn Clock,
    home: &Path,
    args: &[&str],
    invitation: Option<&str>,
) -> Output {
    let started = clock.now();
    let mut command = Command::new(operator);
    command
        .env_clear()
        .env("HOME", home)
        .env("PATH", "/usr/bin:/bin")
        .env("EWE_SANDBOX_CONFIG_DIR", home.join("sandbox"))
        .args(args)
        .stdin(if invitation.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().expect("start a fresh operator process");
    if let Some(invitation) = invitation {
        child
            .stdin
            .take()
            .expect("invitation pipe")
            .write_all(invitation.as_bytes())
            .expect("send the ephemeral invitation");
    }
    while child
        .try_wait()
        .expect("check the operator process")
        .is_none()
    {
        if clock.now().duration_since(started) >= Duration::from_secs(80) {
            child.kill().expect("stop only the overdue fixture process");
            let _ = child.wait();
            panic!("the isolated operator command exceeded its outer deadline: {args:?}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let result = child
        .wait_with_output()
        .expect("collect the operator status");
    println!(
        "{args:?} status={} elapsed={:.2?}",
        result.status,
        clock.now().duration_since(started)
    );
    result
}

async fn start_host(
    ctx: &Ctx,
    state: &Path,
    tcp: TcpListener,
    endpoint: String,
) -> (Running, Running, zeroize::Zeroizing<String>) {
    let address = tcp.local_addr().expect("local enrollment address");
    super::super::enrollment::bind_enrollment_storage(ctx, state).await;
    let files = NativeDeploymentStore::from_ctx(ctx).expect("paired host file store");
    let authority = Arc::new(
        EnrollmentServer::open(ctx.clone(), state, &endpoint, EnrollmentConfig::default())
            .await
            .expect("the enrollment identity opens"),
    );
    let tls = TlsControl::managed(Arc::clone(&authority)).expect("the enrollment key loads");
    let wireguard =
        WireGuardHost::open(ctx.clone(), files.state_files().clone(), address, endpoint)
            .await
            .expect("the saved peer host starts");
    let peer = wireguard.peer();
    let listener = peer
        .tcp_listen(address.port())
        .expect("overlay-only control listener");
    let overlay = OverlayAcceptor::new(listener, peer.overlay_ip(), address.port());
    ctx.store(wireguard);
    let driver = SimDriver::new(DriverId::Firecracker);
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_shutdown_exit(driver.substrate());
    let manager = super::super::manager(ctx, driver, slave);
    let direct = Running::start(
        ctx.clone(),
        Arc::clone(&manager),
        Arc::new(tcp),
        tls.clone().with_surface(TlsSurface::Enrollment),
    );
    let control_listener = Running::start(
        ctx.clone(),
        manager,
        Arc::new(overlay),
        tls.with_surface(TlsSurface::Control),
    );
    (
        direct,
        control_listener,
        authority
            .issue_invite(foundation_compact::Duration::from_secs(120))
            .expect("issue the 120 second invitation")
            .encode(),
    )
}

/// See [Connect to a host over `WireGuard`](../../docs/guides/hosts/how-to-connect-over-wireguard.md).
#[test]
#[ignore = "manual WireGuard replay keeps the reported 120-second invitation lifetime"]
fn fresh_operator_reopens_saved_wireguard_host_after_invitation_expiry() {
    let _serial = crate::control::support::serial();
    let ctx = super::super::ctx(1794);
    ctx.store(
        foundation_sandbox::native::host::native_host_file_system().expect("open host filesystem"),
    );
    let directory = tempfile::tempdir().expect("private fixture root");
    let operator = directory.path().join("ewe_sandbox");
    std::fs::copy(
        std::env::var_os("EWE_SANDBOX_BIN")
            .expect("set EWE_SANDBOX_BIN to the built ewe_sandbox binary"),
        &operator,
    )
        .expect("keep the same operator build for every replay command");
    let home = directory.path().join("client");
    std::fs::create_dir(&home).expect("private client home");
    let state = directory.path().join("host");
    let tcp = TcpListener::bind("127.0.0.1:0").expect("private enrollment listener");
    let address = tcp.local_addr().expect("local enrollment address");
    let endpoint = format!("https://{address}");
    let clock = ctx.clock();
    let (enrollment, control, invite) =
        crate::pool::block_on(start_host(&ctx, &state, tcp, endpoint));
    let port = address.port().to_string();
    let result = command(
        &operator,
        &*clock,
        &home,
        &[
            "hosts",
            "add",
            "wireguard",
            "saved-tower",
            "--addr",
            "127.0.0.1",
            "--port",
            &port,
            "--invitation-stdin",
        ],
        Some(&invite),
    );
    assert!(
        result.status.success(),
        "enrollment failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let saved_list = ["list", "--host", "saved-tower"];
    let first = command(&operator, &*clock, &home, &saved_list, None);
    assert!(
        first.status.success(),
        "pre-expiry List failed: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert!(
        EnrollmentInvite::verify(&invite, &ctx).is_ok(),
        "the original invite is still within its expiry window"
    );
    let expiry = clock.now() + Duration::from_secs(123);
    while EnrollmentInvite::verify(&invite, &ctx).is_ok() {
        assert!(
            clock.now() < expiry,
            "the original invitation should expire"
        );
        std::thread::sleep(Duration::from_millis(200));
    }
    let first_after = command(&operator, &*clock, &home, &saved_list, None);
    let retry = command(&operator, &*clock, &home, &saved_list, None);
    crate::pool::block_on(async {
        control.stop().await;
        enrollment.stop().await;
    });
    assert!(
        first_after.status.success(),
        "first post-expiry List failed: {}; fresh retry: {}",
        String::from_utf8_lossy(&first_after.stderr),
        String::from_utf8_lossy(&retry.stderr)
    );
    assert!(
        retry.status.success(),
        "second post-expiry List failed: {}",
        String::from_utf8_lossy(&retry.stderr)
    );
}

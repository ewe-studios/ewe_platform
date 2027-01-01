use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use foundation_auth::fingerprint::public_fingerprint;
use foundation_auth::mtls::{client_config_mutual, client_config_pinned};
use foundation_auth::pki::{CaKey, KeyAlgorithm};
use foundation_auth::secret::{SecretDomain, SecretIssuer, SecretRequest, SigningKey};
use foundation_compact::Duration;
use foundation_connectrpc::{ClientOptions, H1Transport, Request, RpcCtx};
use foundation_context::Ctx;
use foundation_http::ShutdownSignal;
use foundation_netio::{netcap::ssl::SSLConnector, HttpClientBuilder};
use foundation_sandbox::native::enrollment::{
    advertised_https_origin, EnrollRequest, EnrollmentConfig, EnrollmentInvite, EnrollmentServer,
    SandboxEnrollmentClient,
};
use foundation_sandbox::native::serve::{bind_control_tls, start_bound, TlsControl};
use foundation_sandbox::shared::command::Command;
use foundation_sandbox::shared::control::testing::{spec, ScriptedSlave, SimDriver};
use foundation_sandbox::shared::control::{SandboxProvider, SandboxRpcClient};
use foundation_sandbox::shared::host::{HostConfig, SandboxHost};
use foundation_sandbox::shared::ids::{DriverId, SandboxId};
use foundation_sandbox::shared::rpc::messages::ExecEventKind;

struct StateDirectory(PathBuf);

impl Drop for StateDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(super) async fn bind_enrollment_storage(ctx: &Ctx, state: &Path) {
    ctx.store(SandboxHost::native(HostConfig {
        state_dir: state.to_path_buf(),
        registry_dir: state.join("fixture-registry"),
        cache_dir: state.join("fixture-cache"),
        ..HostConfig::default()
    }));
    crate::native_storage::bind_fixture(ctx).await;
}

async fn open(ctx: &Ctx, state: &Path) -> EnrollmentServer {
    bind_enrollment_storage(ctx, state).await;

    EnrollmentServer::open(
        ctx.clone(),
        state,
        "https://127.0.0.1",
        EnrollmentConfig::default(),
    )
    .await
    .expect("the managed host opens")
}

fn transport(connector: SSLConnector) -> Arc<H1Transport> {
    let client = HttpClientBuilder::new()
        .with_tls_connector(connector)
        .expect_continue(false)
        .max_redirects(0)
        .read_timeout(super::client_limits().rpc_timeout)
        .build();
    Arc::new(H1Transport::new(client))
}

#[test]
fn managed_enrollment_keeps_the_saved_certificate_after_directory_migration() {
    use foundation_sandbox::native::{host::native_host_file_system, local_tls::LocalTlsRoot};

    let _serial = crate::control::support::serial();
    let ctx = super::ctx(84);
    ctx.store(native_host_file_system().expect("open fixture filesystem"));
    let root = StateDirectory(
        std::env::temp_dir().join(format!("ewe-enroll-legacy-{}", SandboxId::generate(&ctx))),
    );
    let state = root.0.join("state");
    crate::pool::block_on(async {
        let saved = open(&ctx, &state).await;
        let invite = saved.issue_invite(Duration::from_mins(1)).unwrap().encode();
        let initial = EnrollmentInvite::verify(&invite, &ctx).unwrap();
        drop(saved);
        ctx.store(LocalTlsRoot::discover(|key| {
            (key == "EWE_SANDBOX_CONFIG_DIR").then(|| root.0.to_str().unwrap().to_owned())
        }));
        let reopened = open(&ctx, &state).await;
        let invite = reopened
            .issue_invite(Duration::from_mins(1))
            .unwrap()
            .encode();
        let restored = EnrollmentInvite::verify(&invite, &ctx).unwrap();
        assert_eq!(restored.identity, initial.identity);
        assert_eq!(
            restored.tls_fingerprint_sha256,
            initial.tls_fingerprint_sha256
        );
    });
}

/// See the [native storage upgrade guide](../../docs/guides/local/how-to-migrate-native-storage.md).
#[cfg(feature = "workload-delivery")]
#[test]
fn migrated_host_preserves_enrolled_clients_and_the_ordinary_listener_identity() {
    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_sandbox::host_client::FileHostRegistry;
    use foundation_sandbox::native::serve::{bind_control, ServeConfig};
    use foundation_sandbox::shared::listen::ListenAddress;

    let _serial = crate::control::support::serial();
    super::with_watchdog(|| {
        let ctx = super::ctx(86);
        ctx.store(foundation_sandbox::native::host::native_host_file_system().unwrap());
        let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let state = directory.path().join("state");
        crate::pool::block_on(async {
            let before = open(&ctx, &state).await;
            let old_identity = before.identity().clone();
            let old_client = test_certificate(&ctx, &before).await;
            let registry = directory.path().join("registry");
            std::fs::create_dir(&registry).unwrap();
            let new_identity = FileHostRegistry::new(&ctx, NativeFs::new(&registry).unwrap())
                .local_identity(&ctx)
                .await
                .unwrap();
            assert_ne!(old_identity, new_identity);
            drop(before);

            migrate_legacy_enrollment(&ctx, &state, registry, &old_identity, &new_identity).await;

            let reopened = EnrollmentServer::open(
                ctx.clone(),
                &state,
                "https://127.0.0.1",
                EnrollmentConfig::default(),
            )
            .await
            .unwrap();
            let driver = SimDriver::new(DriverId::Firecracker);
            let slave = Arc::new(ScriptedSlave::new());
            let manager = super::manager(&ctx, driver, slave);
            let managed_shutdown = Arc::new(ShutdownSignal::new());
            let enrolled_listener = bind_control_tls(
                "127.0.0.1:0".parse().unwrap(),
                managed_shutdown.clone(),
                TlsControl::managed(Arc::new(reopened)).unwrap(),
            )
            .unwrap();
            let endpoint = format!("https://{}", enrolled_listener.local_addr().unwrap());
            let done = start_bound(
                ctx.clone(),
                manager.clone(),
                enrolled_listener,
                None,
                super::client_limits(),
            )
            .unwrap();
            let client = SandboxRpcClient::with_authority(
                ctx.clone(),
                transport(old_client),
                super::client_limits(),
                &endpoint,
            );
            let managed_probe = client.probe_info().await;
            let managed_list = client.list().await;
            managed_shutdown.turn_on();
            done.await.unwrap();
            assert_eq!(managed_probe.unwrap().host_identity, Some(old_identity));
            assert!(managed_list.unwrap().is_empty());

            let shutdown = Arc::new(ShutdownSignal::new());
            let bound = bind_control(
                &ListenAddress::Tcp {
                    addr: "127.0.0.1:0".parse().unwrap(),
                },
                shutdown.clone(),
                &ServeConfig::default(),
            )
            .unwrap();
            let endpoint = format!("http://{}", bound.local_addr().unwrap());
            let done =
                start_bound(ctx.clone(), manager, bound, None, super::client_limits()).unwrap();
            let client = SandboxRpcClient::with_authority(
                ctx.clone(),
                Arc::new(H1Transport::new(HttpClientBuilder::new().build())),
                super::client_limits(),
                &endpoint,
            );
            let ordinary = client.probe_info().await;
            shutdown.turn_on();
            done.await.unwrap();
            assert_eq!(ordinary.unwrap().host_identity, Some(new_identity));
        });
    });
}

#[cfg(feature = "workload-delivery")]
async fn migrate_legacy_enrollment(
    ctx: &Ctx,
    state: &Path,
    registry: PathBuf,
    old_identity: &foundation_sandbox::host_client::HostIdentity,
    new_identity: &foundation_sandbox::host_client::HostIdentity,
) {
    use foundation_sandbox::native::storage::NativeDeploymentManager;
    use foundation_storage::DeploymentStore;

    // Preserve the old enrollment while modeling directories from before paired storage.
    std::fs::create_dir(state.join("sandbox-hosts")).unwrap();
    std::fs::copy(
        state.join("fixture-registry/sandbox-hosts/local.toml"),
        state.join("sandbox-hosts/local.toml"),
    )
    .unwrap();
    let cache = state.join("fixture-cache");
    std::fs::remove_file(state.join(".native-storage-state.toml")).unwrap();
    std::fs::remove_file(cache.join(".native-storage-cache.toml")).unwrap();
    ctx.store(SandboxHost::native(HostConfig {
        state_dir: state.to_path_buf(),
        registry_dir: registry,
        cache_dir: cache,
        ..HostConfig::default()
    }));
    let manager = NativeDeploymentManager::from_ctx(ctx).unwrap();
    let approval = manager.migration().await.unwrap().unwrap();
    assert_eq!(approval.identity(), new_identity);
    assert_eq!(approval.enrollment_identity(), Some(old_identity));
    manager.migrate(&approval).await.unwrap();
    let pair = manager.open().await.unwrap();
    ctx.store(pair.key().clone());
    ctx.store(pair);
}

#[test]
fn managed_enrollment_issues_and_checks_client_certificates() {
    let _serial = crate::control::support::serial();
    super::with_watchdog(|| {
        let ctx = super::ctx(83);
        ctx.store(SandboxHost::native(HostConfig::default()));
        ctx.store(
            foundation_sandbox::native::host::native_host_file_system()
                .expect("open fixture filesystem"),
        );
        let directory = StateDirectory(
            std::env::temp_dir().join(format!("ewe-enroll-{}", SandboxId::generate(&ctx))),
        );
        crate::pool::block_on(async {
            let initial = open(&ctx, &directory.0).await;
            let signed = EnrollmentServer::issue_invite_from_state(
                ctx.clone(),
                &directory.0,
                "https://127.0.0.1",
                EnrollmentConfig::default(),
                Duration::from_mins(10),
            )
            .await
            .expect("the host issues an invite while its trust store is open");
            let encoded = signed.encode();
            let invite = EnrollmentInvite::verify(&encoded, &ctx).expect("invitation checks");
            drop(initial);
            let server = Arc::new(open(&ctx, &directory.0).await);
            assert_eq!(server.identity(), &invite.identity);
            let shutdown = Arc::new(ShutdownSignal::new());
            let bound = bind_control_tls(
                std::net::SocketAddr::from(([0, 0, 0, 0], 0)),
                Arc::clone(&shutdown),
                TlsControl::managed(Arc::clone(&server)).expect("the certificate loads"),
            )
            .expect("the managed socket binds");
            let bound_addr = bound.local_addr().expect("the bound address");
            assert!(bound_addr.ip().is_unspecified());
            let endpoint = format!("https://127.0.0.1:{}", bound_addr.port());
            let driver = SimDriver::new(DriverId::Firecracker);
            let slave = Arc::new(ScriptedSlave::new());
            slave.with_shutdown_exit(driver.substrate());
            slave.with_exec_events(vec![
                ExecEventKind::Started { pid: 7 },
                ExecEventKind::Stdout {
                    data: b"enrolled-run\n".to_vec(),
                },
                ExecEventKind::Exit {
                    code: Some(0),
                    signal: None,
                },
            ]);
            let manager = super::manager(&ctx, driver, slave);
            let done = start_bound(ctx.clone(), manager, bound, None, super::client_limits())
                .expect("the server starts");
            let result = verify_enrollment(&ctx, &endpoint, invite).await;
            shutdown.turn_on();
            done.await.expect("the server stops");
            result.expect("managed enrollment and mutual authentication pass");
        });
    });
}

async fn verify_enrollment(
    ctx: &Ctx,
    endpoint: &str,
    invite: EnrollmentInvite,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let pinned = client_config_pinned(&invite.tls_fingerprint_sha256, ctx)?;
    let untrusted = SandboxRpcClient::with_authority(
        ctx.clone(),
        transport(SSLConnector::with_config(pinned.clone())),
        super::client_limits(),
        endpoint,
    );
    assert!(
        untrusted.list().await.is_err(),
        "no certificate denies protected list"
    );
    assert!(
        untrusted.create(spec()).await.is_err(),
        "no certificate denies streamed creation"
    );

    let enrollment = SandboxEnrollmentClient::new(
        transport(SSLConnector::with_config(pinned)),
        endpoint,
        ClientOptions::new().with_codec("json"),
    )?;
    let key = CaKey::generate(KeyAlgorithm::Ed25519, ctx)?;
    let csr = key.csr_pem("Mac fixture")?;
    let nonce = vec![7; 32];
    let request = || {
        Request::new(EnrollRequest {
            token: invite.secret.encode().to_string(),
            client_name: "Mac fixture".into(),
            csr_pem: csr.clone(),
            nonce: nonce.clone(),
        })
    };
    let response = enrollment
        .enroll(RpcCtx::background(), request())
        .await
        .map_err(|error| format!("enroll with the signed invitation: {error}"))?
        .msg;
    assert!(invite.secret.verifying_key().verify_enroll_proof(
        &invite.secret.id(),
        &nonce,
        &public_fingerprint(csr.as_bytes()),
        &response.client_id,
        &response.server_proof,
    )?);
    assert!(
        enrollment
            .enroll(RpcCtx::background(), request())
            .await
            .is_err(),
        "the invitation has one use"
    );
    let mutual = client_config_mutual(
        &response.ca_cert_pem,
        &response.client_cert_pem,
        &key.to_pem(),
        ctx,
    )?;
    let client = SandboxRpcClient::with_authority(
        ctx.clone(),
        transport(SSLConnector::with_config(mutual)),
        super::client_limits(),
        endpoint,
    );
    assert_eq!(
        client
            .probe_info()
            .await
            .map_err(|error| format!("probe with the enrolled certificate: {error}"))?
            .host_identity,
        Some(invite.identity)
    );
    assert!(client
        .list()
        .await
        .map_err(|error| format!("list before create: {error}"))?
        .is_empty());
    let sandbox = client
        .create(spec())
        .await
        .map_err(|error| format!("stream sandbox creation: {error}"))?;
    let output = sandbox
        .run(Command::new(["echo", "enrolled-run"]))
        .await
        .map_err(|error| format!("run in the enrolled sandbox: {error}"))?;
    assert_eq!(output.stdout, b"enrolled-run\n");
    assert_eq!(output.status.exit_code(), Some(0));
    sandbox
        .stop()
        .await
        .map_err(|error| format!("stop the enrolled sandbox: {error}"))?;
    assert!(client
        .list()
        .await
        .map_err(|error| format!("list after stop: {error}"))?
        .is_empty());

    Ok(())
}

#[test]
fn managed_invitation_rejects_expired_and_modified_values() {
    let _serial = crate::control::support::serial();
    let ctx = super::ctx(84);
    let domain = SecretDomain("ewe.sandbox.enroll");
    let key = SigningKey::generate_ed25519(&ctx, None).expect("signing key");
    let issuer = SecretIssuer::new(domain, key, ctx.clone(), Duration::from_mins(30));
    let settings = SecretRequest::enroll(Duration::from_mins(10))
        .with_subject(format!("{}.{}", "a".repeat(64), "b".repeat(64)))
        .with_max_uses(1);
    let mut expired = settings.clone().with_not_before(1);
    expired.audience = Some("https://127.0.0.1".into());
    let old = issuer.issue(&expired).expect("old invitation");
    assert!(EnrollmentInvite::verify(&old.encode(), &ctx).is_err());
    let mut settings = settings;
    settings.audience = expired.audience;
    let token = issuer.issue(&settings).expect("valid invitation").encode();
    assert!(EnrollmentInvite::verify(&token, &ctx).is_ok());
    let decoded = URL_SAFE_NO_PAD
        .decode(token.as_bytes())
        .expect("decode the invitation");
    let mut wire: serde_json::Value =
        serde_json::from_slice(&decoded).expect("parse the invitation");
    wire["subject"] = serde_json::Value::String(format!("{}.{}", "c".repeat(64), "b".repeat(64)));
    let changed =
        URL_SAFE_NO_PAD.encode(serde_json::to_vec(&wire).expect("encode a changed subject"));
    assert!(EnrollmentInvite::verify(&changed, &ctx).is_err());
}

#[test]
fn wildcard_enrollment_uses_a_single_reachable_address_or_explicit_endpoint() {
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

    let bind = SocketAddr::from(([0, 0, 0, 0], 7070));
    let lan = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 24));
    let private = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 24));
    let loopback = IpAddr::V4(Ipv4Addr::LOCALHOST);
    assert_eq!(
        advertised_https_origin(
            bind,
            None,
            [loopback, IpAddr::V6(Ipv6Addr::LOCALHOST), lan, lan]
        )
        .expect("one advertised address"),
        "https://192.168.1.24:7070"
    );
    assert!(advertised_https_origin(bind, None, [loopback]).is_err());
    assert!(advertised_https_origin(bind, None, [lan, private]).is_err());
    assert!(advertised_https_origin(bind, Some("https://0.0.0.0:7070"), []).is_err());
    assert_eq!(
        advertised_https_origin(bind, Some("https://sandbox.example:7443"), [lan, private])
            .expect("an explicit address disambiguates the certificate identity"),
        "https://sandbox.example:7443"
    );
}

#[cfg(feature = "workload-delivery")]
#[test]
fn activation_receipt_requires_the_same_certificate_after_reconnect() {
    use foundation_sandbox::native::workload_receive::NativeWorkloads;
    use foundation_sandbox::shared::limits::ArtifactLimits;

    let _serial = crate::control::support::serial();
    super::with_watchdog(|| {
        let ctx = super::ctx(85);
        ctx.store(foundation_sandbox::native::host::native_host_file_system().unwrap());
        let root = StateDirectory(
            std::env::temp_dir().join(format!("ewe-receipt-{}", SandboxId::generate(&ctx))),
        );
        std::fs::create_dir_all(&root.0).unwrap();
        let config = HostConfig {
            state_dir: root.0.clone(),
            ..HostConfig::default()
        };
        ctx.store(SandboxHost::native(config));
        crate::pool::block_on(async {
            let enrollment = Arc::new(open(&ctx, &root.0.join("auth")).await);
            let pair =
                foundation_sandbox::native::storage::NativeDeploymentStore::from_ctx(&ctx).unwrap();
            ctx.store(NativeWorkloads::new(
                pair.cache_files().clone(),
                ArtifactLimits::default(),
            ));
            let first = test_certificate(&ctx, &enrollment).await;
            let other = test_certificate(&ctx, &enrollment).await;
            let shutdown = Arc::new(ShutdownSignal::new());
            let bound = bind_control_tls(
                "127.0.0.1:0".parse().unwrap(),
                Arc::clone(&shutdown),
                TlsControl::managed(enrollment).unwrap(),
            )
            .unwrap();
            let endpoint = format!("https://{}", bound.local_addr().unwrap());
            let driver = SimDriver::new(DriverId::Firecracker);
            let slave = Arc::new(ScriptedSlave::new());
            slave.with_shutdown_exit(driver.substrate());
            let manager = super::manager(&ctx, driver, slave);
            let receipt_lifetime = Duration::from_secs(3);
            let server_limits = super::client_limits().with_upload_idle_timeout(receipt_lifetime);
            let done = start_bound(ctx.clone(), manager, bound, None, server_limits).unwrap();

            let connect = |connector: SSLConnector| {
                SandboxRpcClient::with_authority(
                    ctx.clone(),
                    transport(connector),
                    super::client_limits(),
                    &endpoint,
                )
            };
            let original = connect(first.clone());
            let receipt = original
                .workload_stage(crate::workload_receive::guest_upload(), None)
                .await
                .expect("the first certificate stages a workload");
            drop(original);

            verify_receipt_rejected(&connect(other), receipt.clone()).await;
            let reopened = connect(first);
            let result = receive_activation(&reopened, receipt.clone())
                .await
                .expect("a new connection with the original certificate activates");
            verify_receipt_rejected(&reopened, receipt).await;
            reopened.stop(result.id).await.unwrap();
            assert!(reopened.list().await.unwrap().is_empty());
            let expired = reopened
                .workload_stage(crate::workload_receive::guest_upload(), None)
                .await
                .expect("the host issues a fresh receipt");
            ctx.timer()
                .sleep_until(ctx.clone(), ctx.clock().now() + receipt_lifetime)
                .await;
            verify_receipt_rejected(&reopened, expired).await;
            drop(reopened);
            shutdown.turn_on();
            done.await.unwrap();
        });
    });
}

#[cfg(feature = "workload-delivery")]
async fn test_certificate(ctx: &Ctx, host: &EnrollmentServer) -> SSLConnector {
    let key = CaKey::generate(KeyAlgorithm::Ed25519, ctx).unwrap();
    let response = host
        .enroll(&EnrollRequest {
            token: host
                .issue_invite(Duration::from_mins(1))
                .unwrap()
                .encode()
                .to_string(),
            // The receipt must distinguish credentials with identical display names.
            client_name: "test client".to_owned(),
            csr_pem: key.csr_pem("test client").unwrap(),
            nonce: vec![19; 32],
        })
        .await
        .unwrap();
    SSLConnector::with_config(
        client_config_mutual(
            &response.ca_cert_pem,
            &response.client_cert_pem,
            &key.to_pem(),
            ctx,
        )
        .unwrap(),
    )
}

#[cfg(feature = "workload-delivery")]
async fn receive_activation(
    client: &SandboxRpcClient,
    receipt: foundation_sandbox::shared::guest_deploy::WorkloadReceipt,
) -> foundation_sandbox::shared::error::SandboxResult<
    foundation_sandbox::shared::guest_deploy::WorkloadResult,
> {
    use foundation_sandbox::shared::guest_deploy::WorkloadActivationEvent;
    use futures::StreamExt as _;

    let mut events = client.workload_activate(receipt, None).await?;
    while let Some(event) = events.next().await {
        if let WorkloadActivationEvent::Ready(result) = event? {
            return Ok(result);
        }
    }
    Err(foundation_sandbox::shared::error::SandboxError::StreamLost.into())
}

#[cfg(feature = "workload-delivery")]
async fn verify_receipt_rejected(
    client: &SandboxRpcClient,
    receipt: foundation_sandbox::shared::guest_deploy::WorkloadReceipt,
) {
    let error = receive_activation(client, receipt)
        .await
        .expect_err("the receipt must be refused");
    assert!(matches!(
        error.current_context(),
        foundation_sandbox::shared::error::SandboxError::Unauthorized
    ));
}

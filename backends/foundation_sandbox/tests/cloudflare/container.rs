//! The tests of the Cloudflare container control.

use std::sync::Arc;
use std::time::Duration;

use foundation_sandbox::shared::cloudflare::testing::{container_transport, slave_calls};
use foundation_sandbox::shared::cloudflare::transport::PortConnector;
use foundation_sandbox::shared::cloudflare::{CloudflareContainerControl, DoContainerClient};
use foundation_sandbox::shared::command::{Command, StdinMode};
use foundation_sandbox::shared::container::{
    ContainerControl, ContainerHandle, ContainerResources, ContainerSpec, PortRequest,
};
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::rpc::messages::ExecEventKind;
use foundation_sandbox::shared::spec::NetworkMode;

use super::support::{self, block_on, Harness};

fn connector(h: &Harness) -> Arc<dyn foundation_sandbox::shared::host::SlaveConnector> {
    Arc::new(PortConnector {
        container: h.container.clone(),
        config: Arc::clone(&h.host.config),
        do_slave: None,
    })
}

fn control(h: &Harness) -> Arc<CloudflareContainerControl> {
    Arc::new(CloudflareContainerControl::new(
        h.host.clone(),
        connector(h),
    ))
}

fn container_spec() -> ContainerSpec {
    ContainerSpec {
        image: "sandbox".to_string(),
        entrypoint: Vec::new(),
        env: vec![("A".to_string(), "B".to_string())],
        network: NetworkMode::None,
        resources: ContainerResources::default(),
        labels: Vec::new(),
    }
}

fn echo_script(h: &Harness) {
    h.scripted.with_exec_events(vec![
        ExecEventKind::Started { pid: 1 },
        ExecEventKind::Stdout {
            data: b"hi\n".to_vec(),
        },
        ExecEventKind::Exit {
            code: Some(0),
            signal: None,
        },
    ]);
}

#[test]
fn container_start_handle() {
    let h = Harness::new(40, true, false);
    let handle = block_on(control(&h).start(h.ctx.clone(), container_spec())).expect("start");
    let options = h.container.start_options().expect("started");
    assert_eq!(options.entrypoint, h.host.config.slave_entrypoint());
    assert!(!options.enable_internet);
    assert_eq!(options.env, vec![("A".to_string(), "B".to_string())]);
    assert_eq!(handle.id().as_str(), h.host.config.name);
    assert_eq!(
        h.storage
            .value(foundation_sandbox::shared::cloudflare::store::SANDBOX_KEY),
        None
    );
}

#[test]
fn container_exec_via_slave() {
    let h = Harness::new(41, true, false);
    echo_script(&h);
    let handle = block_on(control(&h).start(h.ctx.clone(), container_spec())).expect("start");
    let exec = block_on(handle.exec(Command::new(["echo", "hi"]))).expect("exec");
    let output = block_on(foundation_sandbox::shared::control::run_capture(
        exec,
        1024 * 1024,
    ))
    .expect("run");
    assert_eq!(output.stdout, b"hi\n");
    assert_eq!(output.status.exit_code(), Some(0));
}

#[test]
fn container_no_exec_without_slave() {
    let h = Harness::new(42, true, false);
    let mut spec = container_spec();
    spec.entrypoint = vec!["/bin/sh".to_string()];
    let handle = block_on(control(&h).start(h.ctx.clone(), spec)).expect("start");
    assert!(!handle.capabilities().exec);
    let error = super::support::error_of(
        block_on(handle.exec(Command::new(["echo", "hi"]))),
        "no exec",
    );
    assert!(matches!(
        error,
        SandboxError::UnsupportedCapability { capability } if capability == "exec"
    ));
}

#[test]
fn container_capabilities() {
    let h = Harness::new(43, true, false);
    let handle = block_on(control(&h).start(h.ctx.clone(), container_spec())).expect("start");
    let capabilities = handle.capabilities();
    assert!(capabilities.exec);
    assert!(capabilities.port_fetch);
    assert!(capabilities.signal);
    assert!(!capabilities.logs);
}

#[test]
fn container_destroy_idempotent() {
    let h = Harness::new(44, true, false);
    let handle = block_on(control(&h).start(h.ctx.clone(), container_spec())).expect("start");
    block_on(handle.destroy()).expect("first destroy");
    block_on(handle.destroy()).expect("the second destroy succeeds");
    assert!(!h.container.is_running());
    let error = super::support::error_of(
        block_on(handle.fetch(
            8080,
            PortRequest {
                method: "GET".to_string(),
                path: "/".to_string(),
                headers: Vec::new(),
                body: Vec::new(),
            },
        )),
        "a destroyed container is gone",
    );
    assert!(matches!(error, SandboxError::NotFound { .. }));
    assert_eq!(
        handle.info().status,
        foundation_sandbox::shared::container::ContainerStatus::Stopped
    );
}

#[test]
fn container_fetch_streams() {
    let h = Harness::new(45, true, false);
    let chunks = 10;
    let body: foundation_sandbox::shared::BoxByteStream = Box::pin(futures::stream::iter(
        (0..chunks).map(|_| Ok(vec![7_u8; 1024 * 1024])),
    ));
    h.container
        .set_raw_response(foundation_sandbox::shared::cloudflare::PortResponse {
            status: 200,
            headers: vec![("x-test".to_string(), "1".to_string())],
            body,
        });
    let handle = block_on(control(&h).start(h.ctx.clone(), container_spec())).expect("start");
    let response = block_on(handle.fetch(
        8080,
        PortRequest {
            method: "GET".to_string(),
            path: "/large".to_string(),
            headers: Vec::new(),
            body: Vec::new(),
        },
    ))
    .expect("fetch");
    assert_eq!(response.status, 200);
    let mut seen_chunks = 0;
    let mut total = 0;
    let mut stream = response.body;
    while let Some(item) = block_on(futures::StreamExt::next(&mut stream)) {
        let bytes = item.expect("a chunk");
        seen_chunks += 1;
        total += bytes.len();
    }
    assert_eq!(total, chunks * 1024 * 1024);
    assert_eq!(seen_chunks, chunks);
}

#[test]
fn container_remote_roundtrip() {
    let h = Harness::new(46, true, false);
    echo_script(&h);
    let control = control(&h);
    let handle = block_on(control.start(h.ctx.clone(), container_spec())).expect("start");
    let calls = slave_calls(&h.ctx, &h.host, &support::limits()).expect("slave calls");
    let transport = container_transport(
        h.ctx.clone(),
        control.clone() as Arc<dyn ContainerControl>,
        support::limits(),
        calls,
        h.id(),
    );
    let client = DoContainerClient::new(h.ctx.clone(), transport, support::limits())
        .with_info(handle.info());
    let remote = ContainerHandle::new(handle.id().clone(), Arc::new(client));
    let exec = block_on(remote.exec(Command::new(["echo", "hi"]))).expect("exec");
    let output = block_on(foundation_sandbox::shared::control::run_capture(
        exec,
        1024 * 1024,
    ))
    .expect("run");
    assert_eq!(output.stdout, b"hi\n");
    assert_eq!(output.status.exit_code(), Some(0));
}

#[test]
fn container_remote_exec_input() {
    let h = Harness::new(70, true, false);
    h.scripted.with_gated_exec(
        vec![
            ExecEventKind::Started { pid: 1 },
            ExecEventKind::Stdout {
                data: b"first".to_vec(),
            },
        ],
        ExecEventKind::Exit {
            code: Some(0),
            signal: None,
        },
    );
    let control = control(&h);
    let handle = block_on(control.start(h.ctx.clone(), container_spec())).expect("start");
    let calls = slave_calls(&h.ctx, &h.host, &support::limits()).expect("slave calls");
    let transport = container_transport(
        h.ctx.clone(),
        control as Arc<dyn ContainerControl>,
        support::limits(),
        calls,
        h.id(),
    );
    let client = DoContainerClient::new(h.ctx.clone(), transport, support::limits())
        .with_info(handle.info());
    let remote = ContainerHandle::new(handle.id().clone(), Arc::new(client));
    let mut command = Command::new(["cat"]);
    command.stdin = StdinMode::Piped;
    let mut exec = block_on(remote.exec(command)).expect("exec");
    let mut stdin = exec.stdin().expect("the command reads input");
    block_on(stdin.write(b"hello")).expect("write the input");
    assert!(
        h.scripted
            .applied_input()
            .iter()
            .any(|input| input.data == b"hello"),
        "{:?}",
        h.scripted.applied_input()
    );
}

#[test]
fn container_remote_exec_signal() {
    let h = Harness::new(71, true, false);
    h.scripted.with_gated_exec(
        vec![
            ExecEventKind::Started { pid: 1 },
            ExecEventKind::Stdout {
                data: b"first".to_vec(),
            },
        ],
        ExecEventKind::Exit {
            code: Some(0),
            signal: None,
        },
    );
    let control = control(&h);
    let handle = block_on(control.start(h.ctx.clone(), container_spec())).expect("start");
    let calls = slave_calls(&h.ctx, &h.host, &support::limits()).expect("slave calls");
    let transport = container_transport(
        h.ctx.clone(),
        control as Arc<dyn ContainerControl>,
        support::limits(),
        calls,
        h.id(),
    );
    let client = DoContainerClient::new(h.ctx.clone(), transport, support::limits())
        .with_info(handle.info());
    let remote = ContainerHandle::new(handle.id().clone(), Arc::new(client));
    let exec = block_on(remote.exec(Command::new(["cat"]))).expect("exec");
    block_on(exec.signal(9)).expect("signal");
    assert_eq!(h.scripted.signals(), vec![9]);
}

#[test]
fn container_wait_deadline() {
    let h = Harness::new(47, true, false);
    let control = control(&h);
    let handle = block_on(control.start(h.ctx.clone(), container_spec())).expect("start");
    let calls = slave_calls(&h.ctx, &h.host, &support::limits()).expect("slave calls");
    let transport = container_transport(
        h.ctx.clone(),
        control as Arc<dyn ContainerControl>,
        support::limits(),
        calls,
        h.id(),
    );
    let client = DoContainerClient::new(h.ctx.clone(), transport, support::limits())
        .with_info(handle.info())
        .with_wait_timeout(Some(Duration::from_millis(100)));
    let remote = ContainerHandle::new(handle.id().clone(), Arc::new(client));
    let error = block_on(remote.wait()).expect_err("the wait has a deadline");
    assert!(matches!(
        error.current_context(),
        SandboxError::Rpc { code, .. } if code == "deadline_exceeded"
    ));
}

/// See [the operator guide](../../docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md).
#[test]
fn pinned_classes_start_and_reply_independently() {
    use foundation_sandbox::shared::cloudflare::CloudflareContainerClasses;
    use sha2::{Digest, Sha256};

    let fixture = |seed, name: &str, pin: &str, reply: &'static [u8]| {
        let mut h = Harness::new(seed, true, false);
        let image = format!("registry.example/sandbox@sha256:{pin}");
        h.host.config = Arc::new(support::config().with_name(name).with_image_name(image));
        h.container
            .set_raw_response(foundation_sandbox::shared::cloudflare::PortResponse {
                status: 200,
                headers: Vec::new(),
                body: Box::pin(futures::stream::once(async move { Ok(reply.to_vec()) })),
            });
        h
    };
    let alpine = fixture(
        90,
        "alpine",
        "ae610dfe01ddc44be5eabafbb8a1e50953766e5358e9893ba2e09ed4dfd5d46b",
        b"reply-alpine",
    );
    let product = fixture(
        91,
        "product",
        "9985c833890eae26bb4db22184d2a86df25eb8b432097f1c7fa08ab20e385b07",
        b"reply-product",
    );
    let ctx = alpine.ctx.clone();
    let classes = CloudflareContainerClasses::new(vec![control(&alpine), control(&product)])
        .expect("classes");
    assert!(matches!(
        support::error_of(
            block_on(classes.start(ctx.clone(), container_spec())),
            "unknown image"
        ),
        SandboxError::UnsupportedRootFs
    ));
    assert_eq!(alpine.container.start_attempts(), 0);
    assert_eq!(product.container.start_attempts(), 0);
    for (h, manifest, reply) in [
        (
            &product,
            include_bytes!("fixtures/product.json").as_slice(),
            "reply-product",
        ),
        (
            &alpine,
            include_bytes!("fixtures/alpine.json").as_slice(),
            "reply-alpine",
        ),
    ] {
        let mut spec = container_spec();
        spec.image.clone_from(&h.host.config.image_name);
        let handle = block_on(classes.start(ctx.clone(), spec)).expect("start class");
        let found = block_on(classes.get(ctx.clone(), handle.id()))
            .expect("lookup")
            .expect("running");
        let mut response = block_on(found.fetch(
            8080,
            PortRequest {
                method: "GET".into(),
                path: "/".into(),
                headers: Vec::new(),
                body: Vec::new(),
            },
        ))
        .expect("fetch");
        assert_eq!(response.status, 200);
        let bytes = block_on(futures::StreamExt::next(&mut response.body))
            .expect("body")
            .expect("chunk");
        assert_eq!(bytes, reply.as_bytes());
        assert_eq!(
            found.info().image,
            format!(
                "registry.example/sandbox@sha256:{:x}",
                Sha256::digest(manifest)
            )
        );
    }
    assert_eq!(alpine.container.start_count(), 1);
    assert_eq!(product.container.start_count(), 1);
    let running = block_on(classes.list(ctx)).expect("list");
    assert_eq!(running.len(), 2);
    assert_ne!(running[0].image, running[1].image);
}

#[test]
fn reject_ambiguous_or_unpinned_classes() {
    use foundation_sandbox::shared::cloudflare::CloudflareContainerClasses;
    let mut alpine = Harness::new(93, true, false);
    alpine.host.config = Arc::new(
        support::config()
            .with_name("alpine")
            .with_image_name(format!("example.org/alpine@sha256:{}", "a".repeat(64))),
    );
    let mut product = Harness::new(94, true, false);
    product.host.config = Arc::new(
        support::config()
            .with_name("product")
            .with_image_name(format!("example.org/product@sha256:{}", "b".repeat(64))),
    );
    let mut duplicate = Harness::new(92, true, false);
    assert!(CloudflareContainerClasses::new(vec![control(&duplicate)]).is_err());
    duplicate.host.config = Arc::new(
        support::config()
            .with_name("third")
            .with_image_name(alpine.host.config.image_name.clone()),
    );
    assert!(CloudflareContainerClasses::new(vec![control(&alpine), control(&duplicate)]).is_err());
    duplicate.host.config = Arc::new(
        support::config()
            .with_name("product")
            .with_image_name(alpine.host.config.image_name.clone()),
    );
    assert!(CloudflareContainerClasses::new(vec![control(&product), control(&duplicate)]).is_err());
    assert_eq!(duplicate.container.start_attempts(), 0);
}

/// See [the terminal guide](../../docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#interactive-terminals).
#[test]
fn terminal_stream_and_disconnect_policy() {
    use foundation_sandbox::shared::cloudflare::terminal::{
        DisconnectPolicy, TerminalProvider, TerminalSession, TerminalSize,
    };
    use foundation_sandbox::shared::command::ExecEvent;
    use foundation_sandbox::shared::error::SandboxResult;
    use foundation_sandbox::shared::handles::{ExecEvents, ExecHandle, ExecStdin};
    use foundation_sandbox::shared::ids::ExecId;
    use foundation_sandbox::shared::BoxFuture;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Provider {
        sizes: Mutex<Vec<TerminalSize>>,
        stopped: Mutex<Vec<ExecId>>,
        detached: Mutex<Vec<(ExecHandle, ExecStdin, ExecEvents)>>,
    }
    impl TerminalProvider for Provider {
        fn open(
            &self,
            container: ContainerHandle,
            command: Command,
            size: TerminalSize,
        ) -> BoxFuture<'_, SandboxResult<ExecHandle>> {
            self.sizes.lock().unwrap().push(size);
            Box::pin(async move { container.exec(command).await })
        }
        fn resize(&self, _: ExecId, size: TerminalSize) -> BoxFuture<'_, SandboxResult<()>> {
            self.sizes.lock().unwrap().push(size);
            Box::pin(async { Ok(()) })
        }
        fn terminate(&self, id: &ExecId) {
            self.stopped.lock().unwrap().push(id.clone());
        }
        fn detach(&self, process: ExecHandle, input: ExecStdin, events: ExecEvents) {
            self.detached.lock().unwrap().push((process, input, events));
        }
    }
    let h = Harness::new(95, true, false);
    let handle = block_on(control(&h).start(h.ctx.clone(), container_spec())).expect("start");
    let size = TerminalSize {
        rows: 24.try_into().unwrap(),
        columns: 80.try_into().unwrap(),
    };
    let wider = TerminalSize {
        columns: 120.try_into().unwrap(),
        ..size
    };
    let provider = Arc::new(Provider::default());
    let open = |backend: Option<Arc<dyn TerminalProvider>>, policy| {
        block_on(TerminalSession::open(
            handle.clone(),
            backend,
            Command::new(["cat"]),
            size,
            policy,
        ))
    };
    assert!(
        matches!(support::error_of(open(None,DisconnectPolicy::Terminate),"unsupported"),SandboxError::UnsupportedCapability{capability} if capability=="pty")
    );
    echo_script(&h);
    let mut terminal = open(Some(provider.clone()), DisconnectPolicy::Terminate).expect("terminal");
    block_on(terminal.write(b"hi\n")).expect("write");
    assert!(h
        .scripted
        .applied_input()
        .iter()
        .any(|input| input.data == b"hi\n"));
    block_on(terminal.resize(wider)).expect("resize");
    assert_eq!(*provider.sizes.lock().unwrap(), [size, wider]);
    assert_eq!(
        block_on(terminal.next_event()).unwrap(),
        Some(ExecEvent::Stdout(b"hi\n".to_vec()))
    );
    assert!(
        matches!(block_on(terminal.next_event()).unwrap(),Some(ExecEvent::Exit(status)) if status.exit_code()==Some(0))
    );
    assert!(block_on(terminal.write(b"late")).is_err());
    drop(terminal);
    assert!(provider.stopped.lock().unwrap().is_empty());
    for policy in [DisconnectPolicy::Terminate, DisconnectPolicy::Continue] {
        h.scripted.with_gated_exec(
            vec![ExecEventKind::Started { pid: 2 }],
            ExecEventKind::Exit {
                code: None,
                signal: Some(9),
            },
        );
        drop(open(Some(provider.clone()), policy).expect("session"));
    }
    assert_eq!(provider.stopped.lock().unwrap().len(), 1);
    assert_eq!(provider.detached.lock().unwrap().len(), 1);
}

/// See [the private service guide](../../docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#private-services).
#[test]
fn private_service_checks_saved_owner_before_fetch() {
    use foundation_sandbox::host_client::HostIdentity;
    use foundation_sandbox::shared::cloudflare::workload::{
        CloudflareWorkloadLimits, WorkloadOwner, WorkloadSlot,
    };
    use futures::StreamExt;

    let h = Harness::new(96, true, false);
    let plane = support::planner(&h, Some(h.id()));
    let slot = WorkloadSlot::new(
        h.storage.clone(),
        h.alarm.clone(),
        CloudflareWorkloadLimits::default(),
    );
    let owner = WorkloadOwner::from_access(HostIdentity::new([1; 32]), "issuer", "owner");
    let other = WorkloadOwner::from_access(HostIdentity::new([1; 32]), "issuer", "other");
    let request = || PortRequest {
        method: "GET".into(),
        path: "/version".into(),
        headers: Vec::new(),
        body: Vec::new(),
    };
    block_on(async {
        plane.restore().await;
        plane
            .sandboxes()
            .create(support::spec())
            .await
            .expect("sandbox");
        let before = h.container.fetches();
        let denied = |result| {
            assert!(matches!(
                support::error_of(result, "denied"),
                SandboxError::Unauthorized
            ));
        };
        denied(plane.fetch_private_service(Some(&owner), request()).await);
        slot.bind_owner(&owner).await.expect("save owner");
        slot.write_service_port(Some(h.host.config.slave_port))
            .await
            .expect("reserved port");
        denied(plane.fetch_private_service(Some(&owner), request()).await);
        slot.write_service_port(Some(8080))
            .await
            .expect("save port");
        for caller in [None, Some(&other)] {
            denied(plane.fetch_private_service(caller, request()).await);
        }
        assert_eq!(h.container.fetches(), before);
        h.container
            .set_raw_response(foundation_sandbox::shared::cloudflare::PortResponse {
                status: 200,
                headers: Vec::new(),
                body: Box::pin(futures::stream::once(async {
                    Ok(b"private-service".to_vec())
                })),
            });
        let mut response = plane
            .fetch_private_service(Some(&owner), request())
            .await
            .expect("owner");
        assert_eq!(response.status, 200);
        assert_eq!(
            response.body.next().await.unwrap().unwrap(),
            b"private-service"
        );
        assert!(response.body.next().await.is_none());
        assert_eq!(h.container.fetches().last(), Some(&8080));
    });
}

#[cfg(all(unix, feature = "artifacts"))]
/// See [the snapshot guide](../../docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#filesystem-snapshots).
#[test]
fn filesystem_snapshot_preserves_ownership_permissions_and_contents() {
    directory_roundtrip(false);
}

#[cfg(all(unix, feature = "artifacts"))]
/// See [the backup guide](../../docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#bucket-backups).
#[test]
fn bucket_backup_restores_only_for_its_owner() {
    directory_roundtrip(true);
}

#[cfg(all(unix, feature = "artifacts"))]
fn directory_roundtrip(use_bucket: bool) {
    use foundation_sandbox::native::unpack::UnpackLimits;
    use foundation_sandbox::shared::cloudflare::snapshot::{
        export_snapshot, restore_snapshot, SnapshotKind,
    };
    use foundation_sandbox::shared::control::testing::SlaveCall;
    use foundation_sandbox::shared::unpack::UnpackOptions;
    use std::os::unix::fs::MetadataExt;
    let source = Harness::new(97, true, false);
    let mut target = Harness::new(98, true, false);
    target.host.config = Arc::new(support::config().with_name("def456def456"));
    let from = support::planner(&source, Some(source.id()));
    let to = support::planner(&target, Some(target.id()));
    let original = block_on(from.sandboxes().create(support::spec())).expect("source");
    let fresh = block_on(to.sandboxes().create(support::spec())).expect("target");
    assert_ne!(original.id(), fresh.id());
    assert!(
        matches!(support::error_of(block_on(export_snapshot(&original,"/data",SnapshotKind::Runtime)),"runtime"),SandboxError::UnsupportedCapability{capability} if capability=="runtime_snapshot")
    );
    let mut header = tar::Header::new_ustar();
    let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).expect("worktree directory");
    let metadata = root.path().metadata().unwrap();
    header.set_uid(metadata.uid().into());
    header.set_gid(metadata.gid().into());
    header.set_mode(0o640);
    header.set_size(5);
    let mut writer = tar::Builder::new(Vec::new());
    writer
        .append_data(&mut header, "report.txt", &b"hello"[..])
        .unwrap();
    let archive = writer.into_inner().unwrap();
    source.scripted.with_exec_events(vec![
        ExecEventKind::Started { pid: 1 },
        ExecEventKind::Stdout {
            data: archive[..300].to_vec(),
        },
        ExecEventKind::Stdout {
            data: archive[300..].to_vec(),
        },
        ExecEventKind::Exit {
            code: Some(0),
            signal: None,
        },
    ]);
    if use_bucket {
        check_bucket(&source, &original, &fresh);
    } else {
        let stream = block_on(export_snapshot(
            &original,
            "/data",
            SnapshotKind::Filesystem,
        ))
        .expect("export");
        block_on(restore_snapshot(&fresh, "/restored", stream)).expect("restore");
    }
    let bytes: Vec<_> = target
        .scripted
        .calls()
        .into_iter()
        .filter_map(|call| match call {
            SlaveCall::UnpackChunk { data, .. } => Some(data),
            _ => None,
        })
        .flatten()
        .collect();
    assert_eq!(bytes, archive);
    foundation_sandbox::native::unpack::unpack(
        bytes.as_slice(),
        root.path(),
        &UnpackOptions::default(),
        &UnpackLimits::default(),
    )
    .expect("apply with the guest unpacker");
    let restored = root.path().join("report.txt");
    let actual = restored.metadata().unwrap();
    assert_eq!(actual.uid(), metadata.uid());
    assert_eq!(actual.gid(), metadata.gid());
    assert_eq!(actual.mode() & 0o777, 0o640);
    assert_eq!(std::fs::read(restored).unwrap(), b"hello");
}

/// See [the outbound guide](../../docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#outbound-destinations).
#[test]
fn outbound_checks_each_destination_before_transport() {
    use foundation_sandbox::shared::cloudflare::outbound::{OutboundPolicy, OutboundTransport};
    use foundation_sandbox::shared::container::PortResponse;
    use foundation_sandbox::shared::{error::SandboxResult, BoxFuture};
    use std::sync::Mutex;
    struct Transport(Mutex<Vec<String>>);
    impl OutboundTransport for Transport {
        fn get_once(&self, url: url::Url) -> BoxFuture<'_, SandboxResult<PortResponse>> {
            self.0.lock().unwrap().push(url.to_string());
            Box::pin(async move {
                let (status, headers) = match url.path() {
                    "/redirect" => (
                        302,
                        vec![("Location".into(), "//other.example/path".into())],
                    ),
                    "/local" => (307, vec![("location".into(), "/ok".into())]),
                    _ => (200, Vec::new()),
                };
                Ok(PortResponse {
                    status,
                    headers,
                    body: Box::pin(futures::stream::empty()),
                })
            })
        }
    }
    let transport = Transport(Mutex::new(Vec::new()));
    let policy = OutboundPolicy::new(&["https://approved.example"])
        .unwrap()
        .with_redirects(1);
    assert_eq!(
        block_on(policy.get(&transport, "https://approved.example/local"))
            .unwrap()
            .status,
        200
    );
    for address in [
        "https://other.example/path",
        "https://approved.example:444/path",
        "https://approved.example@other.example/",
        "https://approved.example/redirect",
    ] {
        assert!(matches!(
            support::error_of(block_on(policy.get(&transport, address)), "blocked"),
            SandboxError::Unauthorized
        ));
    }
    assert_eq!(
        *transport.0.lock().unwrap(),
        [
            "https://approved.example/local",
            "https://approved.example/ok",
            "https://approved.example/redirect"
        ]
    );
    let mut h = Harness::new(99, true, false);
    h.host.config = Arc::new(support::config().with_outbound(policy));
    let mut spec = container_spec();
    spec.network = NetworkMode::Host;
    assert!(
        matches!(support::error_of(block_on(control(&h).start(h.ctx.clone(),spec)),"no interception"),SandboxError::UnsupportedCapability{capability} if capability=="outbound_allow_list")
    );
    assert_eq!(h.container.start_attempts(), 0);
}

#[cfg(all(unix, feature = "artifacts"))]
fn check_bucket(
    h: &Harness,
    source: &foundation_sandbox::shared::control::SandboxHandle,
    target: &foundation_sandbox::shared::control::SandboxHandle,
) {
    use foundation_sandbox::host_client::HostIdentity;
    use foundation_sandbox::shared::cloudflare::backup::{BackupBucket, DirectoryBackup};
    use foundation_sandbox::shared::cloudflare::workload::WorkloadOwner;
    use foundation_sandbox::shared::{error::SandboxResult, BoxByteStream, BoxFuture};
    use std::collections::BTreeMap;
    use std::sync::Mutex;
    #[derive(Default)]
    struct Bucket(Mutex<BTreeMap<String, Vec<u8>>>);
    impl BackupBucket for Bucket {
        fn create(&self, key: String, chunk: Vec<u8>) -> BoxFuture<'_, SandboxResult<()>> {
            Box::pin(async move {
                let mut objects = self.0.lock().unwrap();
                assert!(!objects.contains_key(&key));
                objects.insert(key, chunk);
                Ok(())
            })
        }
        fn read(&self, key: String) -> BoxFuture<'_, SandboxResult<BoxByteStream>> {
            Box::pin(async move {
                let bytes = self.0.lock().unwrap()[&key].clone();
                let stream: BoxByteStream =
                    Box::pin(futures::stream::once(async move { Ok(bytes) }));
                Ok(stream)
            })
        }
        fn remove(&self, key: String) -> BoxFuture<'_, SandboxResult<()>> {
            Box::pin(async move {
                self.0.lock().unwrap().remove(&key);
                Ok(())
            })
        }
    }
    let bucket = Arc::new(Bucket::default());
    let owner = WorkloadOwner::from_access(HostIdentity::new([1; 32]), "issuer", "first");
    let other = WorkloadOwner::from_access(HostIdentity::new([1; 32]), "issuer", "other");
    block_on(async {
        assert!(matches!(
            support::error_of(
                DirectoryBackup::save(&h.ctx, None, &owner, source, "/data").await,
                "missing binding"
            ),
            SandboxError::UnsupportedCapability { .. }
        ));
        let receipt = DirectoryBackup::save(&h.ctx, Some(bucket.clone()), &owner, source, "/data")
            .await
            .expect("save");
        assert_eq!(bucket.0.lock().unwrap().len(), 2);
        let saved = serde_json::to_vec(receipt.record()).unwrap();
        drop(receipt);
        let receipt =
            DirectoryBackup::reopen(bucket.clone(), serde_json::from_slice(&saved).unwrap());
        assert!(matches!(
            support::error_of(
                receipt.restore(&other, target, "/restored").await,
                "other owner"
            ),
            SandboxError::Unauthorized
        ));
        assert!(matches!(
            support::error_of(receipt.remove(&other).await, "other owner"),
            SandboxError::Unauthorized
        ));
        receipt
            .restore(&owner, target, "/restored")
            .await
            .expect("restore");
        bucket.0.lock().unwrap().values_mut().next().unwrap()[0] ^= 1;
        assert!(matches!(
            support::error_of(receipt.restore(&owner, target, "/damaged").await, "digest"),
            SandboxError::Io { .. }
        ));
        receipt.remove(&owner).await.expect("remove own backup");
        assert!(bucket.0.lock().unwrap().is_empty());
    });
}

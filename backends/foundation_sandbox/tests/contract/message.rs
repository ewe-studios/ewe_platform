//! I1, I2 and I3: messages survive JSON and bytes use base64.
//! Only workload transfer procedures stream requests.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use foundation_connectrpc::Router;
use foundation_sandbox::shared::command::{Command, ExecEvent, ExecOutput, ExitStatus, StdinMode};
use foundation_sandbox::shared::control::{ExitReport, SandboxInfo, SandboxState};
use foundation_sandbox::shared::driver::{Capabilities, CreateProgress, HostCheck, HostReport};
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::ids::DriverId;
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::rpc::messages::{
    CreateEvent, CreateRequest, Empty, ExecEventKind, ExecEventMsg, ExecInputRequest,
    ExecInputResponse, ExecRequest, ExecSignalRequest, FileChunk, FileReadRequest,
    FileWriteAbortRequest, FileWriteBeginRequest, FileWriteBeginResponse, FileWriteChunkRequest,
    FileWriteChunkResponse, FileWriteCommitRequest, FileWriteCommitResponse, InfoRequest,
    ListResponse, PrepareRequest, PrepareResponse, ProbeResponse, SandboxRef, Scoped,
    ShutdownRequest, SlaveInfo, SlaveLimits,
};
use foundation_sandbox::shared::rpc::{
    register_sandbox_service, register_slave_service, UnimplementedSandboxServiceHandler,
    UnimplementedSlaveServiceHandler,
};
use foundation_sandbox::shared::spec::{
    FsType, GuestArch, GuestMount, HostMount, ImageRef, KernelSource, NetworkMode, RootFs,
    RootMode, RootSetup, RootSource, SandboxSpec,
};
use proptest::prelude::*;
use serde::de::DeserializeOwned;
use serde::Serialize;

use super::common;

/// Issue #1031: the exact wire path of a create.
///
/// The client encodes `CreateRequest`, the server decodes it, and `validate`
/// runs on the result. This proves what the crate sends and what it accepts.
#[test]
fn create_request_workdir_survives_the_json_hop() {
    let spec = SandboxSpec::new(RootFs::ContainerImage("sandbox".to_string()));
    let request = CreateRequest { spec };

    let json = serde_json::to_string(&request).expect("encode to JSON");
    assert!(
        json.contains("\"workdir\":\"/workspace\""),
        "the wire JSON carries /workspace: {json}"
    );
    let decoded: CreateRequest = serde_json::from_str(&json).expect("decode from JSON");
    assert_eq!(decoded.spec.workdir, "/workspace");
    decoded
        .spec
        .validate(&capabilities())
        .expect("the decoded spec validates");

    // A body with no `workdir` gets the serde default.
    let mut value = serde_json::to_value(&request).expect("to value");
    value["spec"]
        .as_object_mut()
        .expect("the spec is an object")
        .remove("workdir");
    let decoded: CreateRequest = serde_json::from_value(value).expect("decode without workdir");
    assert_eq!(decoded.spec.workdir, "/workspace");
    decoded
        .spec
        .validate(&capabilities())
        .expect("the default validates");

    // An empty workdir means the default too.
    let mut value = serde_json::to_value(&request).expect("to value");
    value["spec"]["workdir"] = serde_json::Value::String(String::new());
    let decoded: CreateRequest = serde_json::from_value(value).expect("decode empty workdir");
    assert_eq!(decoded.spec.effective_workdir(), "/workspace");
    decoded
        .spec
        .validate(&capabilities())
        .expect("an empty workdir validates");

    // A relative value is refused, and the reason names the value.
    let mut value = serde_json::to_value(&request).expect("to value");
    value["spec"]["workdir"] = serde_json::Value::String("workspace".to_string());
    let decoded: CreateRequest = serde_json::from_value(value).expect("decode relative workdir");
    let error = decoded
        .spec
        .validate(&capabilities())
        .expect_err("a relative workdir fails");
    match error.current_context() {
        SandboxError::InvalidSpec { field, reason } => {
            assert_eq!(field, "workdir");
            assert!(
                reason.contains("workspace"),
                "the reason names the value: {reason}"
            );
        }
        other => panic!("expected InvalidSpec, got {other:?}"),
    }
}

/// Encodes and decodes one value, and checks that nothing changed.
fn roundtrip<T>(value: &T)
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let json = serde_json::to_string(value).expect("encode to JSON");
    let decoded: T = serde_json::from_str(&json).expect("decode from JSON");
    assert_eq!(&decoded, value);
}

/// The capabilities of a host that can do everything.
fn capabilities() -> Capabilities {
    Capabilities {
        rootfs_directory: true,
        rootfs_ext4: true,
        rootfs_squashfs: true,
        rootfs_container_image: true,
        root_modes: vec![RootMode::Overlay, RootMode::ReadOnly],
        host_mounts: true,
        network_none: true,
        network_host: true,
        max_vcpus: 8,
    }
}

/// A host report for the error and probe messages.
fn host_report() -> HostReport {
    HostReport {
        driver: DriverId::Firecracker,
        usable: true,
        checks: vec![HostCheck {
            name: "kvm".to_string(),
            ok: true,
            message: "available".to_string(),
        }],
        capabilities: capabilities(),
    }
}

/// Builds every message and domain type, then round-trips each one.
#[allow(
    clippy::too_many_lines,
    reason = "one place holds one value of every message type"
)]
fn check_all_messages(text: &str, number: u64, data: &[u8]) {
    let byte_data = data.to_vec();

    // Small domain types.
    roundtrip(&Empty {});
    roundtrip(&InfoRequest {});
    roundtrip(&SandboxLimits::default());
    roundtrip(&capabilities());
    roundtrip(&host_report());
    roundtrip(&SandboxState::Ready);
    roundtrip(&ExitReport {
        substrate_exit_code: Some(0),
        killed: false,
    });
    roundtrip(&ExitReport::default());
    roundtrip(&DriverId::CloudflareContainer);
    roundtrip(&DriverId::CloudflareDo);
    roundtrip(&RootMode::ReadOnly);
    roundtrip(&RootFs::HostDefault);
    roundtrip(&NetworkMode::Host);
    roundtrip(&FsType::Squashfs);
    roundtrip(&GuestArch::Aarch64);
    roundtrip(&GuestArch::X86_64);
    roundtrip(&ImageRef::Tag(text.to_string()));
    roundtrip(&ImageRef::Key(text.to_string()));
    roundtrip(&KernelSource::Default);
    roundtrip(&KernelSource::Path(PathBuf::from(text)));
    roundtrip(&HostMount {
        host_path: PathBuf::from(text),
        guest_path: "/mnt/data".to_string(),
        read_only: true,
    });
    roundtrip(&RootSource::BlockDevice {
        device: text.to_string(),
        fstype: FsType::Ext4,
    });
    roundtrip(&RootSource::VirtioFs {
        tag: text.to_string(),
    });
    roundtrip(&RootSource::Plain);
    roundtrip(&RootSetup {
        source: RootSource::Plain,
        mode: RootMode::Overlay,
    });
    roundtrip(&GuestMount {
        tag: text.to_string(),
        guest_path: "/mnt/x".to_string(),
        read_only: false,
    });
    roundtrip(&RootFs::Directory(PathBuf::from(text)));
    roundtrip(&RootFs::Ext4Image(PathBuf::from(text)));
    roundtrip(&RootFs::SquashfsImage(PathBuf::from(text)));
    roundtrip(&RootFs::ContainerImage(text.to_string()));
    roundtrip(&RootFs::Image(ImageRef::Tag(text.to_string())));
    roundtrip(&SandboxSpec::new(RootFs::Directory(PathBuf::from(text))));

    // Command types.
    roundtrip(&Command::new(["echo", "hello"]));
    roundtrip(&Command {
        argv: vec![text.to_string()],
        env: vec![("K".to_string(), text.to_string())],
        cwd: Some("/workspace".to_string()),
        stdin: StdinMode::Piped,
        timeout: Some(Duration::from_millis(250)),
        user: None,
    });
    roundtrip(&Command {
        argv: vec!["cat".to_string()],
        env: Vec::new(),
        cwd: None,
        stdin: StdinMode::Bytes(byte_data.clone()),
        timeout: None,
        user: None,
    });
    roundtrip(&StdinMode::Null);
    roundtrip(&ExitStatus::code(0));
    roundtrip(&ExitStatus::signal(9));
    roundtrip(&ExecEvent::Stdout(byte_data.clone()));
    roundtrip(&ExecEvent::Stderr(byte_data.clone()));
    roundtrip(&ExecEvent::Exit(ExitStatus::code(0)));
    roundtrip(&ExecOutput {
        stdout: byte_data.clone(),
        stderr: byte_data.clone(),
        status: ExitStatus::code(0),
        stdout_truncated: false,
        stderr_truncated: true,
    });

    // Slave-side messages.
    roundtrip(&SlaveInfo {
        name: None,
        slave_version: text.to_string(),
        arch: "x86_64".to_string(),
        kernel: text.to_string(),
        is_pid1: true,
        prepared: false,
    });
    roundtrip(&SlaveLimits {
        chunk_bytes: 65_536,
        max_exec_sessions: 128,
        output_drain_timeout_ms: 2_000,
        background_result_max_bytes: 1024 * 1024,
        background_result_retention_ms: 300_000,
        upload_idle_timeout_ms: 60_000,
        input_queue_bytes: 262_144,
        input_pipe_bytes: 32_768,
        max_message_bytes: 4_194_304,
        event_queue_len: 4,
        max_unpack_entries: 1_000_000,
        max_unpack_bytes: 16 * 1024 * 1024 * 1024,
        max_unpack_path_bytes: 4096,
    });
    roundtrip(&PrepareRequest {
        root: RootSetup {
            source: RootSource::Plain,
            mode: RootMode::Overlay,
        },
        workdir: "/workspace".to_string(),
        env: vec![("K".to_string(), text.to_string())],
        mounts: vec![GuestMount {
            tag: text.to_string(),
            guest_path: "/mnt/x".to_string(),
            read_only: false,
        }],
        dns: vec!["1.1.1.1".to_string()],
        limits: SlaveLimits {
            chunk_bytes: 65_536,
            max_exec_sessions: 128,
            output_drain_timeout_ms: 2_000,
            background_result_max_bytes: 1024 * 1024,
            background_result_retention_ms: 300_000,
            upload_idle_timeout_ms: 60_000,
            input_queue_bytes: 262_144,
            input_pipe_bytes: 32_768,
            max_message_bytes: 4_194_304,
            event_queue_len: 4,
            max_unpack_entries: 1_000_000,
            max_unpack_bytes: 16 * 1024 * 1024 * 1024,
            max_unpack_path_bytes: 4096,
        },
    });
    roundtrip(&PrepareResponse {
        root_mode: RootMode::ReadOnly,
    });
    roundtrip(&ExecRequest {
        background: false,
        exec_id: "0123456789abcdef".to_string(),
        argv: vec![text.to_string()],
        env: vec![("K".to_string(), text.to_string())],
        cwd: Some("/".to_string()),
        stdin: true,
        timeout_ms: None,
        user: None,
    });
    roundtrip(&ExecEventMsg {
        seq: number,
        event: ExecEventKind::Started { pid: 1 },
    });
    roundtrip(&ExecEventMsg {
        seq: number,
        event: ExecEventKind::Stdout {
            data: byte_data.clone(),
        },
    });
    roundtrip(&ExecEventMsg {
        seq: number,
        event: ExecEventKind::Stderr {
            data: byte_data.clone(),
        },
    });
    roundtrip(&ExecEventMsg {
        seq: number,
        event: ExecEventKind::Exit {
            code: Some(0),
            signal: None,
        },
    });
    roundtrip(&ExecInputRequest {
        exec_id: "0123456789abcdef".to_string(),
        seq: number,
        data: byte_data.clone(),
        eof: false,
    });
    roundtrip(&ExecInputResponse { next_seq: number });
    roundtrip(&ExecSignalRequest {
        exec_id: "0123456789abcdef".to_string(),
        signal: 9,
    });
    roundtrip(&FileWriteBeginRequest {
        path: "/tmp/x".to_string(),
        mode: 0o644,
    });
    roundtrip(&FileWriteBeginResponse {
        upload_id: "0123456789abcdef".to_string(),
    });
    roundtrip(&FileWriteChunkRequest {
        upload_id: "0123456789abcdef".to_string(),
        offset: number,
        data: byte_data.clone(),
    });
    roundtrip(&FileWriteChunkResponse {
        next_offset: number,
    });
    roundtrip(&FileWriteCommitRequest {
        upload_id: "0123456789abcdef".to_string(),
        size: number,
    });
    roundtrip(&FileWriteCommitResponse { size: number });
    roundtrip(&FileWriteAbortRequest {
        upload_id: "0123456789abcdef".to_string(),
    });
    roundtrip(&FileReadRequest {
        path: "/etc/hostname".to_string(),
    });
    roundtrip(&FileChunk {
        offset: number,
        data: byte_data,
        eof: true,
    });
    roundtrip(&ShutdownRequest { grace_ms: 5_000 });

    // Control-side messages.
    let info = SandboxInfo {
        id: "0123456789ab".to_string(),
        driver: DriverId::Firecracker,
        state: SandboxState::Ready,
        created_unix_ms: number,
        expires_at_unix_ms: Some(number),
        slave: Some(SlaveInfo {
            name: None,
            slave_version: text.to_string(),
            arch: "x86_64".to_string(),
            kernel: text.to_string(),
            is_pid1: true,
            prepared: true,
        }),
        labels: std::collections::BTreeMap::new(),
        manifest: None,
    };
    roundtrip(&info);
    roundtrip(&Scoped {
        sandbox_id: "0123456789ab".to_string(),
        inner: ExecRequest {
            background: false,
            exec_id: "0123456789abcdef".to_string(),
            argv: vec![text.to_string()],
            env: Vec::new(),
            cwd: None,
            stdin: false,
            timeout_ms: None,
            user: None,
        },
    });
    roundtrip(&SandboxRef {
        sandbox_id: "0123456789ab".to_string(),
    });
    roundtrip(&CreateRequest {
        spec: SandboxSpec::new(RootFs::Directory(PathBuf::from(text))),
    });
    roundtrip(&CreateEvent::Progress(CreateProgress::Heartbeat {
        phase: foundation_sandbox::shared::driver::CreatePhase::SelectingDriver,
        elapsed_ms: 123,
    }));
    roundtrip(&CreateEvent::Progress(CreateProgress::Artifact {
        artifact: foundation_sandbox::shared::driver::CreateArtifact::RootFileSystem,
        stage: foundation_sandbox::shared::driver::CreateArtifactStage::Downloading,
        done: 42,
        total: Some(123),
    }));
    roundtrip(&CreateEvent::Progress(CreateProgress::Preparing));
    roundtrip(&CreateEvent::Progress(CreateProgress::SlaveReady));
    roundtrip(&CreateEvent::Created(info.clone()));
    roundtrip(&ProbeResponse {
        reports: vec![host_report()],
        host_identity: Some(foundation_sandbox::host_client::HostIdentity::new([42; 32])),
        personal_host: None,
        guest_arch: Some(GuestArch::Aarch64),
        workload_capabilities: None,
    });
    roundtrip(&ListResponse {
        sandboxes: vec![info],
    });
}

#[test]
fn named_workload_capabilities_roundtrip_and_old_probes_still_decode() {
    use foundation_sandbox::shared::workload_capabilities::{
        WorkerWorkloadFormat, WorkloadCapabilities,
    };

    let old: ProbeResponse = serde_json::from_value(serde_json::json!({"reports":[]})).unwrap();
    assert!(old.workload_capabilities.is_none());
    let explicit = ProbeResponse {
        workload_capabilities: Some(WorkloadCapabilities {
            program: None,
            workers: WorkerWorkloadFormat::ALL.to_vec(),
            systemd: None,
        }),
        ..old
    };
    roundtrip(&explicit);
    let value = serde_json::to_value(&explicit).unwrap();
    assert_eq!(
        value["workload_capabilities"]["workers"],
        serde_json::json!(["rust", "javascript", "javascript_with_wasm"])
    );
}

proptest! {
    #![proptest_config(common::config(0x5eed_0001))]

    /// I1, I2 and the "message survives a round trip" scenario.
    #[test]
    fn message_roundtrip(
        text in "[a-z]{0,8}",
        number in any::<u64>(),
        data_len in proptest::sample::select(vec![0usize, 1, 65_536]),
    ) {
        let data = vec![0xa5u8; data_len];
        check_all_messages(&text, number, &data);
    }
}

/// Only workload transfer and image build admission stream their requests.
#[test]
fn only_artifact_admission_streams_requests() {
    let mut router = Router::new();
    register_slave_service(&mut router, Arc::new(UnimplementedSlaveServiceHandler));
    assert_eq!(router.len(), 17);

    let mut router = Router::new();
    register_sandbox_service(&mut router, Arc::new(UnimplementedSandboxServiceHandler));
    assert_eq!(router.len(), 34);

    let request_streams = |source: &'static str| {
        source
            .split("async fn ")
            .skip(1)
            .filter_map(|method| {
                let (name, arguments) = method.split_once('(')?;
                let (parameters, _) = arguments.split_once("->")?;
                parameters.contains("Stream").then_some(name.trim())
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        request_streams(include_str!("../../src/shared/rpc/slave.rs")),
        [] as [&str; 0],
    );
    assert_eq!(
        request_streams(include_str!("../../src/shared/rpc/sandbox.rs")),
        ["workload_upload", "workload_stage", "image_build"],
    );
}

/// Receipt status, cleanup and operation history use registered unary procedures.
#[test]
fn workload_and_task_operations_have_unary_procedures() {
    use foundation_context::Ctx;
    use foundation_netio::shared::http::{
        Proto, SendSafeBody, SimpleHeader, SimpleIncomingRequest, SimpleMethod, Status,
    };
    use serde_json::json;

    let mut router = Router::new();
    register_sandbox_service(&mut router, Arc::new(UnimplementedSandboxServiceHandler));
    let handler = router.into_handler();
    for (method, message) in [
        ("WorkloadStatus", json!({"id": "fixture-receipt"})),
        ("WorkerCleanupClaim", json!({"name": "fixture"})),
        (
            "WorkerCleanupAck",
            json!({"name": "fixture", "receipt": "0123456789ab"}),
        ),
        (
            "TaskHistorySync",
            json!({
                "id": "0123456789abcdef",
                "events": [],
                "after_client_sequence": 0,
                "after_server_sequence": 0,
            }),
        ),
        ("TaskHistoryList", json!({"limit": 10})),
        (
            "TaskHistoryRecover",
            json!({
                "id": "0123456789abcdef",
                "expected_revision": 1,
                "action": "resume",
                "claim": "fedcba9876543210",
            }),
        ),
        (
            "TaskHistoryRelease",
            json!({
                "id": "0123456789abcdef",
                "expected_revision": 2,
                "claim": "fedcba9876543210",
            }),
        ),
    ] {
        let request = SimpleIncomingRequest::builder()
            .with_parsed_url(format!(
                "http://test/ewe.sandbox.control.v1.SandboxService/{method}"
            ))
            .with_proto(Proto::HTTP11)
            .with_method(SimpleMethod::POST)
            .add_header_raw(SimpleHeader::CONTENT_TYPE, "application/json")
            .with_body(SendSafeBody::Bytes(serde_json::to_vec(&message).unwrap()))
            .build()
            .expect("build the unary request");
        let response = futures::executor::block_on(handler.dispatch(Ctx::host(), request));
        assert_eq!(response.status, Status::NotImplemented, "{method}");
    }
}

/// A host report survives RPC.
#[test]
fn host_report_roundtrip() {
    roundtrip(&host_report());
}

/// Each receipt and complete plane key selects a different provider script.
#[test]
fn worker_publication_destination_binds_the_verified_plane_and_full_receipt() {
    use foundation_sandbox::host_client::HostIdentity;
    use foundation_sandbox::shared::ids::SandboxId;
    use foundation_sandbox::shared::personal_host::PersonalHostKey;
    use foundation_sandbox::shared::worker_workload::WorkerPublicationDestination;
    use sha2::{Digest, Sha256};

    let scope = |key: &PersonalHostKey| {
        let script = format!("ewe-ph-{}", &key.digest()[..56]);
        let project = HostIdentity::new(
            Sha256::new()
                .chain_update(key.account())
                .chain_update([0_u8])
                .chain_update(&script)
                .finalize()
                .into(),
        );
        (project, format!("https://{script}.fixture.workers.dev"))
    };

    let account = "a".repeat(32);
    let first = PersonalHostKey::new(&account, "one@example.test", "edge").unwrap();
    let second = PersonalHostKey::new(&account, "two@example.test", "edge").unwrap();
    let receipt: SandboxId = "0123456789ab".parse().unwrap();
    let another_receipt: SandboxId = "0123456789ac".parse().unwrap();
    let (first_project, first_endpoint) = scope(&first);
    let (second_project, second_endpoint) = scope(&second);
    let first_destination = WorkerPublicationDestination::for_receipt(
        &first,
        &first_project,
        &first_endpoint,
        &receipt,
    )
    .unwrap();
    assert_eq!(first_destination.script.len(), 63);
    assert!(first_destination.address.ends_with(".fixture.workers.dev"));
    assert_ne!(
        first_destination,
        WorkerPublicationDestination::for_receipt(
            &second,
            &second_project,
            &second_endpoint,
            &receipt,
        )
        .unwrap()
    );
    assert_ne!(
        first_destination,
        WorkerPublicationDestination::for_receipt(
            &first,
            &first_project,
            &first_endpoint,
            &another_receipt,
        )
        .unwrap()
    );
    assert!(WorkerPublicationDestination::for_receipt(
        &first,
        &first_project,
        &second_endpoint,
        &receipt,
    )
    .is_err());
    assert!(WorkerPublicationDestination::for_receipt(
        &first,
        &second_project,
        &first_endpoint,
        &receipt,
    )
    .is_err());
    assert!(WorkerPublicationDestination::for_receipt(
        &first,
        &first_project,
        &format!("{first_endpoint}/?route=foreign"),
        &receipt,
    )
    .is_err());
}

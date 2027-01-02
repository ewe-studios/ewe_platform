//! The tests of the Cloudflare drivers.

use std::sync::Arc;

use foundation_core::valtron::Stream;
use foundation_sandbox::shared::cloudflare::driver::CloudflareContainerDriver;
use foundation_sandbox::shared::cloudflare::transport::PortConnector;
use foundation_sandbox::shared::cloudflare::{
    port_error_from_text, port_fetch_error, CloudflareConfig, ContainerApi, PortError,
};
use foundation_sandbox::shared::command::Command;
use foundation_sandbox::shared::control::SandboxState;
use foundation_sandbox::shared::driver::{
    CreateProgress, SandboxDriver, SlaveEndpoint, StoredRecord, Substrate,
};
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::ids::DriverId;
use foundation_sandbox::shared::rpc::messages::ExecEventKind;
use foundation_sandbox::shared::spec::{HostMount, NetworkMode, RootFs, RootMode};

use super::support::{self, block_on, spec, Harness};

/// The connector of a harness.
fn connector(h: &Harness) -> Arc<PortConnector> {
    Arc::new(PortConnector {
        container: h.container.clone(),
        config: Arc::clone(&h.host.config),
        do_slave: None,
    })
}

/// One stored ready record.
fn stored_ready(h: &Harness, state: SandboxState) -> StoredRecord {
    StoredRecord {
        id: h.id(),
        driver: DriverId::CloudflareContainer,
        spec: spec(),
        state,
        created_unix_ms: 0,
        expires_at_unix_ms: None,
        manifest: None,
        endpoint: Some(SlaveEndpoint::CloudflarePort { port: 1024 }),
    }
}

/// Runs one launch stream to its one result.
fn launch_result(
    driver: &dyn SandboxDriver,
    h: &Harness,
    sandbox_spec: foundation_sandbox::shared::spec::SandboxSpec,
) -> (
    Vec<foundation_sandbox::shared::driver::CreateProgress>,
    Option<foundation_sandbox::shared::error::SandboxResult<Substrate>>,
) {
    let deadline = h.ctx.clock().now() + std::time::Duration::from_secs(60);
    let mut stream = driver.launch(h.ctx.clone(), h.id(), sandbox_spec, deadline);
    let mut progresses = Vec::new();
    loop {
        match stream.next() {
            None => return (progresses, None),
            Some(Stream::Pending(progress)) => progresses.push(progress),
            Some(Stream::Next(result)) => return (progresses, Some(result)),
            Some(
                Stream::Ignore
                | Stream::Init
                | Stream::Wait
                | Stream::Delayed(_)
                | Stream::Spread(_),
            ) => {}
        }
    }
}

#[test]
fn create_starts_container() {
    let h = Harness::new(1, true, false);
    let planner = support::planner(&h, Some(h.id()));
    let mut stream = planner.sandboxes().create_with_progress(spec());
    let mut progresses = Vec::new();
    let handle = loop {
        match stream.next() {
            None => panic!("the create ended without a handle"),
            Some(Stream::Pending(progress)) => progresses.push(progress),
            Some(Stream::Next(Ok(handle))) => break handle,
            Some(Stream::Next(Err(error))) => panic!("the create failed: {error:?}"),
            Some(
                Stream::Ignore
                | Stream::Init
                | Stream::Wait
                | Stream::Delayed(_)
                | Stream::Spread(_),
            ) => {}
        }
    };
    assert_eq!(handle.info().state, SandboxState::Ready);
    let options = h.container.start_options().expect("the container started");
    assert_eq!(
        options.entrypoint,
        vec![
            "/usr/local/bin/agent_sandbox".to_string(),
            "slave".to_string(),
            "--listen".to_string(),
            "tcp:0.0.0.0:1024".to_string(),
        ]
    );
    assert!(!options.enable_internet);
    assert_eq!(
        progresses,
        vec![
            CreateProgress::Preparing,
            CreateProgress::SubstrateStarted,
            CreateProgress::SlaveConnected,
            CreateProgress::SlaveReady,
        ]
    );
    let stored: StoredRecord = serde_json::from_slice(
        &h.storage
            .value(foundation_sandbox::shared::cloudflare::store::SANDBOX_KEY)
            .expect("the record exists"),
    )
    .expect("the record is JSON");
    assert_eq!(stored.state, SandboxState::Ready);
    assert_eq!(h.index.len(), 1);
}

#[test]
fn host_network_enables_internet() {
    let h = Harness::new(2, true, false);
    let planner = support::planner(&h, Some(h.id()));
    let mut sandbox_spec = spec();
    sandbox_spec.network = NetworkMode::Host;
    block_on(planner.sandboxes().create(sandbox_spec)).expect("create");
    assert!(
        h.container
            .start_options()
            .expect("started")
            .enable_internet
    );
}

#[test]
fn calls_are_port_fetches() {
    let h = Harness::new(3, true, false);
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
    let planner = support::planner(&h, Some(h.id()));
    let sandbox = block_on(planner.sandboxes().create(spec())).expect("create");
    let output = block_on(sandbox.run(Command::new(["echo", "hi"]))).expect("run");
    assert_eq!(output.stdout, b"hi\n");
    assert_eq!(output.status.exit_code(), Some(0));
    let fetches = h.container.fetches();
    assert_ne!(fetches.len(), 0);
    assert!(fetches.iter().all(|port| *port == 1024));
}

#[test]
fn not_listening_retries() {
    let h = Harness::new(4, true, false);
    // The typed `Info` client retries one transport error, so a readiness wait
    // that gives up twice needs four failed fetches for one back-off.
    h.container.set_failures(support::not_listening(6));
    let planner = support::planner(&h, Some(h.id()));
    block_on(planner.sandboxes().create(spec())).expect("create");
    let waits = h.timer.waits();
    assert!(
        waits.contains(&std::time::Duration::from_millis(5)),
        "{waits:?}"
    );
    assert!(
        waits.contains(&std::time::Duration::from_millis(10)),
        "{waits:?}"
    );
    assert!(
        waits.contains(&std::time::Duration::from_millis(20)),
        "{waits:?}"
    );
}

#[test]
fn other_error_times_out() {
    let h = Harness::new(5, true, true);
    h.container
        .set_failures(vec![PortError::Other("internal error".to_string()); 1024]);
    let planner = support::planner(&h, Some(h.id()));
    let error = support::error_of(
        block_on(planner.sandboxes().create(spec())),
        "the create fails",
    );
    assert!(matches!(
        error,
        SandboxError::BootTimeout { stage, .. } if stage == "slave"
    ));
    assert!(h.container.destroy_count() > 0);
    assert_eq!(h.storage.value("sandbox"), None);
    assert!(h.index.is_empty());
}

#[test]
fn not_listening_text_match() {
    assert_eq!(
        port_error_from_text("the container is not listening", 64 * 1024),
        PortError::NotListening
    );
    assert!(matches!(
        port_error_from_text("internal error", 64 * 1024),
        PortError::Other(_)
    ));
}

// WHY: An operator can set a byte limit smaller than one error string.
// WHAT: Keep valid text and classify provider errors before truncation.
#[test]
fn port_errors_preserve_utf8_under_the_configured_byte_limit() {
    let config = CloudflareConfig::default().with_max_error_message(4);
    let max = config.max_error_message;
    assert_eq!(
        port_error_from_text("aé☃ detail", max),
        PortError::Other("aé".to_owned())
    );
    assert_eq!(
        port_error_from_text("aé☃ error: TcpPortState", max),
        PortError::PortOwnerMismatch("aé".to_owned())
    );
    assert_eq!(
        port_error_from_text("☃ the container is not listening", max),
        PortError::NotListening
    );
}

/// The local `wrangler dev` runtime rejects a port of another Durable Object.
/// The text becomes the typed limit of issue #1221, not a generic error.
#[test]
fn port_owner_mismatch_text_match() {
    let runtime = "Error: Cannot perform I/O on behalf of a different Durable Object. \
                   A Durable Object can only perform I/O on its own state. (I/O type: TcpPortState)";
    assert!(
        matches!(
            port_error_from_text(runtime, 64 * 1024),
            PortError::PortOwnerMismatch(_)
        ),
        "the runtime text names the local limit"
    );
    assert!(
        matches!(
            port_error_from_text("error: TcpPortState", 64 * 1024),
            PortError::PortOwnerMismatch(_)
        ),
        "the runtime type name alone also names the limit"
    );
}

/// The typed limit reaches the caller, so a later local runtime change is
/// visible as this variant and not as a retryable `unavailable`.
#[test]
fn port_owner_mismatch_maps_to_the_typed_limit() {
    let owner = PortError::PortOwnerMismatch("TcpPortState".to_string());
    let error = port_fetch_error(&owner).current_context().clone();
    assert!(
        matches!(error, SandboxError::LocalContainerPortLimit),
        "the owner mismatch is the local limit, got {error:?}"
    );
    let other = port_fetch_error(&PortError::NotListening)
        .current_context()
        .clone();
    assert!(
        matches!(other, SandboxError::Rpc { .. }),
        "a transient port error stays retryable, got {other:?}"
    );
}

/// The remote path carries the same limit: a Worker transports the runtime
/// text as one Connect `unavailable`, and the client names the limit.
#[test]
fn remote_port_owner_mismatch_is_the_typed_limit() {
    use foundation_connectrpc::ConnectError;
    let error = SandboxError::from_connect(&ConnectError::unavailable(
        "transport connect failure: Error: Cannot perform I/O on behalf of a different \
         Durable Object (I/O type: TcpPortState)",
    ));
    assert!(
        matches!(error, SandboxError::LocalContainerPortLimit),
        "the remote text names the local limit, got {error:?}"
    );
}

#[test]
fn driver_rejects() {
    let h = Harness::new(6, true, false);
    let driver = CloudflareContainerDriver::new(
        h.host.clone(),
        connector(&h) as Arc<dyn foundation_sandbox::shared::host::SlaveConnector>,
    );
    let mut other_image = spec();
    other_image.rootfs = RootFs::ContainerImage("other".to_string());
    let (_, result) = launch_result(&driver, &h, other_image);
    assert!(matches!(
        support::error_of(result.expect("a result"), "refused"),
        SandboxError::UnsupportedRootFs
    ));

    let mut mounted = spec();
    mounted.mounts = vec![HostMount {
        host_path: std::path::PathBuf::from("/tmp"),
        guest_path: "/mnt".to_string(),
        read_only: true,
    }];
    let (_, result) = launch_result(&driver, &h, mounted);
    assert!(matches!(
        support::error_of(result.expect("a result"), "refused"),
        SandboxError::UnsupportedMount
    ));

    let mut read_only = spec();
    read_only.root_mode = RootMode::ReadOnly;
    let (_, result) = launch_result(&driver, &h, read_only);
    assert!(matches!(
        support::error_of(result.expect("a result"), "refused"),
        SandboxError::InvalidSpec { .. }
    ));
    assert_eq!(h.container.start_count(), 0);
}

#[test]
fn driver_rejects_vcpus_above_its_limit() {
    let h = Harness::new(7, true, false);
    let planner = support::planner(&h, Some(h.id()));
    let mut sandbox_spec = spec();
    sandbox_spec.vcpus = 8;
    let result = block_on(planner.sandboxes().create(sandbox_spec));
    assert!(matches!(
        support::error_of(result, "reject the excessive virtual CPU count"),
        SandboxError::InvalidSpec { field, .. } if field == "vcpus"
    ));
    assert_eq!(h.container.start_count(), 0);
}

#[test]
fn driver_accepts_one_vcpu_with_a_memory_hint() {
    let h = Harness::new(76, true, false);
    let planner = support::planner(&h, Some(h.id()));
    let mut sandbox_spec = spec();
    sandbox_spec.vcpus = 1;
    sandbox_spec.memory_mib = 4096;
    block_on(planner.sandboxes().create(sandbox_spec)).expect("create");
    assert_eq!(h.container.start_count(), 1);
}

#[test]
fn attach_running() {
    let h = Harness::new(8, true, false);
    let driver = CloudflareContainerDriver::new(
        h.host.clone(),
        connector(&h) as Arc<dyn foundation_sandbox::shared::host::SlaveConnector>,
    );
    h.container
        .start(foundation_sandbox::shared::cloudflare::ContainerStart {
            entrypoint: h.host.config.slave_entrypoint(),
            enable_internet: false,
            env: Vec::new(),
        })
        .expect("start");
    let attached = block_on(driver.attach(h.ctx.clone(), &stored_ready(&h, SandboxState::Ready)))
        .expect("attach");
    assert!(attached.is_some());
}

#[test]
fn attach_starts_a_slept_container() {
    let h = Harness::new(9, true, false);
    let driver = CloudflareContainerDriver::new(
        h.host.clone(),
        connector(&h) as Arc<dyn foundation_sandbox::shared::host::SlaveConnector>,
    );
    let attached = block_on(driver.attach(h.ctx.clone(), &stored_ready(&h, SandboxState::Ready)))
        .expect("attach");
    // A Ready record keeps its sandbox: attach starts the slept container.
    assert!(attached.is_some());
    assert_eq!(h.container.start_count(), 1);
}

/// A cleanup must not ask a container that is already gone whether it runs.
///
/// The Cloudflare host throws `Critical error` from `running` after the
/// container stopped, which took the whole Durable Object down (issue #1125).
/// The handle knows that it destroyed the container, so it destroys at most
/// once and never reads the host state.
#[test]
fn cleanup_does_not_read_a_gone_container() {
    let h = Harness::new(30, true, false);
    let driver = CloudflareContainerDriver::new(
        h.host.clone(),
        connector(&h) as Arc<dyn foundation_sandbox::shared::host::SlaveConnector>,
    );
    let (_, result) = launch_result(&driver, &h, spec());
    let substrate = result.expect("a result").expect("the launch works");
    let handle = substrate.handle;
    h.container.panic_on_running();
    block_on(handle.cleanup()).expect("the cleanup succeeds");
    assert!(
        h.container.destroy_count() > 0,
        "the cleanup destroys the container"
    );
}

/// A cleanup retries a destroy that the kill could not finish.
///
/// A failed destroy must not mark the container as destroyed. The cleanup is
/// the second chance; if it skips the destroy, the container leaks (issue
/// #1125).
#[test]
fn cleanup_retries_a_failed_destroy() {
    let h = Harness::new(31, true, false);
    let driver = CloudflareContainerDriver::new(
        h.host.clone(),
        connector(&h) as Arc<dyn foundation_sandbox::shared::host::SlaveConnector>,
    );
    let (_, result) = launch_result(&driver, &h, spec());
    let substrate = result.expect("a result").expect("the launch works");
    let handle = substrate.handle;
    h.container
        .fail_next_destroy("the runtime refused the destroy");
    block_on(handle.kill()).expect("the kill answers");
    assert_eq!(h.container.destroy_count(), 1, "the kill tries once");
    block_on(handle.cleanup()).expect("the cleanup succeeds");
    assert_eq!(
        h.container.destroy_count(),
        2,
        "the cleanup tries the destroy again"
    );
}

/// A cleanup does not destroy a container that a stop already destroyed.
#[test]
fn cleanup_does_not_destroy_a_container_twice() {
    let h = Harness::new(32, true, false);
    let driver = CloudflareContainerDriver::new(
        h.host.clone(),
        connector(&h) as Arc<dyn foundation_sandbox::shared::host::SlaveConnector>,
    );
    let (_, result) = launch_result(&driver, &h, spec());
    let substrate = result.expect("a result").expect("the launch works");
    let handle = substrate.handle;
    block_on(handle.kill()).expect("the kill answers");
    block_on(handle.cleanup()).expect("the cleanup succeeds");
    assert_eq!(
        h.container.destroy_count(),
        1,
        "the cleanup leaves the destroyed container alone"
    );
}

/// The container call deadline has a documented default and a builder.
#[test]
fn call_timeout_configuration() {
    let config = CloudflareConfig::new();
    assert_eq!(config.call_timeout, std::time::Duration::from_secs(30));
    assert_eq!(
        config
            .with_call_timeout(std::time::Duration::from_secs(7))
            .call_timeout,
        std::time::Duration::from_secs(7)
    );
}

// ============================================================================
// Issue #1378: a cold container start retries in the launch path
// ============================================================================

#[test]
fn launch_restarts_a_container_that_exits_at_once() {
    let h = Harness::new(70, true, false);
    // Two starts report an exit at once; the third stays up.
    h.container.with_early_exits(2);
    let driver = CloudflareContainerDriver::new(h.host.clone(), connector(&h));

    let (progresses, result) = launch_result(&driver, &h, spec());
    assert!(
        result.expect("a launch result").is_ok(),
        "the launch starts the container again and succeeds"
    );
    assert_eq!(
        h.container.start_count(),
        3,
        "the launch uses the two configured start retries"
    );
    assert_eq!(
        progresses,
        vec![CreateProgress::Preparing, CreateProgress::SubstrateStarted,]
    );
}

#[test]
fn launch_reports_the_exit_after_every_start_retry_fails() {
    let h = Harness::new(71, true, false);
    h.container.with_early_exits(10);
    let driver = CloudflareContainerDriver::new(h.host.clone(), connector(&h));

    let (_progresses, result) = launch_result(&driver, &h, spec());
    match result.expect("a launch result") {
        Err(error) => match error.current_context() {
            SandboxError::SubstrateExited { code, .. } => assert_eq!(*code, None),
            other => panic!("the error is not SubstrateExited: {other:?}"),
        },
        Ok(_) => panic!("the launch must not succeed"),
    }
    assert_eq!(
        h.container.start_count(),
        3,
        "the retry stops at the configured attempt count"
    );
}

#[test]
fn launch_restarts_a_start_error() {
    let h = Harness::new(72, true, false);
    h.container
        .fail_next_start("the platform refused the start");
    let driver = CloudflareContainerDriver::new(h.host.clone(), connector(&h));

    let (_progresses, result) = launch_result(&driver, &h, spec());
    assert!(
        result.expect("a launch result").is_ok(),
        "the launch retries the failed start and succeeds"
    );
    assert_eq!(
        h.container.start_attempts(),
        2,
        "the failed start and its retry both reached the platform"
    );
    assert_eq!(h.container.start_count(), 1);
}

/// A start that answers "already running" meets the goal of the start.
///
/// The local `wrangler dev` container runtime can refuse a start with
/// "already running" for a container that its `running` getter does not report.
/// The launch continues to the settle window instead of failing or retrying.
#[test]
fn launch_accepts_an_already_running_container() {
    let h = Harness::new(73, true, false);
    h.container.fail_next_start_while_running(
        "Error: start() cannot be called on a container that is already running.",
    );
    let driver = CloudflareContainerDriver::new(h.host.clone(), connector(&h));

    let (_progresses, result) = launch_result(&driver, &h, spec());
    assert!(
        result.expect("a launch result").is_ok(),
        "the launch accepts an already running container"
    );
    assert_eq!(
        h.container.start_attempts(),
        1,
        "the launch makes no second start"
    );
}

#[test]
fn provider_exit_wait_refusal_reports_the_provider_error() {
    let h = Harness::new(74, true, false);
    let driver = CloudflareContainerDriver::new(h.host.clone(), connector(&h));
    let (_, result) = launch_result(&driver, &h, spec());
    let substrate = result
        .expect("a launch result")
        .expect("the container starts");

    let provider_error = SandboxError::Io {
        op: "cloudflare container wait".to_string(),
        message: "no container instance is available".to_string(),
    };
    h.container.fail_next_exit_wait(provider_error.clone());
    let wait = block_on(substrate.handle.exited());
    assert_eq!(
        substrate.handle.exit_error(&wait, Vec::new()),
        provider_error
    );

    assert!(block_on(substrate.handle.restart()).expect("the retry stays available"));
    assert_eq!(h.container.start_count(), 2);
    h.container.stop_running();
    let exit = block_on(substrate.handle.exited());
    assert_eq!(
        substrate.handle.exit_error(&exit, Vec::new()),
        SandboxError::SubstrateExited {
            code: None,
            log_tail: Vec::new(),
        }
    );
}

#[test]
fn a_resolved_guest_exit_retains_the_process_exit_diagnostic() {
    let h = Harness::new(75, true, false);
    let driver = CloudflareContainerDriver::new(h.host.clone(), connector(&h));
    let (_, result) = launch_result(&driver, &h, spec());
    let substrate = result
        .expect("a launch result")
        .expect("the container starts");

    h.container.stop_running();
    let exit = block_on(substrate.handle.exited());
    assert_eq!(
        substrate.handle.exit_error(&exit, b"guest log".to_vec()),
        SandboxError::SubstrateExited {
            code: None,
            log_tail: b"guest log".to_vec(),
        }
    );
}

/// See [the outbound guide](../../docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#outbound-destinations).
#[test]
fn outbound_rejects_unverified_start_and_reattach() {
    use foundation_sandbox::shared::cloudflare::outbound::OutboundPolicy;
    let mut h = Harness::new(100, true, false);
    h.host.config = Arc::new(
        support::config()
            .with_outbound(OutboundPolicy::new(&["https://approved.example"]).unwrap()),
    );
    let driver = CloudflareContainerDriver::new(h.host.clone(), connector(&h));
    let mut record = stored_ready(&h, SandboxState::Ready);
    record.spec.network = NetworkMode::Host;
    let (_, result) = launch_result(&driver, &h, record.spec.clone());
    assert!(matches!(
        support::error_of(result.expect("launch result"), "unsupported"),
        SandboxError::UnsupportedCapability { .. }
    ));
    assert!(matches!(
        support::error_of(block_on(driver.attach(h.ctx.clone(), &record)), "resume"),
        SandboxError::UnsupportedCapability { .. }
    ));
    assert_eq!(h.container.start_attempts(), 0);
    h.container
        .start(h.host.config.start_for_spec(&record.spec))
        .expect("existing unrestricted container");
    assert!(matches!(
        support::error_of(block_on(driver.attach(h.ctx.clone(), &record)), "reattach"),
        SandboxError::UnsupportedCapability { .. }
    ));
    assert_eq!(h.container.start_count(), 1);
}

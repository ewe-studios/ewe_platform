//! The tests of the Durable Object control plane.

use std::time::Duration;

use foundation_netio::shared::http::{SimpleHeader, SimpleIncomingRequest, SimpleMethod};
use foundation_sandbox::shared::cloudflare::testing::{
    control_exec_request, control_get_request, response_body, response_status,
};
use foundation_sandbox::shared::cloudflare::ContainerApi;
use foundation_sandbox::shared::cloudflare::DoControlPlane;
use foundation_sandbox::shared::command::Command;
use foundation_sandbox::shared::control::SandboxState;
use foundation_sandbox::shared::driver::SlaveEndpoint;
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::rpc::messages::{ExecEventKind, SandboxInfo, SandboxRef};

use super::support::{self, block_on, spec, Harness};

/// Restores the sandbox through one `Get` request.
fn get(
    planner: &DoControlPlane,
    id: &foundation_sandbox::shared::ids::SandboxId,
) -> (u16, Vec<u8>) {
    let response = block_on(planner.handle(control_get_request(id)));
    (response_status(&response), response_body(response))
}

#[test]
fn one_sandbox_per_do() {
    let h = Harness::new(20, true, false);
    let planner = support::planner(&h, Some(h.id()));
    block_on(planner.sandboxes().create(spec())).expect("create");
    let error = support::error_of(
        block_on(planner.sandboxes().create(spec())),
        "a second create fails",
    );
    assert!(matches!(error, SandboxError::TooManySessions));
}

#[test]
fn restore_live() {
    let h = Harness::new(21, true, false);
    {
        let planner = support::planner(&h, Some(h.id()));
        block_on(planner.sandboxes().create(spec())).expect("create");
    }
    h.scripted.with_exec_events(vec![
        foundation_sandbox::shared::rpc::messages::ExecEventKind::Started { pid: 1 },
        foundation_sandbox::shared::rpc::messages::ExecEventKind::Stdout {
            data: b"again\n".to_vec(),
        },
        foundation_sandbox::shared::rpc::messages::ExecEventKind::Exit {
            code: Some(0),
            signal: None,
        },
    ]);
    let planner = support::planner(&h, None);
    let (status, body) = get(&planner, &h.id());
    assert_eq!(status, 200);
    let info: SandboxInfo = serde_json::from_slice(&body).expect("the info is JSON");
    assert_eq!(info.state, SandboxState::Ready);
    assert_eq!(h.container.start_count(), 1);
    let sandbox = block_on(planner.sandboxes().get(h.id())).expect("get");
    let output = block_on(sandbox.run(Command::new(["echo", "again"]))).expect("run");
    assert_eq!(output.stdout, b"again\n");
}

#[test]
fn restore_preserves_the_record_of_a_retired_driver() {
    use foundation_db::core::storage_provider::BlobStore;
    use foundation_sandbox::shared::cloudflare::store::SANDBOX_KEY;
    use foundation_sandbox::shared::driver::StoredRecord;
    use foundation_sandbox::shared::ids::DriverId;
    use foundation_sandbox::shared::limits::SandboxLimits;

    let h = Harness::new(22, true, false);
    let record = StoredRecord {
        id: h.id(),
        driver: DriverId::CloudflareDo,
        spec: spec(),
        state: SandboxState::Ready,
        created_unix_ms: 0,
        expires_at_unix_ms: None,
        manifest: None,
        endpoint: None,
    };
    let bytes = serde_json::to_vec(&record).expect("encode the record");
    h.storage.insert(SANDBOX_KEY, bytes.clone());

    let error = support::error_of(
        block_on(DoControlPlane::open(
            h.ctx.clone(),
            h.host.clone(),
            Some(h.id()),
            SandboxLimits::default(),
        )),
        "the retired driver needs a migration",
    );
    assert!(matches!(
        error,
        SandboxError::DriverUnavailable {
            driver: DriverId::CloudflareDo,
            ..
        }
    ));
    assert_eq!(
        block_on(h.storage.get_blob(SANDBOX_KEY)).expect("read"),
        Some(bytes)
    );
}

#[test]
fn restore_starts_a_slept_container() {
    let h = Harness::new(22, true, false);
    // The container was prepared before it slept, so the slave answers that it
    // is prepared when it starts again.
    h.scripted.with_info_prepared(true);
    let record = foundation_sandbox::shared::driver::StoredRecord {
        id: h.id(),
        driver: foundation_sandbox::shared::ids::DriverId::CloudflareContainer,
        spec: spec(),
        state: SandboxState::Ready,
        created_unix_ms: 0,
        expires_at_unix_ms: None,
        manifest: None,
        endpoint: Some(SlaveEndpoint::CloudflarePort { port: 1024 }),
    };
    h.storage.insert(
        foundation_sandbox::shared::cloudflare::store::SANDBOX_KEY,
        serde_json::to_vec(&record).expect("the record is JSON"),
    );
    h.storage.insert(
        foundation_sandbox::shared::cloudflare::control::SANDBOX_ID_KEY,
        h.id().to_string().into_bytes(),
    );
    assert!(!h.container.is_running());
    let planner = support::planner(&h, None);
    // A Ready record keeps its sandbox: the restore starts the slept container
    // again and waits for the slave (#1321).
    let (status, body) = get(&planner, &h.id());
    assert_eq!(status, 200);
    let info: SandboxInfo = serde_json::from_slice(&body).expect("the info is JSON");
    assert_eq!(info.state, SandboxState::Ready);
    assert_eq!(h.container.start_count(), 1);
    assert!(h
        .storage
        .value(foundation_sandbox::shared::cloudflare::store::SANDBOX_KEY)
        .is_some());
}

#[test]
fn restore_prepares_a_restarted_container() {
    let h = Harness::new(26, true, false);
    // The container started again after a sleep: its slave lost the Prepare of
    // the create, so the restore must prepare it before the record is ready.
    h.scripted.with_info_prepared(false);
    let record = foundation_sandbox::shared::driver::StoredRecord {
        id: h.id(),
        driver: foundation_sandbox::shared::ids::DriverId::CloudflareContainer,
        spec: spec(),
        state: SandboxState::Ready,
        created_unix_ms: 0,
        expires_at_unix_ms: None,
        manifest: None,
        endpoint: Some(SlaveEndpoint::CloudflarePort { port: 1024 }),
    };
    h.storage.insert(
        foundation_sandbox::shared::cloudflare::store::SANDBOX_KEY,
        serde_json::to_vec(&record).expect("the record is JSON"),
    );
    h.storage.insert(
        foundation_sandbox::shared::cloudflare::control::SANDBOX_ID_KEY,
        h.id().to_string().into_bytes(),
    );
    let planner = support::planner(&h, None);
    let (status, body) = get(&planner, &h.id());
    assert_eq!(status, 200);
    let info: SandboxInfo = serde_json::from_slice(&body).expect("the info is JSON");
    assert_eq!(info.state, SandboxState::Ready);
    assert_eq!(h.container.start_count(), 1);
    assert_eq!(h.scripted.call_count("prepare"), 1);
}

#[test]
fn restore_removes_after_a_failed_prepare() {
    let h = Harness::new(23, true, false);
    h.container
        .start(foundation_sandbox::shared::cloudflare::ContainerStart {
            entrypoint: h.host.config.slave_entrypoint(),
            enable_internet: false,
            env: Vec::new(),
        })
        .expect("start");
    h.scripted.with_info_prepared(false);
    // The restarted slave cannot be prepared: the restore removes the record.
    h.scripted.with_prepare_error(SandboxError::SlaveHandshake);
    let record = foundation_sandbox::shared::driver::StoredRecord {
        id: h.id(),
        driver: foundation_sandbox::shared::ids::DriverId::CloudflareContainer,
        spec: spec(),
        state: SandboxState::Ready,
        created_unix_ms: 0,
        expires_at_unix_ms: None,
        manifest: None,
        endpoint: Some(SlaveEndpoint::CloudflarePort { port: 1024 }),
    };
    h.storage.insert(
        foundation_sandbox::shared::cloudflare::store::SANDBOX_KEY,
        serde_json::to_vec(&record).expect("the record is JSON"),
    );
    h.storage.insert(
        foundation_sandbox::shared::cloudflare::control::SANDBOX_ID_KEY,
        h.id().to_string().into_bytes(),
    );
    let planner = support::planner(&h, None);
    let (status, _body) = get(&planner, &h.id());
    assert_ne!(status, 200);
    assert_eq!(
        h.storage
            .value(foundation_sandbox::shared::cloudflare::store::SANDBOX_KEY),
        None
    );
}

#[test]
fn restore_creating_record() {
    let h = Harness::new(24, true, false);
    h.container
        .start(foundation_sandbox::shared::cloudflare::ContainerStart {
            entrypoint: h.host.config.slave_entrypoint(),
            enable_internet: false,
            env: Vec::new(),
        })
        .expect("start");
    let record = foundation_sandbox::shared::driver::StoredRecord {
        id: h.id(),
        driver: foundation_sandbox::shared::ids::DriverId::CloudflareContainer,
        spec: spec(),
        state: SandboxState::Creating,
        created_unix_ms: 0,
        expires_at_unix_ms: None,
        manifest: None,
        endpoint: None,
    };
    h.storage.insert(
        foundation_sandbox::shared::cloudflare::store::SANDBOX_KEY,
        serde_json::to_vec(&record).expect("the record is JSON"),
    );
    h.storage.insert(
        foundation_sandbox::shared::cloudflare::control::SANDBOX_ID_KEY,
        h.id().to_string().into_bytes(),
    );
    let planner = support::planner(&h, None);
    let (status, _body) = get(&planner, &h.id());
    assert_ne!(status, 200);
    assert!(!h.container.is_running());
    assert_eq!(
        h.storage
            .value(foundation_sandbox::shared::cloudflare::store::SANDBOX_KEY),
        None
    );
}

#[test]
fn alarm_on_fresh_object_stops() {
    let h = Harness::new(25, true, false);
    {
        let planner = support::planner(&h, Some(h.id()));
        block_on(planner.sandboxes().create(spec())).expect("create");
        let _ = get(&planner, &h.id());
    }
    h.clock.advance(Duration::from_secs(600));
    h.clock.advance_wall(Duration::from_secs(600));
    let planner = support::planner(&h, None);
    block_on(planner.on_alarm());
    assert!(!h.container.is_running());
    assert!(h.container.destroy_count() > 0);
    assert_eq!(h.alarm.value(), None);
    assert_eq!(
        h.storage
            .value(foundation_sandbox::shared::cloudflare::store::SANDBOX_KEY),
        None
    );
}

#[test]
fn idle_stops() {
    let h = Harness::new(26, true, false);
    let planner = support::planner(&h, Some(h.id()));
    block_on(planner.sandboxes().create(spec())).expect("create");
    let _ = get(&planner, &h.id());
    h.clock.advance(Duration::from_secs(600));
    h.clock.advance_wall(Duration::from_secs(600));
    block_on(planner.on_alarm());
    assert!(!h.container.is_running());
    assert!(h.container.destroy_count() > 0);
    assert_eq!(h.alarm.value(), None);
    assert!(h.index.is_empty());
}

#[test]
fn touch_moves_deadline() {
    let h = Harness::new(27, true, false);
    let planner = support::planner(&h, Some(h.id()));
    block_on(planner.sandboxes().create(spec())).expect("create");
    let _ = get(&planner, &h.id());
    h.clock.advance_wall(Duration::from_secs(540));
    let _ = get(&planner, &h.id());
    h.clock.advance_wall(Duration::from_secs(60));
    h.clock.advance(Duration::from_secs(60));
    block_on(planner.on_alarm());
    assert!(h.container.is_running());
    assert_eq!(h.alarm.value(), Some(19 * 60 * 1000));
    let (status, body) = get(&planner, &h.id());
    assert_eq!(status, 200);
    let info: SandboxInfo = serde_json::from_slice(&body).expect("the info is JSON");
    assert_eq!(info.state, SandboxState::Ready);
}

#[test]
fn stream_guard_touches() {
    let h = Harness::new(28, true, false);
    let planner = support::planner(&h, Some(h.id()));
    block_on(planner.sandboxes().create(spec())).expect("create");
    let _ = get(&planner, &h.id());
    let before = h.alarm.value();
    let guard = planner.stream_guard();
    std::thread::sleep(Duration::from_millis(20));
    assert!(guard.touches() >= 1);
    assert!(h.alarm.value().is_some());
    assert!(before.is_some());
    drop(guard);
}

#[test]
fn stop_removes_all() {
    let h = Harness::new(29, true, false);
    let planner = support::planner(&h, Some(h.id()));
    let sandbox = block_on(planner.sandboxes().create(spec())).expect("create");
    block_on(sandbox.stop()).expect("stop");
    assert!(!h.container.is_running());
    assert!(h.container.destroy_count() > 0);
    assert_eq!(
        h.storage
            .value(foundation_sandbox::shared::cloudflare::store::SANDBOX_KEY),
        None
    );
    assert!(h.index.is_empty());
    assert_eq!(h.alarm.value(), None);
}

#[test]
fn index_error_does_not_fail_create() {
    let h = Harness::new(30, true, false).with_failing_index();
    let planner = support::planner(&h, Some(h.id()));
    block_on(planner.sandboxes().create(spec())).expect("the create succeeds");
}

#[test]
fn container_exit_fails_sandbox() {
    let h = Harness::new(31, true, false);
    let planner = support::planner(&h, Some(h.id()));
    let sandbox = block_on(planner.sandboxes().create(spec())).expect("create");
    h.container.exit();
    for _ in 0..50 {
        if h.storage
            .value(foundation_sandbox::shared::cloudflare::store::SANDBOX_KEY)
            .is_none()
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(
        h.storage
            .value(foundation_sandbox::shared::cloudflare::store::SANDBOX_KEY),
        None
    );
    let listed = block_on(planner.sandboxes().list()).expect("list");
    assert!(listed.is_empty(), "{listed:?}");
    let _ = sandbox;
}

#[test]
fn idle_model() {
    // A stateful check: random requests and alarms against one deadline.
    let h = Harness::new(32, true, false);
    let planner = support::planner(&h, Some(h.id()));
    block_on(planner.sandboxes().create(spec())).expect("create");
    let mut rng = 0x2545_f491_4f6c_dd1d_u64;
    for _ in 0..8 {
        rng = rng.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let step = (rng >> 33) % 200;
        h.clock.advance_wall(Duration::from_secs(step));
        let _ = get(&planner, &h.id());
        let deadline = h.alarm.value().expect("an alarm exists");
        assert!(deadline > 0);
    }
    assert!(h.container.is_running());
}

#[test]
fn handle_routes_get() {
    let h = Harness::new(33, true, false);
    let planner = support::planner(&h, Some(h.id()));
    block_on(planner.sandboxes().create(spec())).expect("create");
    let (status, body) = get(&planner, &h.id());
    assert_eq!(status, 200);
    let info: SandboxInfo = serde_json::from_slice(&body).expect("the info is JSON");
    assert_eq!(info.id, h.id().to_string());
}

#[test]
fn handle_streams_exec() {
    let h = Harness::new(34, true, false);
    let planner = support::planner(&h, Some(h.id()));
    let sandbox = block_on(planner.sandboxes().create(spec())).expect("create");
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
    let exec_id = "0123456789abcdef";
    let mut response = block_on(planner.handle(control_exec_request(&h.id(), exec_id, false)));
    assert_eq!(response.status, 200);
    // The first frame is already in the body stream while the producer waits
    // on its gate, so the head left before the stream ended.
    let first = block_on(futures::StreamExt::next(&mut response.body))
        .expect("a first chunk")
        .expect("the first chunk is valid");
    assert_ne!(first.len(), 0);
    assert_eq!(h.scripted.signals().len(), 0);
    block_on(sandbox.calls().exec_signal(
        foundation_sandbox::shared::rpc::messages::ExecSignalRequest {
            exec_id: exec_id.to_string(),
            signal: 9,
        },
    ))
    .expect("release the producer");
    assert_eq!(
        h.scripted.signals(),
        vec![9],
        "the signal reached the slave"
    );
    let mut frames = 1;
    while let Some(item) = block_on(futures::StreamExt::next(&mut response.body)) {
        item.expect("a later chunk is valid");
        frames += 1;
    }
    assert!(frames > 1, "the stream has the later frames");
}

/// The Connect router reads the path from the request URL.
///
/// A Worker entry may pass a full URL (spec 83 feature 05), so the router reads
/// its path and does not look the whole URL up as a key. Both the path alone
/// and an absolute URL therefore reach the route (issue #988).
#[test]
fn router_reads_the_path_of_an_absolute_url() {
    let h = Harness::new(31, true, false);
    let planner = support::planner(&h, Some(h.id()));
    block_on(planner.sandboxes().create(spec())).expect("create");
    let path = "/ewe.sandbox.control.v1.SandboxService/Get";
    let body = serde_json::to_vec(&SandboxRef {
        sandbox_id: h.id().to_string(),
    })
    .expect("the request body");
    let request = |url: String| {
        SimpleIncomingRequest::builder()
            .with_plain_url(url)
            .with_method(SimpleMethod::POST)
            .add_header(SimpleHeader::CONTENT_TYPE, "application/json")
            .with_body_bytes(body.clone())
            .build()
            .expect("the request")
    };

    let absolute = block_on(planner.handle(request(format!("http://worker.local{path}"))));
    assert_eq!(
        response_status(&absolute),
        200,
        "the router reads the path of an absolute URL"
    );
    let relative = block_on(planner.handle(request(path.to_string())));
    assert_eq!(
        response_status(&relative),
        200,
        "the path alone reaches the router"
    );
}

#[test]
fn create_readiness_parks_on_the_timer_once_per_attempt() {
    let h = Harness::new(90, true, false);
    h.container.set_failures(
        std::iter::repeat_n(
            foundation_sandbox::shared::container::PortError::NotListening,
            40,
        )
        .collect(),
    );
    let planner = support::planner(&h, Some(h.id()));
    let stream = planner.sandboxes().create_with_progress(spec());
    let mut progress = 0usize;
    for item in stream {
        if matches!(item, foundation_core::valtron::Stream::Pending(_)) {
            progress += 1;
        }
    }

    // The typed `Info` client retries one transport error, so one attempt makes
    // two fetches: 20 attempts for 40 failures, then the successful attempt.
    assert_eq!(
        h.container.fetches().len(),
        42,
        "one retry attempt makes two fetches and no more"
    );
    // Each attempt parks on the injected timer for its back-off, so the host is
    // not polled in a loop.
    let short_waits = h
        .timer
        .waits()
        .iter()
        .filter(|wait| **wait <= Duration::from_millis(100))
        .count();
    assert_eq!(short_waits, 20, "one back-off wait for each retry attempt");
    assert_eq!(progress, 4, "the create reports its four progress points");
}

#[test]
fn a_fresh_object_expires_only_a_pending_create() {
    use foundation_connectrpc::CancelSignal;
    use foundation_sandbox::shared::cloudflare::ContainerStart;

    let h = Harness::new(1733, true, false);
    let start = || {
        h.container
            .start(ContainerStart {
                entrypoint: Vec::new(),
                enable_internet: false,
                env: Vec::new(),
            })
            .expect("start the fixture container");
    };
    let planner = support::planner(&h, Some(h.id()));
    start();
    block_on(planner.on_alarm());
    assert!(
        h.container.is_running(),
        "the alarm leaves an unclaimed container alone"
    );
    block_on(planner.arm_create_expiry(CancelSignal::default())).expect("arm Create expiry");
    drop(planner);

    let planner = support::planner(&h, None);
    let budget = planner.config().idle_timeout;
    h.clock.advance_wall(budget / 2);
    block_on(planner.on_alarm());
    assert!(
        h.container.is_running(),
        "the pending Create is inside its idle budget"
    );
    assert!(h.alarm.value().is_some(), "the expiry is still armed");

    h.clock.advance_wall(budget / 2);
    block_on(planner.on_alarm());
    assert!(
        !h.container.is_running(),
        "expiry destroys the uncommitted container"
    );
    assert_eq!(h.container.destroy_count(), 1);
    assert_eq!(h.alarm.value(), None);
}

//! The Cloudflare end-to-end tests of spec 77 feature 08, section 7.
//!
//! They read `EWE_SANDBOX_WORKER_URL` and `EWE_SANDBOX_WORKER_TOKEN`. When the
//! URL is absent they print the reason and return; `EWE_SANDBOX_E2E_REQUIRED=1`
//! makes that a failure. `infrastructure/sandbox_worker/test/run.sh` starts
//! `wrangler dev` and sets both variables.
//!
//! One Durable Object may not perform input/output for another in the local
//! runtime. It refuses the storage delete of the index entry (I/O type
//! `ActorCacheInterface`) and the port of a second container (I/O type
//! `TcpPortState`). Issue #1409 and issue #1221 track this limit.
//!
//! [`crate::cloudflare_limit::skip_cross_durable_object`] is the one rule that
//! skips such a test. It prints the limit and both issues, and every other
//! error still fails the test. Remove the rule when both issues close.

use std::future::Future;
use std::process::Command;
use std::time::Duration;

use foundation_connectrpc::{ClientOptions, H1Transport, Request, RpcCtx};
use foundation_context::Ctx;
use foundation_core::valtron::{execute, StreamIteratorExt};
use foundation_errstacks::ErrorTrace;
use foundation_netio::shared::client::request_task::HttpExchange;
use foundation_netio::shared::http::{SimpleHeader, SimpleMethod};
use foundation_netio::{HttpClientBuilder, PreparedRequestBuilder};
use foundation_sandbox::native::connect::ConnectAddr;
use foundation_sandbox::shared::cloudflare::CloudflareConfig;
use foundation_sandbox::shared::command::{Command as SandboxCommand, ExecEvent};
use foundation_sandbox::shared::control::{
    SandboxHandle, SandboxInfo, SandboxProvider, SandboxRpcClient, SandboxState,
};
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::ids::{DriverId, SandboxId};
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::rpc::messages::{ContainerGetRequest, ContainerGetResponse};
use foundation_sandbox::shared::rpc::{ContainerServiceClient, SandboxServiceClient};
use foundation_sandbox::shared::spec::{NetworkMode, RootFs, SandboxSpec};
use foundation_sandbox::shared::Secret;
use futures::StreamExt;

use crate::cloudflare_limit::skip_cross_durable_object;
use crate::create_retry;

/// The tools that the container tests need.
const DOCKER: &str = "docker";

/// The container application name of the deployment plan.
const CONTAINER_NAME: &str = "ewe-sandbox";

/// Runs one future on the one pool of this test binary.
///
/// The pool is shared with the other Cloudflare tests: a second
/// `initialize_pool` in one binary would block for ever.
fn run<F: Future>(future: F) -> F::Output {
    crate::pool::block_on(future)
}

/// Whether a missing service is a failure.
fn required() -> bool {
    std::env::var("EWE_SANDBOX_E2E_REQUIRED").as_deref() == Ok("1")
}

/// The Worker URL, when the harness set one.
fn worker_url() -> Option<String> {
    std::env::var("EWE_SANDBOX_WORKER_URL")
        .ok()
        .filter(|url| !url.is_empty())
}

/// The bearer token of the local Worker.
fn token() -> String {
    std::env::var("EWE_SANDBOX_WORKER_TOKEN").unwrap_or_else(|_| "test".to_string())
}

/// Prints the reason and returns `true` when the Worker is absent.
fn skip(name: &str) -> bool {
    if worker_url().is_some() {
        return false;
    }
    let reason = format!("{name}: EWE_SANDBOX_WORKER_URL is absent");
    assert!(!required(), "{reason}");
    println!("{reason}; this test returns");
    true
}

/// A request with no body must reach the route.
///
/// The Worker entry reads the body before it routes. A GET has no body. The
/// read must return an empty body, not an I/O error.
#[test]
fn e2e_cloudflare_request_without_body_reaches_the_route() {
    if skip("request without a body") {
        return;
    }
    run(async {
        let url = worker_url().expect("the test skipped without a URL");
        let request = PreparedRequestBuilder::get(&format!(
            "{}/ewe.sandbox.control.v1.SandboxService/Probe",
            url.trim_end_matches('/')
        ))
        .expect("the probe URL builds")
        .header(SimpleHeader::AUTHORIZATION, format!("Bearer {}", token()))
        .build();
        let response = HttpClientBuilder::new()
            .build()
            .send_async(request)
            .await
            .expect("the Worker answers the GET");
        let status = response.get_status().into_usize();
        let mut body = Vec::new();
        let mut stream = response.take_async_body();
        while let Some(chunk) = stream.next().await {
            body.extend_from_slice(&chunk.expect("the Worker response body"));
        }
        assert_eq!(
            status,
            200,
            "the Worker must accept a request with no body: {}",
            String::from_utf8_lossy(&body)
        );
    });
}

/// Runs one call, and returns `None` when it hits the cross-Durable-Object
/// limit.
///
/// Another error panics with the layer that failed. A caller that gets `None`
/// returns from the test after the reason is printed.
fn or_skip<T>(what: &str, result: Result<T, ErrorTrace<SandboxError>>) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(error) if skip_cross_durable_object(what, &error) => None,
        Err(error) => panic!(
            "{what}: {} [layer: {}]",
            error.current_context(),
            error_layer(&error)
        ),
    }
}

/// Prints the reason and returns `true` when a tool is absent.
fn skip_without(tool: &str, name: &str) -> bool {
    if which(tool) {
        return false;
    }
    let reason = format!("{name}: {tool} is absent");
    assert!(!required(), "{reason}");
    println!("{reason}; this test returns");
    true
}

/// Whether one program is on the path.
fn which(program: &str) -> bool {
    Command::new("sh")
        .arg("-c")
        .arg(format!("command -v {program}"))
        .status()
        .is_ok_and(|status| status.success())
}

/// A remote client with a token, or without one.
///
/// The create deadline is the Worker's container boot deadline, not the unary
/// call deadline. A cold container start on a slow runner took about 24 s, and
/// the Worker keeps a create for up to `CloudflareConfig::boot_timeout`. The
/// read and call timeout is the container call deadline: the first call to a
/// cold container took about 5 s on the runner.
fn client(token: Option<&str>) -> SandboxRpcClient {
    let url = worker_url().expect("the test skipped without a URL");
    let worker = CloudflareConfig::default();
    let limits = SandboxLimits::default()
        .with_boot_timeout(worker.boot_timeout)
        .with_rpc_timeout(worker.call_timeout);
    let control = SandboxRpcClient::connect(Ctx::host(), ConnectAddr::Url(url), limits)
        .expect("the Worker transport builds");
    match token {
        Some(token) => control.with_token(Secret::new(token)),
        None => control,
    }
}

/// The deployed Worker caps a stream and the guest reaps the command.
#[test]
fn e2e_cloudflare_stream_cap_kills_program() {
    use futures::FutureExt as _;

    if std::env::var("EWE_SANDBOX_STREAM_CAP_REQUIRED").as_deref() != Ok("1") {
        println!("stream cap proof needs test/run.sh --stream-cap --url WORKER_URL");
        return;
    }
    run(async {
        let control = client(Some(&token()));
        let sandbox = SandboxProvider::create(&control, container_spec())
            .await
            .expect("the deployed Worker starts the sandbox");
        let outcome = std::panic::AssertUnwindSafe(async {
            let mut exec = sandbox
                .exec(SandboxCommand::new(["/bin/sleep", "600"]))
                .await
                .expect("start the long guest program");
            let pid = exec.pid().to_string();
            println!("The deployed slave started process {pid}.");
            let mut events = exec.events();
            let error = loop {
                match events.next().await {
                    Some(Err(error)) => break error,
                    Some(Ok(ExecEvent::Exit(_))) | None => panic!("the program stream ends without a deadline"),
                    Some(Ok(_)) => {}
                }
            };
            assert!(is(&error, |error| matches!(error, SandboxError::Rpc { code, .. } if code == "deadline_exceeded")), "{error}");
            println!("The deployed Worker returned deadline_exceeded.");
            let output = sandbox.run(SandboxCommand::new([
                "/bin/sh", "-c", "for i in 1 2 3 4 5; do test ! -e /proc/\"$1\" && exit 0; sleep 1; done; exit 1", "check-process", &pid,
            ])).await.expect("the guest still runs commands");
            assert_eq!(output.status.exit_code(), Some(0), "guest process {pid} survives the cap");
            println!("The guest reaped process {pid} and still runs commands.");
        }).catch_unwind().await;
        let cleanup = sandbox.stop().await;
        if let Err(payload) = outcome {
            if let Err(error) = cleanup {
                eprintln!("The deployed sandbox cleanup also failed: {error}");
            }
            std::panic::resume_unwind(payload);
        }
        cleanup.expect("stop the deployed test sandbox");
    });
}

/// The layer that one sandbox error names, for a one-line failure message.
fn error_layer(error: &ErrorTrace<SandboxError>) -> &'static str {
    match error.current_context() {
        SandboxError::Unauthorized => "the Worker token check",
        SandboxError::InvalidSpec { .. } => "the Worker route or the request body",
        SandboxError::NotFound { .. } => "the Durable Object (no record)",
        SandboxError::Rpc { code, .. } if code == "not_found" => {
            "the Durable Object router (an empty 404 means the path or method did not match)"
        }
        SandboxError::Rpc { code, .. } if code == "unavailable" => {
            "the Durable Object or the container runtime"
        }
        SandboxError::SubstrateApi { .. } => "the container runtime",
        SandboxError::BootTimeout { .. } => "the container slave",
        SandboxError::HostNotConfigured => "the Worker host bundle",
        _ => "the Worker or the Durable Object",
    }
}

/// Creates one sandbox and names the failing layer in the panic message.
///
/// It returns `None` when the local runtime refuses the create because one
/// Durable Object would touch another's storage. The test then returns, after
/// the reason is printed. A transport connect failure or a timeout retries
/// with full-jitter exponential backoff (issue #1521); the last panic names
/// every attempt and its delay.
async fn create(
    control: &SandboxRpcClient,
    spec: SandboxSpec,
    what: &str,
) -> Option<SandboxHandle> {
    // Capture the wire form before `create` moves the spec, so an InvalidSpec
    // rejection names the exact value that the Worker received.
    let spec_json =
        serde_json::to_string(&spec).unwrap_or_else(|error| format!("<not serializable: {error}>"));
    let total = create_retry::CREATE_RETRIES + 1;
    let mut attempts: Vec<String> = Vec::new();
    for attempt in 1..=total {
        match SandboxProvider::create(control, spec.clone()).await {
            Ok(sandbox) => return Some(sandbox),
            Err(error) if skip_cross_durable_object(what, &error) => return None,
            Err(error)
                if create_retry::is_transport_retryable(error.current_context())
                    && attempt < total =>
            {
                let retry_index = attempt - 1;
                let delay_ms = create_retry::retry_delay_ms(retry_index);
                attempts.push(format!(
                    "attempt {attempt}: {} (retry after {delay_ms} ms)",
                    error.current_context()
                ));
                std::thread::sleep(std::time::Duration::from_millis(delay_ms));
            }
            Err(error) => {
                attempts.push(format!("attempt {attempt}: {}", error.current_context()));
                if matches!(error.current_context(), SandboxError::InvalidSpec { .. }) {
                    panic!(
                        "{what}: {} [layer: {}]\nspec: {spec_json}",
                        attempts.join("; "),
                        error_layer(&error)
                    );
                }
                panic!(
                    "{what}: {} [layer: {}]",
                    attempts.join("; "),
                    error_layer(&error)
                );
            }
        }
    }
    unreachable!("the create loop always returns or panics")
}

/// A Cloudflare container sandbox spec.
fn container_spec() -> SandboxSpec {
    SandboxSpec::new(RootFs::ContainerImage("sandbox".to_string()))
}

/// Whether an error is the named variant.
fn is(error: &ErrorTrace<SandboxError>, predicate: impl Fn(&SandboxError) -> bool) -> bool {
    predicate(error.current_context())
}

/// The identifiers of the Docker containers of the sandbox application.
///
/// The test suite runs one test at a time (`--test-threads=1`), so every
/// matching container belongs to the test that is running.
///
/// The local Cloudflare runtime also runs a proxy sidecar for each container.
/// Its name contains the application name and ends in `-proxy`, and its image is
/// `cloudflare/proxy-everything`. It belongs to the runtime, not to the sandbox
/// image, and it stays after a sandbox stops. The tests count only the workload
/// container.
fn docker_containers() -> Vec<String> {
    docker_containers_for(CONTAINER_NAME)
}

fn docker_containers_for(name: &str) -> Vec<String> {
    let output = Command::new(DOCKER)
        .args(["ps", "--format", "{{.ID}} {{.Names}} {{.Image}}"])
        .output();
    let Ok(output) = output else {
        return Vec::new();
    };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| line.contains(name))
        .filter(|line| !line.contains("-proxy"))
        .filter(|line| !line.contains("proxy-everything"))
        .filter_map(|line| line.split_whitespace().next().map(str::to_string))
        .collect()
}

/// Removes every workload container of the sandbox application.
///
/// A skip after a failed stop leaves the containers behind, because the stop
/// path hit the same local port limit. Remove them here, so a later test does
/// not see a container that this test created.
fn docker_remove_workload_containers() {
    for name in docker_container_names() {
        let _ = Command::new(DOCKER).args(["rm", "-f", &name]).status();
    }
}

/// Prints the reason for the local container handle binding limit and returns
/// `true`.
///
/// The local runtime binds the container input/output handle to the wrong
/// Durable Object, so a later container object reads the first object's files
/// and ports. Issue #1526 tracks this local-only limit. The path works on a
/// deployed Worker, where each object has its own isolate.
fn skip_local_container_binding(what: &str) -> bool {
    if std::env::var("EWE_SANDBOX_E2E_HOSTED").as_deref() == Ok("1") {
        return false;
    }
    println!(
        "{what}: skip: the local runtime binds container input/output to the wrong Durable Object;          issue #1526 tracks this local-only limit; the path works on a deployed Worker; this test returns"
    );
    // Tell the harness to restart the Worker before the next test, so the
    // corrupted connection of this binding does not leak into the next test.
    if let Ok(path) = std::env::var("EWE_SANDBOX_SKIP_1526_FILE") {
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            use std::io::Write;
            let _ = writeln!(file, "{what}");
        }
    }
    true
}

/// The names of the Docker containers of the sandbox application.
///
/// The failure message of the stop test prints them, so a run can name a
/// container that was not the runtime proxy.
fn docker_container_names() -> Vec<String> {
    let output = Command::new(DOCKER)
        .args(["ps", "--format", "{{.Names}} {{.Image}}"])
        .output();
    let Ok(output) = output else {
        return Vec::new();
    };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| line.contains(CONTAINER_NAME))
        .filter(|line| !line.contains("-proxy"))
        .filter(|line| !line.contains("proxy-everything"))
        .filter_map(|line| line.split_whitespace().next().map(str::to_string))
        .collect()
}

/// Waits until no workload container is listed, or the deadline passes.
///
/// The container runtime removes a destroyed container from `docker ps` after
/// the destroy call returns, so the stop check gives it a short time. A
/// remaining container is returned for the failure message.
fn wait_for_no_docker_containers(timeout: Duration) -> Vec<String> {
    // The test has no injected clock: it counts 250 ms polls. It runs on the
    // real local runtime, so the wall-clock rule of the core libraries does not
    // apply here.
    let polls = (timeout.as_millis() / 250).max(1);
    for _ in 0..polls {
        let containers = docker_containers();
        if containers.is_empty() {
            return containers;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    docker_containers()
}

/// Writes one small file.
async fn write_file(handle: &SandboxHandle, path: &str, data: &[u8]) {
    let bytes = data.to_vec();
    let stream = futures::stream::once(async move { Ok(bytes) });
    handle
        .write_file(path, 0o644, stream)
        .await
        .expect("the file write");
}

/// The list of live sandboxes.
async fn list(control: &SandboxRpcClient) -> Vec<SandboxInfo> {
    create_retry::retry_transport("the list", || SandboxProvider::list(control)).await
}

/// One raw HTTP request to the Worker.
struct RawResponse {
    status: u16,
    body: Vec<u8>,
}

/// Sends one raw HTTP request, for a path that the typed client cannot make.
///
/// It runs on the test thread: the exchange stream is not `Send`, so the helper
/// cannot live inside the async test body.
fn raw_request(
    method: &SimpleMethod,
    path: &str,
    token: Option<&str>,
    body: Option<Vec<u8>>,
) -> RawResponse {
    crate::pool::pool();
    let url = format!(
        "{}{path}",
        worker_url().expect("the test skipped without a URL")
    );
    let builder = if method == &SimpleMethod::PUT {
        PreparedRequestBuilder::put(&url)
    } else {
        PreparedRequestBuilder::post(&url)
    }
    .expect("the request URL");
    let mut builder = builder.header(SimpleHeader::CONTENT_TYPE, "application/json");
    if let Some(token) = token {
        builder = builder.header(SimpleHeader::AUTHORIZATION, format!("Bearer {token}"));
    }
    if let Some(body) = body {
        builder = builder.body_bytes(body);
    }
    let request = builder.build();
    let client = HttpClientBuilder::new().build();
    let driven = execute(client.open_exchange(request), None).expect("the request starts");
    let mut stream = Box::pin(driven.into_next_stream());
    let mut status = 0_u16;
    let mut body = Vec::new();
    while let Some(event) = futures::executor::block_on(stream.next()) {
        match event {
            HttpExchange::Head { status: head, .. } => {
                status = u16::try_from(head.into_usize()).unwrap_or(0);
            }
            HttpExchange::BodyChunk(chunk) => body.extend_from_slice(&chunk),
            HttpExchange::Failed(error) => panic!("the raw request failed: {error}"),
        }
    }
    RawResponse { status, body }
}

/// Makes the authenticated container client for the fixture Worker.
fn container_client() -> ContainerServiceClient {
    use std::sync::Arc;

    let url = worker_url().expect("the test skipped without a URL");
    let transport = Arc::new(H1Transport::new(HttpClientBuilder::new().build()));
    ContainerServiceClient::new(
        transport,
        &url,
        ClientOptions::new()
            .with_codec("json")
            .with_header("AUTHORIZATION".to_string(), format!("Bearer {}", token())),
    )
    .expect("the container client builds")
}

/// One `ContainerService` call through the Worker reaches the sandbox DO.
async fn container_get(id: String) -> ContainerGetResponse {
    let ctx = RpcCtx::client(Ctx::host()).with_deadline(Duration::from_secs(30));
    container_client()
        .get(ctx, Request::new(ContainerGetRequest { container_id: id }))
        .await
        .expect("the container Get")
        .msg
}

/// A `ContainerService` call reaches its Durable Object through the Worker.
#[test]
fn e2e_cloudflare_container_route() {
    if skip("e2e_cloudflare_container_route") {
        return;
    }
    run(async {
        let control = client(Some(&token()));
        let Some(sandbox) = create(&control, container_spec(), "the create").await else {
            return;
        };
        let response = container_get(sandbox.id().to_string()).await;
        assert!(
            response.container.is_some(),
            "the Durable Object answers with its container"
        );
        sandbox.stop().await.expect("the stop");
    });
}

/// A command runs in a Cloudflare container (I8, the first scenario).
#[test]
fn e2e_cloudflare_acceptance() {
    if skip("e2e_cloudflare_acceptance") {
        return;
    }
    run(async {
        let control = client(Some(&token()));
        let Some(sandbox) = create(&control, container_spec(), "the create").await else {
            return;
        };
        let hello = sandbox
            .run(SandboxCommand::new(["echo", "hello"]))
            .await
            .expect("the command");
        assert_eq!(hello.stdout, b"hello\n");
        assert_eq!(hello.status.exit_code(), Some(0));
        let uname = sandbox
            .run(SandboxCommand::new(["uname", "-s"]))
            .await
            .expect("the command");
        assert_eq!(uname.stdout, b"Linux\n");
        sandbox.stop().await.expect("the stop");
    });
}

fn create_rpc(token: &str) -> SandboxServiceClient {
    let url = worker_url().expect("the test requires a Worker URL");
    let transport = std::sync::Arc::new(H1Transport::new(HttpClientBuilder::new().build()));
    SandboxServiceClient::new(
        transport,
        &url,
        ClientOptions::new()
            .with_codec("json")
            .with_header("AUTHORIZATION".to_string(), format!("Bearer {token}")),
    )
    .expect("create client")
}

// WHY: A client needs updates while its Cloudflare container starts.
// WHAT: The typed client observes separate live events across a configured settle wait.
#[test]
fn e2e_cloudflare_create_streams_before_ready() {
    use foundation_sandbox::shared::driver::{CreatePhase, CreateProgress};
    use foundation_sandbox::shared::rpc::messages::{CreateEvent, CreateRequest};

    if skip("e2e_cloudflare_create_streams_before_ready") {
        return;
    }
    run(async {
        let token = token();
        let rpc = create_rpc(&token);
        let ctx = Ctx::host();
        let mut spec = container_spec();
        let settle = SandboxLimits::default().create_heartbeat_interval + Duration::from_secs(3);
        let boot_timeout = spec.limits.boot_timeout + settle;
        spec.limits = spec
            .limits
            .with_start_settle(settle)
            .with_boot_timeout(boot_timeout);
        let mut stream = rpc
            .create(
                RpcCtx::client(ctx.clone()).with_deadline(CloudflareConfig::default().boot_timeout),
                Request::new(CreateRequest { spec }),
            )
            .await
            .expect("open the live Create stream");
        let accepted = matches!(
            stream.receive().await,
            Ok(Some(CreateEvent::Progress(CreateProgress::Accepted)))
        );
        let mut preparation_heartbeat = false;
        let mut prepared = None;
        let mut started = None;
        let mut result = Vec::new();
        while let Some(event) = stream
            .receive()
            .await
            .expect("the live Create stream completes")
        {
            let observed = ctx.clock().now();
            match event {
                CreateEvent::Progress(CreateProgress::Preparing) => {
                    prepared.get_or_insert(observed);
                }
                CreateEvent::Progress(CreateProgress::SubstrateStarted) => {
                    started.get_or_insert(observed);
                }
                CreateEvent::Progress(CreateProgress::Heartbeat {
                    phase: CreatePhase::Preparing,
                    elapsed_ms,
                }) if started.is_none() && elapsed_ms > 0 => preparation_heartbeat = true,
                CreateEvent::Created(info) => result.push(info),
                CreateEvent::Progress(_) => {}
            }
        }

        let control = client(Some(&token));
        for info in &result {
            let id = info
                .id
                .parse()
                .expect("the Created event contains an identifier");
            SandboxProvider::stop(&control, id)
                .await
                .expect("stop the test sandbox");
        }
        assert!(accepted, "the stream reports acceptance first");
        assert!(
            preparation_heartbeat,
            "the client receives a heartbeat during container start"
        );
        assert_eq!(result.len(), 1, "exactly one terminal Create event");
        assert_eq!(result[0].state, SandboxState::Ready);
        let delay = started
            .expect("container start progress")
            .saturating_duration_since(prepared.expect("preparation progress"));
        assert!(
            delay
                >= settle
                    .checked_sub(Duration::from_secs(1))
                    .expect("the settling interval includes the timing tolerance"),
            "the client received both stages {delay:?} apart during a {settle:?} settle wait"
        );
        println!("Cloudflare preparation arrived {delay:?} before the started event.");
    });
}

// WHY: A dropped caller-owned Create response must stop preparation.
// WHAT: Close the typed stream during the settle wait and observe Docker cleanup.
#[test]
fn e2e_cloudflare_create_cancel_stops_launch() {
    use foundation_sandbox::shared::driver::{CreatePhase, CreateProgress};
    use foundation_sandbox::shared::rpc::messages::{CreateEvent, CreateRequest};

    let test = "e2e_cloudflare_create_cancel_stops_launch";
    if skip(test) {
        return;
    }
    let local_name = std::env::var("EWE_SANDBOX_E2E_LOCAL_CONTAINER_NAME").ok();
    let hosted = std::env::var("EWE_SANDBOX_E2E_HOSTED_CANCEL_FIXTURE").as_deref() == Ok("1");
    if local_name.is_none() && !hosted {
        eprintln!("skip: this check requires an isolated Worker fixture");
        return;
    }
    if local_name.is_some() && skip_without(DOCKER, test) {
        return;
    }
    run(async {
        let token = token();
        let rpc = create_rpc(&token);
        let ctx = Ctx::host();
        let initial = local_name
            .as_deref()
            .map_or_else(Vec::new, docker_containers_for);
        let mut spec = container_spec();
        let settle = spec.limits.create_heartbeat_interval * 3;
        let boot_timeout = spec.limits.boot_timeout + settle;
        spec.limits = spec
            .limits
            .with_start_settle(settle)
            .with_boot_timeout(boot_timeout);
        use foundation_netio::shared::http::SimpleHeader;
        use foundation_sandbox::shared::cloudflare::accepted_create::CREATE_CALLER_OWNED_HEADER;
        let mut request = Request::new(CreateRequest { spec });
        request
            .headers_mut()
            .entry(SimpleHeader::from(CREATE_CALLER_OWNED_HEADER.to_string()))
            .or_default()
            .push("1".into());
        let mut stream = rpc
            .create(
                RpcCtx::client(ctx).with_deadline(CloudflareConfig::default().boot_timeout),
                request,
            )
            .await
            .expect("open the live Create stream");
        loop {
            let event = stream
                .receive()
                .await
                .expect("read the Create event")
                .expect("the stream has another event");
            match event {
                CreateEvent::Progress(CreateProgress::Heartbeat {
                    phase: CreatePhase::Preparing,
                    ..
                }) => break,
                CreateEvent::Created(_) => panic!("Create finished before cancellation"),
                CreateEvent::Progress(_) => {}
            }
        }
        if let Some(name) = local_name.as_deref() {
            let launched: Vec<_> = docker_containers_for(name)
                .into_iter()
                .filter(|id| !initial.contains(id))
                .collect();
            assert_eq!(launched.len(), 1, "one container starts during preparation");
            stream.close();
            for _ in 0..120 {
                if !docker_containers_for(name)
                    .iter()
                    .any(|id| launched.contains(id))
                {
                    println!("The disconnected request's local container stopped.");
                    return;
                }
                std::thread::sleep(Duration::from_millis(250));
            }
            panic!("the request's container stayed active after the client closed the stream");
        }
        stream.close();
        std::thread::sleep(Duration::from_secs(8));
        let control = client(Some(&token));
        let listed = SandboxProvider::list(&control)
            .await
            .expect("list the isolated Worker");
        assert!(
            listed.is_empty(),
            "the disconnected Create leaves no hosted sandbox: {listed:?}"
        );
        println!("The disconnected request left no hosted sandbox record.");
    });
}

/// Every call needs the token (I1).
#[test]
fn e2e_cloudflare_token() {
    if skip("e2e_cloudflare_token") {
        return;
    }
    run(async {
        let without = client(None);
        let list = SandboxProvider::list(&without).await;
        assert!(
            list.is_err_and(|error| is(&error, |error| matches!(
                error,
                SandboxError::Unauthorized
            ))),
            "a call with no token is Unauthorized"
        );
        let wrong = client(Some("wrong"));
        let create = SandboxProvider::create(&wrong, container_spec()).await;
        assert!(
            create.is_err_and(|error| is(&error, |error| matches!(
                error,
                SandboxError::Unauthorized
            ))),
            "a call with a wrong token is Unauthorized"
        );
    });
}

/// An unknown sandbox is `NotFound`, and `List` does not show it (I5).
#[test]
fn e2e_cloudflare_not_found() {
    if skip("e2e_cloudflare_not_found") {
        return;
    }
    run(async {
        let control = client(Some(&token()));
        let id = SandboxId::generate(&Ctx::host());
        let result = SandboxProvider::get(&control, id.clone()).await;
        match &result {
            Err(error)
                if is(error, |error| {
                    matches!(error, SandboxError::NotFound { .. })
                }) => {}
            Err(error) => panic!(
                "a scoped call for an unknown sandbox must be NotFound, got {} [layer: {}]",
                error.current_context(),
                error_layer(error)
            ),
            Ok(_) => panic!("a scoped call for an unknown sandbox returned a live sandbox"),
        }
        let sandboxes = list(&control).await;
        assert!(!sandboxes.iter().any(|info| info.id == id.to_string()));
    });
}

/// A bad sandbox identifier is refused before any Durable Object (I3).
#[test]
fn e2e_cloudflare_bad_id() {
    if skip("e2e_cloudflare_bad_id") {
        return;
    }
    let response = raw_request(
        &SimpleMethod::POST,
        "/ewe.sandbox.control.v1.SandboxService/Get",
        Some(&token()),
        Some(br#"{"sandbox_id":"../x"}"#.to_vec()),
    );
    assert_eq!(response.status, 400, "a bad identifier is a bad request");
    let body = String::from_utf8_lossy(&response.body);
    assert!(
        body.contains("invalid_argument"),
        "the Connect error code is invalid_argument: {body}"
    );
}

/// `List` shows live sandboxes only (I6).
#[test]
fn e2e_cloudflare_list() {
    if skip("e2e_cloudflare_list") {
        return;
    }
    run(async {
        let control = client(Some(&token()));
        let Some(first) = create(&control, container_spec(), "the first create").await else {
            return;
        };
        let Some(second) = create(&control, container_spec(), "the second create").await else {
            if let Err(error) = first.stop().await {
                eprintln!("the first stop after the skip: {error}");
            }
            return;
        };
        let first_id = first.id().to_string();
        let second_id = second.id().to_string();
        first.stop().await.expect("the first stop");
        let sandboxes = list(&control).await;
        assert!(!sandboxes.iter().any(|info| info.id == first_id));
        assert!(sandboxes.iter().any(|info| info.id == second_id));
        second.stop().await.expect("the second stop");
    });
}

/// A stale index entry is removed on the first call to its sandbox.
#[test]
fn e2e_cloudflare_stale_index() {
    if skip("e2e_cloudflare_stale_index") || skip_without(DOCKER, "e2e_cloudflare_stale_index") {
        return;
    }
    run(async {
        let control = client(Some(&token()));
        let Some(sandbox) = create(&control, container_spec(), "the create").await else {
            return;
        };
        let id = sandbox.id().to_string();
        let Some(container) = docker_containers().first().cloned() else {
            println!(
                "e2e_cloudflare_stale_index: no Docker container of {CONTAINER_NAME}; \
                 this test returns"
            );
            sandbox.stop().await.expect("the stop");
            return;
        };
        let status = Command::new(DOCKER)
            .args(["kill", &container])
            .status()
            .expect("docker kill");
        assert!(status.success(), "the container was killed");
        std::thread::sleep(Duration::from_secs(2));
        let result = SandboxProvider::get(&control, sandbox.id().clone()).await;
        assert!(
            result.is_err_and(|error| is(&error, |error| matches!(
                error,
                SandboxError::NotFound { .. }
            ))),
            "the call is NotFound"
        );
        let sandboxes = list(&control).await;
        assert!(!sandboxes.iter().any(|info| info.id == id));
    });
}

/// The internal index paths are reachable only from the Worker.
#[test]
fn index_put_delete_list() {
    if skip("index_put_delete_list") {
        return;
    }
    let response = raw_request(
        &SimpleMethod::PUT,
        "/index/x",
        Some(&token()),
        Some(b"{}".to_vec()),
    );
    assert_eq!(response.status, 404, "an outside index call is not found");
    let body = String::from_utf8_lossy(&response.body);
    assert!(body.contains("not_found"), "the code is not_found: {body}");

    if skip_local_container_binding("index_put_delete_list") {
        return;
    }

    run(async {
        // The effect of the internal paths through the public calls.
        let control = client(Some(&token()));
        let Some(sandbox) = create(&control, container_spec(), "the create").await else {
            return;
        };
        let id = sandbox.id().to_string();
        assert!(list(&control).await.iter().any(|info| info.id == id));
        sandbox.stop().await.expect("the stop");
        assert!(!list(&control).await.iter().any(|info| info.id == id));
    });
}

/// Two sandboxes are separate.
#[test]
fn e2e_cloudflare_two_sandboxes() {
    if skip("e2e_cloudflare_two_sandboxes") {
        return;
    }
    run(async {
        let control = client(Some(&token()));
        let Some(first) = create(&control, container_spec(), "the first create").await else {
            return;
        };
        let Some(second) = create(&control, container_spec(), "the second create").await else {
            if let Err(error) = first.stop().await {
                eprintln!("the first stop after the skip: {error}");
            }
            return;
        };
        // A write does not make missing parent directories. The relative path
        // joins the workdir, so `/workspace/tmp` must exist first (issue #1154).
        if skip_local_container_binding("e2e_cloudflare_two_sandboxes") {
            return;
        }
        let Some(_) = or_skip(
            "e2e_cloudflare_two_sandboxes",
            first
                .run(SandboxCommand::new(["mkdir", "-p", "/workspace/tmp"]))
                .await,
        ) else {
            let _ = first.stop().await;
            let _ = second.stop().await;
            return;
        };
        write_file(&first, "tmp/a", b"first").await;
        // A shared workdir would show the first guest's file in the second guest.
        let absence = second
            .run(SandboxCommand::new([
                "/bin/sh",
                "-c",
                "test ! -e /workspace/tmp/a",
            ]))
            .await;
        let first_stop = first.stop().await;
        let second_stop = second.stop().await;
        first_stop.expect("stop the first isolated sandbox");
        second_stop.expect("stop the second isolated sandbox");
        assert_eq!(
            absence
                .expect("check the second guest's workdir")
                .status
                .exit_code(),
            Some(0),
            "the second guest must have its own workdir"
        );
        let remaining = list(&control).await;
        assert!(!remaining
            .iter()
            .any(|info| info.id == first.id().as_str() || info.id == second.id().as_str()));
        println!("Two sandboxes on the same Worker kept separate files and stopped.");
    });
}

/// Reads a missing guest file and checks its terminal stream error.
#[test]
fn e2e_cloudflare_missing_file_preserves_not_found() {
    use foundation_sandbox::shared::error::SlaveErrorCode;

    if skip("e2e_cloudflare_missing_file_preserves_not_found")
        || skip_local_container_binding("e2e_cloudflare_missing_file_preserves_not_found")
    {
        return;
    }
    run(async {
        let control = client(Some(&token()));
        let Some(sandbox) = create(&control, container_spec(), "the create").await else {
            return;
        };
        let result = match sandbox.read_file("/tmp/ewe-absent-file").await {
            Ok(mut stream) => stream.next().await,
            Err(error) => Some(Err(error)),
        };
        sandbox.stop().await.expect("stop the file-read fixture");
        assert!(
            matches!(&result, Some(Err(error)) if matches!(
                error.current_context(),
                SandboxError::SlaveError { code: SlaveErrorCode::NotFound, .. }
            )),
            "the guest must send a typed missing-file error: {result:?}"
        );
    });
}

/// No internet unless asked.
#[test]
fn e2e_cloudflare_no_internet() {
    if skip("e2e_cloudflare_no_internet") {
        return;
    }
    run(async {
        let control = client(Some(&token()));
        let mut spec = container_spec();
        spec.network = NetworkMode::None;
        let Some(sandbox) = create(&control, spec, "the create").await else {
            return;
        };
        let output = or_skip(
            "e2e_cloudflare_no_internet",
            sandbox
                .run(SandboxCommand::new([
                    "sh",
                    "-c",
                    "wget -q -T 3 -O- http://example.com",
                ]))
                .await,
        );
        let Some(output) = output else {
            let _ = sandbox.stop().await;
            return;
        };
        assert_ne!(output.status.exit_code(), Some(0));
        let _ = or_skip("e2e_cloudflare_no_internet", sandbox.stop().await);
    });
}

/// A large response arrives in order (I4).
#[test]
fn e2e_cloudflare_large_stream() {
    if skip("e2e_cloudflare_large_stream") {
        return;
    }
    run(async {
        let control = client(Some(&token()));
        let Some(sandbox) = create(&control, container_spec(), "the create").await else {
            return;
        };
        if skip_local_container_binding("e2e_cloudflare_large_stream") {
            return;
        }
        let exec = sandbox
            .exec(SandboxCommand::new([
                "sh",
                "-c",
                "yes x | head -c 20000000",
            ]))
            .await;
        let Some(mut handle) = or_skip("e2e_cloudflare_large_stream", exec) else {
            let _ = sandbox.stop().await;
            return;
        };
        let mut events = handle.events();
        let mut total = 0_usize;
        let mut frames = 0_u64;
        // The command prints `x` then a newline, over and over. A frame can
        // split a pair, so the check follows the pattern across frame
        // boundaries instead of expecting every frame to hold whole pairs.
        let mut expected = b'x';
        while let Some(event) = events.next().await {
            match event.expect("the event stream") {
                ExecEvent::Stdout(data) => {
                    for &byte in &data {
                        assert_eq!(byte, expected, "the x and newline pattern is in order");
                        expected = if expected == b'x' { b'\n' } else { b'x' };
                    }
                    total += data.len();
                    frames += 1;
                }
                ExecEvent::Exit(_) => break,
                ExecEvent::Stderr(_) => {}
            }
        }
        assert!(frames > 1, "the answer arrived in more than one frame");
        assert_eq!(total, 20_000_000, "every byte arrived");
        let _ = or_skip("e2e_cloudflare_large_stream", sandbox.stop().await);
    });
}

/// Stop destroys the container.
#[test]
fn e2e_cloudflare_stop() {
    if skip("e2e_cloudflare_stop") || skip_without(DOCKER, "e2e_cloudflare_stop") {
        return;
    }
    run(async {
        let control = client(Some(&token()));
        let Some(sandbox) = create(&control, container_spec(), "the create").await else {
            return;
        };
        if skip_local_container_binding("e2e_cloudflare_stop") {
            return;
        }
        if or_skip("e2e_cloudflare_stop", sandbox.stop().await).is_none() {
            // The stop path hit the local port limit, so the runtime left the
            // containers behind. Remove them, so no later test sees them.
            docker_remove_workload_containers();
            return;
        }
        let result = SandboxProvider::get(&control, sandbox.id().clone()).await;
        assert!(
            result.is_err_and(|error| is(&error, |error| matches!(
                error,
                SandboxError::NotFound { .. }
            ))),
            "Get after a stop is NotFound"
        );
        let left = wait_for_no_docker_containers(Duration::from_secs(10));
        let names = docker_container_names();
        assert!(
            left.is_empty(),
            "no Docker container of {CONTAINER_NAME} is left; left: {names:?}"
        );
    });
}

/// The slave and the Worker report the same version (I9).
#[test]
fn e2e_cloudflare_versions() {
    if skip("e2e_cloudflare_versions") {
        return;
    }
    run(async {
        let control = client(Some(&token()));
        let Some(first) = create(&control, container_spec(), "the first create").await else {
            return;
        };
        let Some(second) = create(&control, container_spec(), "the second create").await else {
            if let Err(error) = first.stop().await {
                eprintln!("the first stop after the skip: {error}");
            }
            return;
        };
        let first_info = first.info();
        let second_info = second.info();
        let first_slave = first_info.slave.expect("the slave info");
        let second_slave = second_info.slave.expect("the slave info");
        let reports = SandboxProvider::probe(&control).await.expect("the probe");
        let worker_version = reports
            .iter()
            .find(|report| report.driver == DriverId::CloudflareContainer)
            .and_then(|report| {
                report
                    .checks
                    .iter()
                    .find(|check| check.name == "worker_version")
            })
            .map(|check| check.message.clone())
            .expect("the probe names the Worker version");
        assert_eq!(
            first_slave.slave_version, worker_version,
            "the slave and the Worker have one version"
        );
        assert_eq!(second_slave.slave_version, worker_version);
        if skip_local_container_binding("e2e_cloudflare_versions") {
            return;
        }
        first.stop().await.expect("the first stop");
        second.stop().await.expect("the second stop");
        println!("Both guest versions match the Worker, and both guests stopped.");
    });
}

/// Creates the sandbox that the restart harness restarts (invariant I7 of
/// feature 07). The harness sets `EWE_SANDBOX_RESTART_CREATE=1` and
/// `EWE_SANDBOX_RESTART_ID_FILE`; the test leaves the sandbox running.
#[test]
fn e2e_cloudflare_restart_create() {
    if std::env::var("EWE_SANDBOX_RESTART_CREATE").as_deref() != Ok("1") {
        println!("e2e_cloudflare_restart_create: this test runs only from test/run.sh");
        return;
    }
    if skip("e2e_cloudflare_restart_create") {
        return;
    }
    let path =
        std::env::var("EWE_SANDBOX_RESTART_ID_FILE").expect("EWE_SANDBOX_RESTART_ID_FILE is set");
    run(async move {
        let control = client(Some(&token()));
        let Some(sandbox) = create(&control, container_spec(), "the create").await else {
            // The harness reads the identifier file. `skip` says that the
            // create hit the limit, so the harness ends the restart scenario
            // with the reason that the test printed.
            std::fs::write(&path, "skip").expect("the identifier file");
            return;
        };
        std::fs::write(&path, sandbox.id().as_str()).expect("the identifier file");
    });
}

/// Destroys the fixture container while its sandbox record is still ready.
#[test]
fn e2e_cloudflare_restart_destroy_fixture() {
    use foundation_sandbox::shared::rpc::messages::ContainerDestroyRequest;

    if std::env::var("EWE_SANDBOX_RESTART_DESTROY").as_deref() != Ok("1") {
        return;
    }
    assert_eq!(std::env::var("EWE_SANDBOX_E2E_HOSTED").as_deref(), Ok("1"));
    let input = std::env::var("EWE_SANDBOX_RESTART_ID").expect("the fixture identifier");
    let id: SandboxId = input.parse().expect("the fixture identifier parses");
    run(async {
        let sandbox_client = client(Some(&token()));
        let sandbox = SandboxProvider::get(&sandbox_client, id.clone())
            .await
            .expect("the fixture exists before the restart");
        let output = sandbox
            .run(SandboxCommand::new([
                "/bin/sh",
                "-c",
                "echo initial > /tmp/ewe-restart-marker",
            ]))
            .await
            .expect("write a marker in the initial container");
        assert_eq!(output.status.exit_code(), Some(0));
        let ctx = RpcCtx::client(Ctx::host()).with_deadline(Duration::from_secs(30));
        container_client()
            .destroy(
                ctx,
                Request::new(ContainerDestroyRequest {
                    container_id: input,
                }),
            )
            .await
            .expect("destroy the fixture container");
        let sandboxes = SandboxProvider::list(&sandbox_client)
            .await
            .expect("read the index");
        assert!(sandboxes
            .iter()
            .any(|info| info.id == id.as_str() && info.state == SandboxState::Ready));
        println!("The fixture container stopped while its Ready sandbox record remained.");
    });
}

/// A restarted Durable Object finds its sandbox, or finds none, exactly once.
///
/// The harness performs the restart. It sets `EWE_SANDBOX_RESTART_ID` and
/// `EWE_SANDBOX_RESTART_STATE` (`ready`, `recovered`, or `absent`) after the restart.
#[test]
fn e2e_cloudflare_restart() {
    if skip("e2e_cloudflare_restart") {
        return;
    }
    let Ok(id) = std::env::var("EWE_SANDBOX_RESTART_ID") else {
        println!(
            "e2e_cloudflare_restart: no restart was made; the harness sets \
             EWE_SANDBOX_RESTART_ID and EWE_SANDBOX_RESTART_STATE"
        );
        return;
    };
    let expected = std::env::var("EWE_SANDBOX_RESTART_STATE").unwrap_or_default();
    let id: SandboxId = id.parse().expect("a valid sandbox identifier");
    run(async move {
        let control = client(Some(&token()));
        match expected.as_str() {
            "ready" | "recovered" => {
                let Some(sandbox) = or_skip(
                    "e2e_cloudflare_restart",
                    SandboxProvider::get(&control, id).await,
                ) else {
                    return;
                };
                assert_eq!(sandbox.info().state, SandboxState::Ready);
                let command = if expected == "recovered" {
                    SandboxCommand::new([
                        "/bin/sh",
                        "-c",
                        "test ! -e /tmp/ewe-restart-marker && echo hello",
                    ])
                } else {
                    SandboxCommand::new(["echo", "hello"])
                };
                let Some(output) = or_skip("e2e_cloudflare_restart", sandbox.run(command).await)
                else {
                    return;
                };
                assert_eq!(output.stdout, b"hello\n");
                assert_eq!(output.status.exit_code(), Some(0));
                sandbox.stop().await.expect("stop the restored fixture");
                println!("The persisted sandbox returned to Ready with a working guest.");
            }
            "absent" => {
                match SandboxProvider::get(&control, id.clone()).await {
                    Ok(_) => panic!("a stopped sandbox was restored"),
                    Err(error) if skip_cross_durable_object("e2e_cloudflare_restart", &error) => {
                        return;
                    }
                    Err(error) => assert!(
                        matches!(error.current_context(), SandboxError::NotFound { .. }),
                        "the sandbox is gone: {}",
                        error.current_context()
                    ),
                }
                let Some(sandboxes) = or_skip(
                    "e2e_cloudflare_restart",
                    SandboxProvider::list(&control).await,
                ) else {
                    return;
                };
                assert!(!sandboxes.iter().any(|info| info.id == id.to_string()));
                println!("The stopped sandbox stayed absent after restart.");
            }
            other => {
                panic!("EWE_SANDBOX_RESTART_STATE must be ready, recovered, or absent: {other}")
            }
        }
    });
}

/// A `Provider` starts a Cloudflare sandbox.
#[cfg(feature = "provider")]
#[test]
fn provider_e2e_cloudflare() {
    use foundation_deployment_platform::providers::Provider;
    use foundation_sandbox::providers::SandboxDeploymentProvider;

    if skip("provider_e2e_cloudflare") {
        return;
    }
    crate::pool::pool();
    let control: std::sync::Arc<dyn SandboxProvider> = std::sync::Arc::new(client(Some(&token())));
    let provider = SandboxDeploymentProvider::cloudflare(control);
    let handle = provider.launch(&container_spec()).expect("the launch");
    assert!(provider.is_running(&handle));
    provider.stop(&handle).expect("the stop");
    assert!(!provider.is_running(&handle));
}

#[cfg(feature = "artifacts")]
mod workload;

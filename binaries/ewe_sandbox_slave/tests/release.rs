//! Run commands and a declared service through the standalone guest executable.

#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use foundation_connectrpc::shared::transport::Transport;
use foundation_connectrpc::{
    ClientOptions, ConnectError, H1Transport, Request, RpcCtx, ServerStream,
};
use foundation_core::valtron::{block_on_future, initialize_pool};
use foundation_errstacks::ErrorTrace;
use foundation_netio::HttpClientBuilder;
use foundation_sandbox::shared::rpc::messages::{
    Empty, ExecEventKind, ExecEventMsg, ExecRequest, InfoRequest, PrepareRequest, PrepareResponse,
    ShutdownRequest, SlaveInfo, SlaveLimits,
};
use foundation_sandbox::shared::rpc::SlaveServiceClient;
use foundation_sandbox::shared::spec::{RootMode, RootSetup, RootSource};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("ewe-slave-{tag}-{}-{id}", std::process::id()));
        std::fs::create_dir_all(&path).expect("the temporary directory");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn join(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

struct SlaveProcess {
    child: Child,
    _directory: TempDir,
    caller: Caller,
}

impl SlaveProcess {
    fn start_packaged(program: &Path, manifest: &Path) -> Self {
        let directory = TempDir::new("release");
        let socket = directory.join("slave.sock");
        let child = Command::new(program)
            .args(["--listen", &format!("unix:{}", socket.display())])
            .args(["--plain-root", "/"])
            .arg("--service-manifest")
            .arg(manifest)
            .env("EWE_SANDBOX_SERVICE_TOKEN", "release-test-service-token")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("the packaged slave starts");
        let caller = Caller::connect(&socket);
        let slave = Self {
            child,
            _directory: directory,
            caller,
        };
        wait_until(|| slave.caller.info().is_ok(), Duration::from_secs(20));
        slave
    }

    fn wait(&mut self) -> i32 {
        let mut attempts = 0_usize;
        loop {
            if let Some(status) = self.child.try_wait().expect("the slave state") {
                return status.code().unwrap_or(-1);
            }
            attempts += 1;
            assert!(attempts < 1_000, "the slave did not end within 20 s");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn prepare(&self, request: &PrepareRequest) -> PrepareResponse {
        self.caller.prepare(request).expect("Prepare succeeds")
    }
}

impl Drop for SlaveProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct Caller {
    client: Arc<SlaveServiceClient>,
}

impl Caller {
    fn connect(socket: &Path) -> Self {
        let timeout = std::env::var("EWE_SANDBOX_TEST_RPC_TIMEOUT_SECONDS").map_or_else(
            |_| Duration::from_secs(60),
            |value| {
                let seconds = value
                    .parse::<std::num::NonZeroU64>()
                    .expect("EWE_SANDBOX_TEST_RPC_TIMEOUT_SECONDS is a positive integer");
                Duration::from_secs(seconds.get())
            },
        );
        let http = HttpClientBuilder::new()
            .unix_socket(socket)
            .read_timeout(timeout)
            .build();
        let transport: Arc<dyn Transport> = Arc::new(H1Transport::new(http));
        let client = SlaveServiceClient::new(
            transport,
            "http://slave.local",
            ClientOptions::new().with_codec("json"),
        )
        .expect("the client builds");
        Self {
            client: Arc::new(client),
        }
    }

    fn rpc_ctx() -> RpcCtx {
        RpcCtx::background().with_deadline(Duration::from_secs(60))
    }

    fn info(&self) -> Result<SlaveInfo, ErrorTrace<ConnectError>> {
        let client = Arc::clone(&self.client);
        block_on_future(async move {
            client
                .info(Self::rpc_ctx(), Request::new(InfoRequest {}))
                .await
        })
        .map(|response| response.msg)
    }

    fn prepare(
        &self,
        request: &PrepareRequest,
    ) -> Result<PrepareResponse, ErrorTrace<ConnectError>> {
        let client = Arc::clone(&self.client);
        let request = request.clone();
        block_on_future(async move { client.prepare(Self::rpc_ctx(), Request::new(request)).await })
            .map(|response| response.msg)
    }

    fn exec(
        &self,
        request: ExecRequest,
    ) -> Result<ServerStream<ExecEventMsg>, ErrorTrace<ConnectError>> {
        let client = Arc::clone(&self.client);
        block_on_future(async move { client.exec(Self::rpc_ctx(), Request::new(request)).await })
    }

    fn shutdown(&self, grace_ms: u32) -> Result<Empty, ErrorTrace<ConnectError>> {
        let client = Arc::clone(&self.client);
        block_on_future(async move {
            client
                .shutdown(Self::rpc_ctx(), Request::new(ShutdownRequest { grace_ms }))
                .await
        })
        .map(|response| response.msg)
    }
}

fn plain_prepare(workdir: &str) -> PrepareRequest {
    PrepareRequest {
        root: RootSetup {
            source: RootSource::Plain,
            mode: RootMode::Overlay,
        },
        workdir: workdir.to_string(),
        env: Vec::new(),
        mounts: Vec::new(),
        dns: Vec::new(),
        limits: SlaveLimits {
            chunk_bytes: 64 * 1024,
            max_exec_sessions: 128,
            output_drain_timeout_ms: 2_000,
            background_result_max_bytes: 1024 * 1024,
            background_result_retention_ms: 300_000,
            upload_idle_timeout_ms: 60_000,
            input_queue_bytes: 4 * 64 * 1024,
            input_pipe_bytes: 64 * 1024,
            max_message_bytes: 4 * 1024 * 1024,
            event_queue_len: 4,
            max_unpack_entries: 1_000_000,
            max_unpack_bytes: 16 * 1024 * 1024 * 1024,
            max_unpack_path_bytes: 4096,
        },
    }
}

fn exec_request(exec_id: &str, argv: &[&str]) -> ExecRequest {
    ExecRequest {
        background: false,
        exec_id: exec_id.to_string(),
        argv: argv.iter().map(|value| (*value).to_string()).collect(),
        env: Vec::new(),
        cwd: None,
        stdin: false,
        timeout_ms: None,
        user: None,
    }
}

fn drain(stream: ServerStream<ExecEventMsg>) -> Vec<ExecEventMsg> {
    block_on_future(async move {
        let mut stream = stream;
        let mut events = Vec::new();
        while let Some(event) = stream.receive().await.expect("a stream event") {
            events.push(event);
        }
        events
    })
}

fn stdout_of(events: &[ExecEventMsg]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for event in events {
        if let ExecEventKind::Stdout { data } = &event.event {
            bytes.extend_from_slice(data);
        }
    }
    bytes
}

fn exit_of(events: &[ExecEventMsg]) -> (Option<i32>, Option<i32>) {
    let last = events.last().expect("an Exit event");
    match &last.event {
        ExecEventKind::Exit { code, signal } => {
            assert_eq!(
                events
                    .iter()
                    .filter(|event| matches!(event.event, ExecEventKind::Exit { .. }))
                    .count(),
                1,
                "one Exit event"
            );
            (*code, *signal)
        }
        other => panic!("the last event is not Exit: {other:?}"),
    }
}

fn wait_until(mut condition: impl FnMut() -> bool, timeout: Duration) {
    let attempts = usize::try_from(timeout.as_millis() / 10 + 1).unwrap_or(usize::MAX);
    for _ in 0..attempts {
        if condition() {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(condition(), "the condition did not hold within {timeout:?}");
}

#[test]
fn packaged_slave_runs_commands_and_declared_services() {
    let _pool = initialize_pool(7, Some(4));
    let program = std::env::var_os("EWE_STANDALONE_SLAVE").map_or_else(
        || PathBuf::from(env!("CARGO_BIN_EXE_ewe_sandbox_slave")),
        PathBuf::from,
    );
    let work = TempDir::new("release-service");
    let manifest = work.join("services.json");
    std::fs::write(
        &manifest,
        r#"{
          "manifest_version": 2,
          "entries": [{"services": [{
            "name": "release-check",
            "command": ["/bin/sh", "-c", "printf ready > service-ready"],
            "endpoints": [{"kind": "tcp", "address": "127.0.0.1:7443"}],
            "restart": "never"
          }]}]
        }"#,
    )
    .expect("write the service manifest");

    let mut slave = SlaveProcess::start_packaged(&program, &manifest);
    let info = slave.caller.info().expect("read the guest information");
    assert!(!info.prepared);
    slave.prepare(&plain_prepare(
        work.path().to_str().expect("UTF-8 work directory"),
    ));
    let marker = work.join("service-ready");
    wait_until(
        || std::fs::read(&marker).is_ok_and(|bytes| bytes == b"ready"),
        Duration::from_secs(5),
    );
    assert_eq!(
        std::fs::read(marker).expect("read the service marker"),
        b"ready"
    );
    let events = drain(
        slave
            .caller
            .exec(exec_request(
                "0000000000000001",
                &["/bin/echo", "released slave"],
            ))
            .expect("the command starts"),
    );
    assert_eq!(stdout_of(&events), b"released slave\n");
    assert_eq!(exit_of(&events), (Some(0), None));
    slave.caller.shutdown(0).expect("stop the packaged slave");
    assert_eq!(slave.wait(), 0);
}

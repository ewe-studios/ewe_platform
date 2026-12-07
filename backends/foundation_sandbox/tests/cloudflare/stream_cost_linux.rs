//! Run the control-plane stream cap against the real Linux slave.

use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use foundation_connectrpc::{EndStreamResponse, Envelope};
use foundation_netio::{DynNetClient, HttpClientBuilder, PreparedRequestBuilder};
use foundation_sandbox::shared::cloudflare::testing::{
    control_exec_request_with_argv, FakeContainer,
};
use foundation_sandbox::shared::cloudflare::{ContainerApi, ContainerStart};
use foundation_sandbox::shared::command::{Command, ExitStatus};
use foundation_sandbox::shared::container::{PortError, PortRequest, PortResponse};
use foundation_sandbox::shared::error::{SandboxError, SandboxResult};
use foundation_sandbox::shared::rpc::messages::{ExecEventKind, ExecEventMsg};
use foundation_sandbox::shared::BoxFuture;
use futures::StreamExt as _;

use super::support::{block_on, planner, spec, Harness};
use crate::slave::support::{hex, process_exists, wait_until, SlaveProcess, TempDir};

/// Replace the fixture port with an actual local slave listener.
struct SlavePort {
    container: Arc<FakeContainer>,
    client: DynNetClient,
}

impl ContainerApi for SlavePort {
    fn running(&self) -> bool {
        self.container.running()
    }

    fn start(&self, options: ContainerStart) -> SandboxResult<()> {
        self.container.start(options)
    }

    fn destroy(&self) -> BoxFuture<'_, SandboxResult<()>> {
        self.container.destroy()
    }

    fn signal(&self, signal: i32) -> SandboxResult<()> {
        self.container.signal(signal)
    }

    fn wait_for_exit(&self) -> BoxFuture<'_, SandboxResult<()>> {
        self.container.wait_for_exit()
    }

    fn fetch(
        &self,
        _port: u16,
        request: PortRequest,
    ) -> BoxFuture<'_, Result<PortResponse, PortError>> {
        Box::pin(async move {
            assert_eq!(request.method, "POST");
            let shutdown = request.path.ends_with("/Shutdown");
            let url = format!("http://slave.local{}", request.path);
            let mut builder = PreparedRequestBuilder::post(&url)
                .map_err(|error| PortError::Other(error.to_string()))?;
            for (name, value) in request.headers {
                builder.set_header(name, value);
            }
            let response = self
                .client
                .send_async(builder.body_bytes(request.body).build())
                .await
                .map_err(|error| PortError::Other(error.to_string()))?;
            let (status, headers, body) = response.into_async_parts();
            let status = u16::try_from(usize::from(status)).expect("HTTP response status");
            if shutdown && (200..300).contains(&status) {
                self.container.exit();
            }
            let headers = headers
                .into_iter()
                .flat_map(|(name, values)| {
                    values
                        .into_iter()
                        .map(move |value| (name.to_string(), value))
                })
                .collect();
            let body = body.map(|item| {
                item.map_err(|error| {
                    SandboxError::Io {
                        op: "read the Linux slave response".to_string(),
                        message: error.to_string(),
                    }
                    .into()
                })
            });
            Ok(PortResponse {
                status,
                headers,
                body: Box::pin(body),
            })
        })
    }
}

#[test]
fn stream_cap_kills_program() {
    let slave = SlaveProcess::start("stream-cap", None, 4);
    let work = TempDir::new("stream-cap-work");
    let mut app = Harness::new_simulated(124);
    app.host.container = Arc::new(SlavePort {
        container: Arc::clone(&app.container),
        client: HttpClientBuilder::new()
            .unix_socket(slave.socket_path())
            .build(),
    });
    let control = planner(&app, Some(app.id()));
    let mut request = spec();
    request.workdir = work
        .path()
        .to_str()
        .expect("a UTF-8 work directory")
        .to_string();
    let sandbox = block_on(control.sandboxes().create(request)).expect("start the real slave");
    let mut response = block_on(control.handle(control_exec_request_with_argv(
        &app.id(),
        &hex(31),
        false,
        &["/bin/sleep", "60"],
    )));
    assert_eq!(response.status, 200);
    let header = block_on(response.body.next())
        .expect("the start frame")
        .expect("valid frame bytes");
    let (start, _) = Envelope::decode(&Bytes::from(header)).expect("the start frame decodes");
    let started: ExecEventMsg = serde_json::from_slice(&start.data).expect("a command event");
    let ExecEventKind::Started { pid } = started.event else {
        panic!("the first command event must identify the Linux process");
    };
    assert!(
        process_exists(pid),
        "the Linux process exists before the cap"
    );

    app.clock.advance(app.host.config.stream_max_duration);
    let final_frame = block_on(response.body.next())
        .expect("the deadline frame")
        .expect("valid frame bytes");
    let (end, _) = Envelope::decode(&Bytes::from(final_frame)).expect("the deadline frame decodes");
    assert!(end.is_end_stream());
    let trailer: EndStreamResponse = serde_json::from_slice(&end.data).expect("a Connect trailer");
    assert_eq!(
        trailer.error.expect("a deadline error").code,
        "deadline_exceeded"
    );
    assert!(block_on(response.body.next()).is_none());
    wait_until(|| !process_exists(pid), Duration::from_secs(3));

    let output = block_on(sandbox.run(Command::new(["/bin/true"]))).expect("another command runs");
    assert_eq!(output.status, ExitStatus::code(0));
    assert!(app.container.is_running());
    block_on(sandbox.stop()).expect("stop the sandbox");
}

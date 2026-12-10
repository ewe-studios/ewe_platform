//! The tests of the container port transport.

use std::sync::Arc;
use std::time::Duration;

use foundation_sandbox::shared::BoxFuture;
use foundation_sandbox::shared::cloudflare::testing::transport_round_trip;
use foundation_sandbox::shared::cloudflare::transport::{ContainerPortTransport, PortSource};
use foundation_sandbox::shared::cloudflare::{PortError, PortRequest, PortResponse};
use foundation_sandbox::shared::control::SlaveClient;
use foundation_sandbox::shared::error::SandboxError;

use super::support::{self, Harness, block_on};

/// A port that never answers.
struct Never;

impl PortSource for Never {
    fn fetch(
        &self,
        _ctx: &foundation_context::Ctx,
        _request: PortRequest,
    ) -> BoxFuture<'_, Result<PortResponse, PortError>> {
        Box::pin(std::future::pending())
    }
}

#[test]
fn transport_refuses_request_streaming() {
    let h = Harness::new(50, true, false);
    let container: Arc<dyn foundation_sandbox::shared::cloudflare::ContainerApi> =
        h.container.clone();
    let transport =
        ContainerPortTransport::over_container(container, 1024, &foundation_context::Ctx::host());
    assert!(!transport.accepts_request_stream());
}

#[test]
fn transport_streams_response() {
    let h = Harness::new(51, true, false);
    let chunks = 10;
    let body: foundation_sandbox::shared::BoxByteStream = Box::pin(futures::stream::iter(
        (0..chunks).map(|_| Ok(vec![1_u8; 1024 * 1024])),
    ));
    h.container.set_raw_response(PortResponse {
        status: 200,
        headers: vec![(
            "content-type".to_string(),
            "application/octet-stream".to_string(),
        )],
        body,
    });
    let container: Arc<dyn foundation_sandbox::shared::cloudflare::ContainerApi> =
        h.container.clone();
    let transport =
        ContainerPortTransport::over_container(container, 8080, &foundation_context::Ctx::host());
    let (status, lengths) =
        transport_round_trip(&transport, "/large", Vec::new()).expect("the exchange works");
    assert_eq!(status, 200);
    assert!(lengths.len() >= chunks, "{lengths:?}");
    assert_eq!(lengths.iter().sum::<usize>(), chunks * 1024 * 1024);
}

#[test]
fn port_call_times_out() {
    // The typed client enforces `rpc_timeout` with the host clock; the port
    // fetch never answers. The deadline must drop the exchange and fail the
    // call instead of waiting forever.
    let ctx = foundation_context::Ctx::host();
    let limits = support::limits().with_rpc_timeout(Duration::from_millis(50));
    let transport = ContainerPortTransport::new(Arc::new(Never), &foundation_context::Ctx::host());
    let client = SlaveClient::new(ctx, Arc::new(transport), limits.clone()).expect("client");
    let error = block_on(client.info(limits.rpc_timeout)).expect_err("the call times out");
    assert!(
        matches!(
            error.current_context(),
            SandboxError::Rpc { code, .. } if code == "deadline_exceeded"
        ) || matches!(error.current_context(), SandboxError::ApiTimeout { .. }),
        "unexpected error: {error:?}"
    );
}

#[test]
fn direct_cloudflare_stream_preserves_a_typed_terminal_error() {
    use foundation_connectrpc::{EndStreamResponse, WireError, WireErrorDetail};
    use foundation_sandbox::shared::cloudflare::exec::ConnectFrames;
    use foundation_sandbox::shared::error::SlaveErrorCode;
    use futures::StreamExt;

    let original = SandboxError::SlaveError {
        code: SlaveErrorCode::NotFound,
        message: "the file is missing".to_string(),
        errno: Some(2),
    };
    let error = original.to_connect(1000);
    let response = EndStreamResponse {
        error: Some(WireError {
            code: error.code().as_str().to_string(),
            message: Some(error.message().to_string()),
            details: Some(
                error
                    .details()
                    .iter()
                    .map(WireErrorDetail::from_detail)
                    .collect(),
            ),
        }),
        metadata: None,
    };
    let payload = serde_json::to_vec(&response).expect("encode the terminal response");
    let mut frame = vec![0x02];
    let length = u32::try_from(payload.len()).expect("the frame length");
    frame.extend_from_slice(&length.to_be_bytes());
    frame.extend_from_slice(&payload);
    let mut stream = ConnectFrames::new(Box::pin(futures::stream::iter([
        Ok(frame[..9].to_vec()),
        Ok(frame[9..].to_vec()),
    ])));
    let error = block_on(stream.next())
        .expect("the terminal frame")
        .expect_err("the missing file");
    assert_eq!(error.current_context(), &original);
    assert!(block_on(stream.next()).is_none());
}

//! Acceptance specifications for `StreamHttpAdapter`, `NativeStreamServer`, `StreamClientBuilder`,
//! `FileVfs` persistence, and host configuration validation.

use super::valtron;
#[cfg(feature = "native-file-vfs")]
use crate::infra::TestTempDir;
use crate::infra::{connectrpc_read_bytes, AdapterHarness, StreamWsTestClient};
use core::future::Future;
use core::ops::{Deref, DerefMut};
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_durables::streams::client::StreamClientBuilder;
use foundation_durables::streams::core::{
    DurableLimits, ReadMode, StreamHostError, StreamHttpResponse, StreamName, StreamServerConfig,
    DEFAULT_STREAM_ROUTE_PREFIX, DEFAULT_STREAM_WS_PATH,
};
use foundation_durables::streams::native::{
    NativeProtocolMode, NativeStreamServer, NativeStreamServerConfig, NativeStreamServerHandle,
};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

/// Domain-Specific Language (DSL) fixture for [`StreamHttpAdapter`] scenarios.
#[derive(Default)]
pub struct HttpAdapterDsl {
    harness: Option<AdapterHarness>,
    healthz_resp: Option<StreamHttpResponse>,
    options_resp: Option<StreamHttpResponse>,
    put_resp: Option<StreamHttpResponse>,
    post_resp: Option<StreamHttpResponse>,
    get_resp: Option<StreamHttpResponse>,
    not_modified_resp: Option<StreamHttpResponse>,
    head_resp: Option<StreamHttpResponse>,
    delete_resp: Option<StreamHttpResponse>,
    head_after_delete_resp: Option<StreamHttpResponse>,
    seq_conflict_resp: Option<StreamHttpResponse>,
    oversized_resp: Option<StreamHttpResponse>,
    post_close_resp: Option<StreamHttpResponse>,
    sse_resp: Option<StreamHttpResponse>,
}

/// Async fixture wrapper for [`HttpAdapterDsl`].
pub struct HttpAdapterFixture {
    dsl: HttpAdapterDsl,
}

impl AsyncFixture for HttpAdapterFixture {
    type ProtocolDriver = HttpAdapterDsl;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: HttpAdapterDsl::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for [`StreamHttpAdapter`].
pub struct HttpAdapterSpec<'a> {
    dsl: &'a mut HttpAdapterDsl,
}

impl Deref for HttpAdapterSpec<'_> {
    type Target = HttpAdapterDsl;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for HttpAdapterSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

impl HttpAdapterDsl {
    fn harness(&self) -> &AdapterHarness {
        self.harness.as_ref().expect("adapter harness configured")
    }

    fn given_stream_http_adapter_with_default_prefix(&mut self) {
        self.harness = Some(AdapterHarness::with_route_prefix(
            DEFAULT_STREAM_ROUTE_PREFIX,
        ));
    }

    fn given_stream_http_adapter_with_64_byte_body_limit(&mut self) {
        self.harness = Some(AdapterHarness::with_max_body_bytes(64));
    }

    async fn given_open_binary_stream_with_one_chunk(&mut self) {
        self.harness = Some(AdapterHarness::with_route_prefix(
            DEFAULT_STREAM_ROUTE_PREFIX,
        ));
        let put = self
            .harness()
            .request(
                "PUT",
                "/v1/streams/bin",
                None,
                vec![("content-type", "application/octet-stream")],
                Vec::new(),
            )
            .await;
        assert_eq!(put.status, 201);
        let post = self
            .harness()
            .request(
                "POST",
                "/v1/streams/bin",
                None,
                vec![("content-type", "application/octet-stream")],
                vec![0xDE, 0xAD, 0xBE, 0xEF],
            )
            .await;
        assert_eq!(post.status, 200);
    }

    async fn when_caller_runs_full_json_stream_lifecycle(&mut self) {
        self.healthz_resp = Some(
            self.harness()
                .request("GET", "/healthz", None, Vec::new(), Vec::new())
                .await,
        );
        self.options_resp = Some(
            self.harness()
                .request(
                    "OPTIONS",
                    "/v1/streams/events",
                    None,
                    Vec::new(),
                    Vec::new(),
                )
                .await,
        );
        self.put_resp = Some(
            self.harness()
                .request(
                    "PUT",
                    "/v1/streams/events",
                    None,
                    vec![("content-type", "application/json")],
                    Vec::new(),
                )
                .await,
        );
        self.post_resp = Some(
            self.harness()
                .request(
                    "POST",
                    "/v1/streams/events",
                    None,
                    vec![("content-type", "application/json"), ("stream-seq", "0001")],
                    br#"{"id":1}"#.to_vec(),
                )
                .await,
        );
        let get = self
            .harness()
            .request(
                "GET",
                "/v1/streams/events",
                Some("offset=-1"),
                Vec::new(),
                Vec::new(),
            )
            .await;
        let etag_value = get.header("etag").unwrap_or_default().to_owned();
        self.get_resp = Some(get);

        self.not_modified_resp = Some(
            self.harness()
                .request(
                    "GET",
                    "/v1/streams/events",
                    Some("offset=-1"),
                    vec![("if-none-match", etag_value.as_str())],
                    Vec::new(),
                )
                .await,
        );
        self.head_resp = Some(
            self.harness()
                .request("HEAD", "/v1/streams/events", None, Vec::new(), Vec::new())
                .await,
        );
        self.delete_resp = Some(
            self.harness()
                .request("DELETE", "/v1/streams/events", None, Vec::new(), Vec::new())
                .await,
        );
        self.head_after_delete_resp = Some(
            self.harness()
                .request("HEAD", "/v1/streams/events", None, Vec::new(), Vec::new())
                .await,
        );
    }

    fn then_put_post_get_head_delete_options_and_healthz_match_protocol(&self) {
        let healthz = self.healthz_resp.as_ref().expect("healthz response");
        assert_eq!(healthz.status, 200);
        let healthz_json: serde_json::Value =
            serde_json::from_slice(&healthz.body).expect("healthz JSON body");
        assert_eq!(healthz_json["status"], "ok");

        let options = self.options_resp.as_ref().expect("options response");
        assert_eq!(options.status, 204);
        assert_eq!(options.header("access-control-allow-origin"), Some("*"));

        let put = self.put_resp.as_ref().expect("put response");
        assert_eq!(put.status, 201);
        assert_eq!(put.header("location"), Some("/v1/streams/events"));
        let put_offset = put.header("stream-next-offset").expect("put next offset");

        let post = self.post_resp.as_ref().expect("post response");
        assert_eq!(post.status, 200);
        let post_offset = post.header("stream-next-offset").expect("post next offset");
        assert_ne!(post_offset, put_offset);

        let get = self.get_resp.as_ref().expect("get response");
        assert_eq!(get.status, 200);
        assert_eq!(
            std::str::from_utf8(&get.body).expect("utf8 json body"),
            r#"[{"id":1}]"#
        );
        assert!(get.header("etag").is_some());
        assert_eq!(get.header("stream-up-to-date"), Some("true"));

        let not_modified = self.not_modified_resp.as_ref().expect("304 response");
        assert_eq!(not_modified.status, 304);

        let head = self.head_resp.as_ref().expect("head response");
        assert_eq!(head.status, 200);
        assert_eq!(head.body, [] as [u8; 0]);
        assert_eq!(head.header("stream-next-offset"), Some(post_offset));

        let delete = self.delete_resp.as_ref().expect("delete response");
        assert_eq!(delete.status, 204);

        let head_after = self
            .head_after_delete_resp
            .as_ref()
            .expect("head after delete response");
        assert_eq!(head_after.status, 404);
        assert_eq!(head_after.header("x-error-kind"), Some("not_found"));
    }

    async fn when_caller_violates_seq_body_limit_and_close_rules(&mut self) {
        let put = self
            .harness()
            .request(
                "PUT",
                "/v1/streams/guarded",
                None,
                vec![("content-type", "text/plain")],
                Vec::new(),
            )
            .await;
        assert_eq!(put.status, 201);

        let first = self
            .harness()
            .request(
                "POST",
                "/v1/streams/guarded",
                None,
                vec![("content-type", "text/plain"), ("stream-seq", "0010")],
                b"ok".to_vec(),
            )
            .await;
        assert_eq!(first.status, 200);

        self.seq_conflict_resp = Some(
            self.harness()
                .request(
                    "POST",
                    "/v1/streams/guarded",
                    None,
                    vec![("content-type", "text/plain"), ("stream-seq", "0010")],
                    b"dup".to_vec(),
                )
                .await,
        );

        self.oversized_resp = Some(
            self.harness()
                .request(
                    "POST",
                    "/v1/streams/guarded",
                    None,
                    vec![("content-type", "text/plain")],
                    vec![b'x'; 65],
                )
                .await,
        );

        let close = self
            .harness()
            .request(
                "POST",
                "/v1/streams/guarded",
                None,
                vec![("stream-closed", "true")],
                Vec::new(),
            )
            .await;
        assert!(close.status == 200 || close.status == 204);

        self.post_close_resp = Some(
            self.harness()
                .request(
                    "POST",
                    "/v1/streams/guarded",
                    None,
                    vec![("content-type", "text/plain")],
                    b"late".to_vec(),
                )
                .await,
        );
    }

    fn then_adapter_rejects_seq_conflict_oversized_body_and_closed_append(&self) {
        let seq = self.seq_conflict_resp.as_ref().expect("seq conflict resp");
        assert_eq!(seq.status, 409);
        assert_eq!(seq.header("x-error-kind"), Some("stream_seq_conflict"));

        let oversized = self.oversized_resp.as_ref().expect("oversized resp");
        assert_eq!(oversized.status, 413);
        assert_eq!(oversized.header("x-error-kind"), Some("payload_too_large"));

        let closed = self.post_close_resp.as_ref().expect("post close resp");
        assert_eq!(closed.status, 409);
        assert_eq!(closed.header("x-error-kind"), Some("closed"));
        assert_eq!(closed.header("stream-closed"), Some("true"));
    }

    async fn when_caller_requests_sse_catch_up(&mut self) {
        self.sse_resp = Some(
            self.harness()
                .request(
                    "GET",
                    "/v1/streams/bin",
                    Some("offset=-1&live=sse"),
                    Vec::new(),
                    Vec::new(),
                )
                .await,
        );
    }

    fn then_adapter_returns_base64_sse_data_and_control_frames(&self) {
        let resp = self.sse_resp.as_ref().expect("sse response");
        assert_eq!(resp.status, 200);
        assert_eq!(resp.header("content-type"), Some("text/event-stream"));
        assert_eq!(resp.header("stream-sse-data-encoding"), Some("base64"));
        let body = std::str::from_utf8(&resp.body).expect("utf8 sse body");
        assert!(body.contains("event: data"));
        assert!(body.contains("event: control"));
    }
}

#[specification(tests = http_adapter_cases, async_fixture)]
impl<'a> HttpAdapterSpec<'a> {
    pub(crate) fn new(fixture: &'a mut HttpAdapterFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn stream_http_adapter_serves_full_rest_lifecycle(&mut self) {
        self.given_stream_http_adapter_with_default_prefix();
        self.when_caller_runs_full_json_stream_lifecycle().await;
        self.then_put_post_get_head_delete_options_and_healthz_match_protocol();
    }

    #[scenario]
    #[valtron::test]
    pub async fn stream_http_adapter_enforces_seq_body_limit_and_closed_rules(&mut self) {
        self.given_stream_http_adapter_with_64_byte_body_limit();
        self.when_caller_violates_seq_body_limit_and_close_rules()
            .await;
        self.then_adapter_rejects_seq_conflict_oversized_body_and_closed_append();
    }

    #[scenario]
    #[valtron::test]
    pub async fn stream_http_adapter_serves_binary_sse_catch_up(&mut self) {
        self.given_open_binary_stream_with_one_chunk().await;
        self.when_caller_requests_sse_catch_up().await;
        self.then_adapter_returns_base64_sse_data_and_control_frames();
    }
}

http_adapter_cases!(stream_http_adapter, HttpAdapterFixture);

/// DSL fixture for [`NativeStreamServer`] and [`StreamClientBuilder`] scenarios.
#[derive(Default)]
pub struct NativeStreamDsl {
    handle: Option<NativeStreamServerHandle>,
    rpc_read_bytes: Vec<u8>,
    http_read_bytes: Vec<u8>,
    http_up_to_date: bool,
    head_status: u16,
    sse_received_bytes: Vec<u8>,
    valid_config_ok: bool,
    invalid_config_errors: Vec<StreamHostError>,
}

/// Async fixture wrapper for [`NativeStreamDsl`].
pub struct NativeStreamFixture {
    dsl: NativeStreamDsl,
}

impl AsyncFixture for NativeStreamFixture {
    type ProtocolDriver = NativeStreamDsl;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: NativeStreamDsl::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(mut self) -> impl Future<Output = ()> {
        if let Some(handle) = self.dsl.handle.take() {
            handle.shutdown();
        }
        core::future::ready(())
    }
}

/// Executable specification for [`NativeStreamServer`] and [`StreamClientBuilder`].
pub struct NativeStreamSpec<'a> {
    dsl: &'a mut NativeStreamDsl,
}

impl Deref for NativeStreamSpec<'_> {
    type Target = NativeStreamDsl;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for NativeStreamSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

impl NativeStreamDsl {
    fn given_native_stream_server_with_memory_vfs(&mut self) {
        let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0);
        let handle = NativeStreamServer::builder()
            .with_bind_addr(addr)
            .with_protocol(NativeProtocolMode::Http1)
            .with_memory_vfs()
            .start()
            .expect("start NativeStreamServer");
        self.handle = Some(handle);
    }

    async fn when_http_connectrpc_and_websocket_share_one_stream(&mut self) {
        let handle = self.handle.as_ref().expect("running server handle");
        let client = StreamClientBuilder::new(handle.streams_url()).build();
        let orders = StreamName::parse("orders").expect("valid stream name");
        let stream = client.stream(&orders);

        stream
            .create(Some("text/plain"), None, None, false, Vec::new())
            .await
            .expect("HTTP create orders");
        stream
            .append(b"hello".to_vec(), Some("text/plain"), None, None, false)
            .await
            .expect("HTTP append hello");

        self.rpc_read_bytes = connectrpc_read_bytes(&handle.base_url(), "orders").await;

        let mut ws = StreamWsTestClient::connect(handle.tcp_addr(), DEFAULT_STREAM_WS_PATH);
        let ws_reply = ws.append("orders", "text/plain", b" world").await;
        assert_eq!(ws_reply["ok"].as_bool(), Some(true));
        ws.close();

        let read = stream.read().send().await.expect("HTTP read orders");
        self.http_read_bytes = read
            .chunks
            .into_iter()
            .flat_map(|chunk| chunk.data)
            .collect();
        self.http_up_to_date = read.up_to_date;

        drop(stream);
        drop(client);
        if let Some(running) = self.handle.take() {
            running.shutdown();
        }
    }

    fn then_all_protocols_observe_same_stream_without_prefix_leak(&self) {
        assert_eq!(self.rpc_read_bytes, b"hello");
        assert_eq!(self.http_read_bytes, b"hello world");
        assert!(self.http_up_to_date);
        assert!(self.handle.is_none());
    }

    async fn when_unified_client_runs_crud_and_sse(&mut self) {
        let handle = self.handle.as_ref().expect("running server handle");
        let client = StreamClientBuilder::new(handle.streams_url()).build();
        let feed = StreamName::parse("feed").expect("valid stream name");
        let stream = client.stream(&feed);

        stream
            .create(Some("text/plain"), None, None, false, Vec::new())
            .await
            .expect("create feed");
        stream
            .append(b"chunk-one".to_vec(), Some("text/plain"), None, None, false)
            .await
            .expect("append chunk-one");

        let head = stream.head().await.expect("head feed");
        self.head_status = head.status;

        let read = stream.read().send().await.expect("catch-up read");
        self.http_read_bytes = read
            .chunks
            .into_iter()
            .flat_map(|chunk| chunk.data)
            .collect();
        self.http_up_to_date = read.up_to_date;

        let mut sse = stream
            .read()
            .mode(ReadMode::Sse)
            .open_sse()
            .await
            .expect("open SSE stream");
        while let Some(chunk) = sse.next().await.expect("SSE chunk") {
            if chunk.data.is_empty() {
                break;
            }
            self.sse_received_bytes.extend_from_slice(&chunk.data);
        }
    }

    fn then_unified_client_reads_head_catch_up_and_sse(&self) {
        assert_eq!(self.head_status, 200);
        assert_eq!(self.http_read_bytes, b"chunk-one");
        assert!(self.http_up_to_date);
        assert_eq!(self.sse_received_bytes, b"chunk-one");
    }

    fn given_valid_and_invalid_stream_server_configs(&mut self) {
        self.valid_config_ok = false;
        self.invalid_config_errors.clear();
    }

    fn when_configs_are_validated(&mut self) {
        let valid = NativeStreamServerConfig::default();
        self.valid_config_ok = valid.validate().is_ok();

        let zero_body = StreamServerConfig::default()
            .with_limits(DurableLimits::default().with_max_body_bytes(0));
        if let Err(err) = zero_body.validate() {
            self.invalid_config_errors.push(err);
        }

        let zero_sse = StreamServerConfig::default().with_max_sse_response_bytes(0);
        if let Err(err) = zero_sse.validate() {
            self.invalid_config_errors.push(err);
        }

        let bad_prefix = StreamServerConfig::default().with_route_prefix("v1/streams");
        if let Err(err) = bad_prefix.validate() {
            self.invalid_config_errors.push(err);
        }

        let bad_ws = StreamServerConfig::default().with_ws_path("ws");
        if let Err(err) = bad_ws.validate() {
            self.invalid_config_errors.push(err);
        }
    }

    fn then_valid_config_passes_and_invalid_configs_return_errors(&self) {
        assert!(self.valid_config_ok);
        assert_eq!(self.invalid_config_errors.len(), 4);
        assert!(self
            .invalid_config_errors
            .iter()
            .all(|err| matches!(err, StreamHostError::InvalidConfig(_))));
    }
}

#[specification(tests = native_stream_cases, async_fixture)]
impl<'a> NativeStreamSpec<'a> {
    pub(crate) fn new(fixture: &'a mut NativeStreamFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn native_stream_server_shares_store_across_http_connectrpc_and_ws(&mut self) {
        self.given_native_stream_server_with_memory_vfs();
        self.when_http_connectrpc_and_websocket_share_one_stream()
            .await;
        self.then_all_protocols_observe_same_stream_without_prefix_leak();
    }

    #[scenario]
    #[valtron::test]
    pub async fn stream_client_builder_serves_crud_catch_up_and_sse(&mut self) {
        self.given_native_stream_server_with_memory_vfs();
        self.when_unified_client_runs_crud_and_sse().await;
        self.then_unified_client_reads_head_catch_up_and_sse();
    }

    #[scenario]
    #[valtron::test]
    #[allow(clippy::unused_async)]
    pub async fn stream_server_config_validates_limits_and_paths(&mut self) {
        self.given_valid_and_invalid_stream_server_configs();
        self.when_configs_are_validated();
        self.then_valid_config_passes_and_invalid_configs_return_errors();
    }
}

native_stream_cases!(native_stream_server, NativeStreamFixture);

#[cfg(feature = "native-file-vfs")]
mod file_vfs_persistence {
    use super::{
        valtron, AsyncFixture, Deref, DerefMut, Future, IpAddr, Ipv4Addr, NativeProtocolMode,
        NativeStreamServer, SocketAddr, StreamClientBuilder, StreamName, TestTempDir,
    };
    use ewe_specs::{scenario, specification};

    /// DSL fixture verifying `FileVfs` persistence across [`NativeStreamServer`] restarts.
    #[derive(Default)]
    pub struct FileVfsDsl {
        dir: Option<TestTempDir>,
        read_after_restart: Vec<u8>,
    }

    /// Async fixture wrapper for [`FileVfsDsl`].
    pub struct FileVfsFixture {
        dsl: FileVfsDsl,
    }

    impl AsyncFixture for FileVfsFixture {
        type ProtocolDriver = FileVfsDsl;

        fn setup() -> impl Future<Output = Self> {
            core::future::ready(Self {
                dsl: FileVfsDsl::default(),
            })
        }

        fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
            &mut self.dsl
        }

        fn shutdown(self) -> impl Future<Output = ()> {
            core::future::ready(())
        }
    }

    /// Executable specification for `FileVfs` persistence.
    pub struct FileVfsSpec<'a> {
        dsl: &'a mut FileVfsDsl,
    }

    impl Deref for FileVfsSpec<'_> {
        type Target = FileVfsDsl;

        fn deref(&self) -> &Self::Target {
            self.dsl
        }
    }

    impl DerefMut for FileVfsSpec<'_> {
        fn deref_mut(&mut self) -> &mut Self::Target {
            self.dsl
        }
    }

    impl FileVfsDsl {
        fn given_temp_directory_for_file_vfs(&mut self) {
            self.dir = Some(TestTempDir::new("file_vfs"));
        }

        async fn when_server_writes_stream_restarts_and_reads_back(&mut self) {
            let root = self.dir.as_ref().expect("temp dir").path().to_path_buf();
            let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0);

            let first = NativeStreamServer::builder()
                .with_bind_addr(addr)
                .with_protocol(NativeProtocolMode::Http1)
                .with_file_vfs(&root)
                .expect("configure FileVfs")
                .start()
                .expect("start first FileVfs server");

            let client1 = StreamClientBuilder::new(first.streams_url()).build();
            let persisted = StreamName::parse("persisted").expect("valid stream name");
            let stream1 = client1.stream(&persisted);
            stream1
                .create(Some("text/plain"), None, None, false, Vec::new())
                .await
                .expect("create persisted stream");
            stream1
                .append(
                    b"durable-bytes".to_vec(),
                    Some("text/plain"),
                    None,
                    None,
                    false,
                )
                .await
                .expect("append durable-bytes");
            first.shutdown();

            let second = NativeStreamServer::builder()
                .with_bind_addr(addr)
                .with_protocol(NativeProtocolMode::Http1)
                .with_file_vfs(&root)
                .expect("reopen FileVfs")
                .start()
                .expect("start restarted FileVfs server");

            let client2 = StreamClientBuilder::new(second.streams_url()).build();
            let read = client2
                .stream(&persisted)
                .read()
                .send()
                .await
                .expect("read after restart");
            self.read_after_restart = read
                .chunks
                .into_iter()
                .flat_map(|chunk| chunk.data)
                .collect();
            second.shutdown();
        }

        fn then_persisted_bytes_survive_server_restart(&self) {
            assert_eq!(self.read_after_restart, b"durable-bytes");
        }
    }

    #[specification(tests = file_vfs_cases, async_fixture)]
    impl<'a> FileVfsSpec<'a> {
        pub(crate) fn new(fixture: &'a mut FileVfsFixture) -> Self {
            Self {
                dsl: &mut fixture.dsl,
            }
        }

        #[scenario]
        #[valtron::test]
        pub async fn native_stream_server_persists_data_with_file_vfs_across_restart(&mut self) {
            self.given_temp_directory_for_file_vfs();
            self.when_server_writes_stream_restarts_and_reads_back()
                .await;
            self.then_persisted_bytes_survive_server_restart();
        }
    }

    file_vfs_cases!(native_file_vfs, FileVfsFixture);
}

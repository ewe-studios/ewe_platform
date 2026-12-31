# Durable Streams and Cloudflare Workers

This guide explains how Durable Streams work across native servers and Cloudflare Workers, including live client subscriptions over Server-Sent Events (SSE) and WebSocket (WS).

## Glossary

| Short Form | Full Term |
| --- | --- |
| API | Application Programming Interface |
| CDN | Content Delivery Network |
| DO | Durable Object |
| HTTP | Hypertext Transfer Protocol |
| JSON | JavaScript Object Notation |
| RPC | Remote Procedure Call |
| SQL | Structured Query Language |
| SSE | Server-Sent Events |
| TCP | Transmission Control Protocol |
| TLS | Transport Layer Security |
| URL | Uniform Resource Locator |
| VFS | Virtual File System |
| Wasm | WebAssembly |
| WS | WebSocket |

## 1. How Durable Streams Work

Durable Streams provide append-only, byte-exact or JSON-framed event logs with resumable offsets, monotonic writer sequencing, and live tailing.

### Core Primitives

- `DurableService`: Transport-neutral protocol service that wraps a `DurableStream` driver and enforces `DurableLimits`.
- `DurableLimits`: Configuration struct with `page_bytes` (default 1 MiB), `page_chunks` (default 256), `long_poll_timeout_ms` (default 30 seconds), `sse_lifetime_ms` (default 60 seconds), and `max_body_bytes` (default 8 MiB).
- `StreamSeq`: Opaque, byte-lexicographically ordered writer sequence that prevents stale or out-of-order writes.
- `ReadFrom` and `ReadLimit`: Bounded read controls starting at `ReadFrom::Start`, `ReadFrom::Offset(StreamOffset)`, or `ReadFrom::Tail` with optional `max_bytes` and `max_chunks`.
- `DurableStreamVfs`: Swappable storage backend (`MemoryVfs`, `FileVfs`, `SqlVfs`, `S3Vfs`, `R2Vfs`, or `ObjectVfs`).

### Native Server (`NativeStreamServer`)

`NativeStreamServer` serves HTTP/1.1, HTTP/2, optional HTTP/3, live SSE, WebSocket (`ws_path`), and `ConnectRPC` over one shared `DurableService`.

```rust
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use foundation_context::Ctx;
use foundation_durables::streams::core::{DurableLimits, StreamServerConfig};
use foundation_durables::streams::native::{NativeProtocolMode, NativeStreamServer};

let bind_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 8080);
let stream_config = StreamServerConfig::default().with_limits(
    DurableLimits::default()
        .with_page_bytes(512 * 1024)
        .with_sse_lifetime_ms(60_000),
);

let handle = NativeStreamServer::builder()
    .with_ctx(Ctx::host())
    .with_bind_addr(bind_addr)
    .with_protocol(NativeProtocolMode::Both)
    .with_stream_config(stream_config)
    // Enable feature `native-file-vfs` for durable disk storage:
    // .with_file_vfs("/var/lib/durable-streams")?
    .with_memory_vfs()
    .start()?;
```

### Unified Client (`StreamClientBuilder`) on Native and WebAssembly

`StreamClientBuilder` builds one `DurableClient` API across native binaries (`NetioTransport`), browsers and Cloudflare Workers (`WasmFetchStreamTransport` with feature `wasm-client`), and Durable Object stubs (`StubStreamTransport` with feature `worker`).

Use `ReadMode::Sse` with `.open_sse().await?` for live streaming, or `ReadMode::LongPoll` with `.send().await?` for long-polling.

```rust
use foundation_context::Ctx;
use foundation_durables::streams::client::StreamClientBuilder;
use foundation_durables::streams::core::{ReadMode, StreamName};

let client = StreamClientBuilder::new("https://streams.example.com/v1/streams")
    .with_ctx(Ctx::host())
    .with_header("authorization", "Bearer prod-token")
    .build();

let name = StreamName::parse("telemetry/devices")?;
let stream = client.stream(&name);

// Create stream and append with a monotonic Stream-Seq value.
stream
    .create(Some("application/json"), None, None, false, Vec::new())
    .await?;
stream
    .append(
        br#"{"temp_c":21.5}"#.to_vec(),
        Some("application/json"),
        Some("00000001"),
        None,
        false,
    )
    .await?;

// Listen live over Server-Sent Events (SSE).
let mut sse = stream.read().mode(ReadMode::Sse).open_sse().await?;
while let Some(chunk) = sse.next().await? {
    if !chunk.data.is_empty() {
        let text = String::from_utf8_lossy(&chunk.data);
        tracing::info!(
            offset = ?sse.next_offset(),
            payload = %text,
            "live stream chunk"
        );
    }
}
```

On native servers, WebSocket clients connect to `ws://<host>:<port>/v1/streams/__ws` for bidirectional frame streaming over the same underlying `DurableService`.

## 2. Cloudflare Deployment A: Durable Object SQLite Tiered to R2

Use `DurableStreamDo` when you want strong per-stream write serialization, low-latency hot SQLite appends, live SSE wakeups inside the Durable Object, and automatic cold-tier archival to Cloudflare R2.

```mermaid
flowchart LR
    Client["Live Client (SSE / HTTP / ConnectRPC)"] --> Router["Worker Entry (StreamEdgeRouter)"]
    Router -->|"PerStream or Sharded Stub"| DO["DurableStreamDo (DoSqlExecutor + SqlVfs)"]
    DO -->|"Hot Appends & Reads"| SQLite["DO SQLite (stream_meta, pending_data)"]
    DO -->|"alarm(): flush() + vacuum()"| R2["Cloudflare R2 (R2BlockStore)"]
```

*Cloudflare Durable Object SQLite hot tier with `alarm()` compaction and archival into R2.*

### `wrangler.toml` (Durable Object + R2)

```toml
name = "durable-streams-do-r2"
main = "build/worker/shim.mjs"
compatibility_date = "2025-05-01"

[[durable_objects.bindings]]
name = "DURABLE_STREAMS"
class_name = "StreamNodeDo"

[[migrations]]
tag = "v1"
new_sqlite_classes = ["StreamNodeDo"]

[[r2_buckets]]
binding = "STREAM_BLOCKS"
bucket_name = "prod-durable-stream-blocks"
```

### Worker and Durable Object Implementation (`Cargo.toml` features: `worker`, `worker-r2`)

```rust
#![cfg(target_family = "wasm")]

use core::time::Duration;

use foundation_core::valtron::{initialize_pool, PoolGuard};
use foundation_durables::streams::core::{SqlVfsConfig, StreamServerConfig};
use foundation_durables::streams::worker::{
    DurableStreamDo, StreamEdgeRouter, StreamEdgeRouting, StreamWorkerLimits,
};
use std::sync::OnceLock;
use wasm_bindgen::prelude::*;
use worker::{durable_object, DurableObject, Env, Request, Response, State};

static POOL: OnceLock<PoolGuard> = OnceLock::new();

fn ensure_pool() {
    POOL.get_or_init(|| initialize_pool(42, None));
}

#[durable_object]
pub struct StreamNodeDo {
    inner: DurableStreamDo,
}

impl DurableObject for StreamNodeDo {
    fn new(state: State, env: Env) -> Self {
        ensure_pool();
        let ctx = foundation_core::env::host();
        let sql_config = SqlVfsConfig {
            batch_age: Duration::from_secs(5),
            max_block_bytes: 1_048_576,
            ..SqlVfsConfig::default()
        };
        let inner = DurableStreamDo::new(state, env, ctx)
            .with_r2_bucket("STREAM_BLOCKS", "streams/prod")
            .with_sql_config(sql_config)
            .with_server_config(StreamServerConfig::default())
            .with_limits(StreamWorkerLimits::default());
        Self { inner }
    }

    async fn fetch(&self, req: Request) -> worker::Result<Response> {
        self.inner.fetch(req).await
    }

    async fn alarm(&self) -> worker::Result<Response> {
        // Runs SqlVfs::flush() into R2BlockStore, vacuums delivered SQLite rows,
        // and reschedules the next alarm from sql_config.batch_age.
        self.inner.alarm().await
    }
}

#[wasm_bindgen]
pub async fn fetch(req: web_sys::Request, env: JsValue) -> Result<web_sys::Response, JsValue> {
    ensure_pool();
    let env = env.unchecked_ref::<Env>().clone();
    let response = StreamEdgeRouter::new()
        .with_binding("DURABLE_STREAMS")
        .with_routing(StreamEdgeRouting::PerStream)
        .fetch(&env, Request::from(req))
        .await
        .map_err(|err| JsValue::from_str(&format!("{err:?}")))?;
    Ok(web_sys::Response::from(response))
}
```

### Live Client Listener Against the Durable Object Worker

Any native or WebAssembly client connects with `StreamClientBuilder` and streams live updates over SSE:

```rust
use foundation_context::Ctx;
use foundation_durables::streams::client::StreamClientBuilder;
use foundation_durables::streams::core::{ReadMode, StreamName};

async fn watch_stream(base_url: &str, stream_path: &str) -> Result<(), String> {
    let client = StreamClientBuilder::new(base_url)
        .with_ctx(Ctx::host())
        .build();
    let name = StreamName::parse(stream_path).map_err(|e| e.to_string())?;
    let handle = client.stream(&name);

    let mut sse = handle
        .read()
        .mode(ReadMode::Sse)
        .open_sse()
        .await
        .map_err(|e| e.to_string())?;

    while let Some(chunk) = sse.next().await.map_err(|e| e.to_string())? {
        if !chunk.data.is_empty() {
            let payload = String::from_utf8_lossy(&chunk.data);
            tracing::info!(offset = ?sse.next_offset(), payload = %payload, "received SSE chunk");
        }
    }
    Ok(())
}
```

## 3. Cloudflare Deployment B: Direct Cloudflare Worker to R2 (No Durable Object Hop)

Use `StreamWorkerHost` directly in a stateless Cloudflare Worker when you want to avoid a Durable Object hop.
Pair `R2BlockStore` with `StreamWorkerHost::from_d1` (D1 SQL metadata plus R2 immutable block objects), or pass a custom R2-backed `DurableStreamVfs` directly to `StreamWorkerHost::new`.
On native servers, use `NativeStreamServer::builder().with_r2_vfs(R2Vfs::with_defaults(...))` with feature `native-object-vfs`.

```mermaid
flowchart LR
    Client["Live Client (SSE / Long-Poll / ConnectRPC)"] --> Worker["Stateless Worker (StreamWorkerHost)"]
    Worker -->|"SqlVfs over D1Executor"| D1["Cloudflare D1 (Metadata + Hot Tail)"]
    Worker -->|"R2BlockStore over R2Bucket"| R2["Cloudflare R2 Bucket (Immutable Blocks)"]
```

*Direct stateless Cloudflare Worker using `StreamWorkerHost` over Cloudflare R2 without a Durable Object hop.*

### `wrangler.toml` (Stateless Worker to R2 + D1)

```toml
name = "durable-streams-direct-r2"
main = "build/worker/shim.mjs"
compatibility_date = "2025-05-01"

[[d1_databases]]
binding = "STREAMS_DB"
database_name = "prod-durable-streams"
database_id = "00000000-0000-0000-0000-000000000000"

[[r2_buckets]]
binding = "STREAM_BLOCKS"
bucket_name = "prod-durable-stream-blocks"
```

### Direct Worker Implementation (`Cargo.toml` features: `worker`, `worker-r2`)

```rust
#![cfg(target_family = "wasm")]

use std::sync::{Arc, OnceLock};

use foundation_core::valtron::{initialize_pool, PoolGuard};
use foundation_db::wasm::bindgen::R2Bucket;
use foundation_durables::streams::core::{BlockStore, SqlVfsConfig, StreamServerConfig};
use foundation_durables::streams::worker::{StreamWorkerHost, StreamWorkerLimits};
use foundation_nativeapis::wasm::vfs::r2_blocks::R2BlockStore;
use wasm_bindgen::prelude::*;
use worker::Request;

static POOL: OnceLock<PoolGuard> = OnceLock::new();

fn ensure_pool() {
    POOL.get_or_init(|| initialize_pool(42, None));
}

#[wasm_bindgen]
pub async fn fetch(req: web_sys::Request, env: JsValue) -> Result<web_sys::Response, JsValue> {
    ensure_pool();
    let ctx = foundation_core::env::host();

    let bucket = R2Bucket::from_env(&env, "STREAM_BLOCKS")
        .map_err(|err| JsValue::from_str(&format!("open R2 binding failed: {err:?}")))?;
    let r2_blocks: Arc<dyn BlockStore> = Arc::new(R2BlockStore::new(bucket, "streams/direct"));

    let host = StreamWorkerHost::from_d1(
        &env,
        "STREAMS_DB",
        r2_blocks,
        ctx,
        SqlVfsConfig::default(),
        StreamServerConfig::default(),
        StreamWorkerLimits::default(),
    )
    .map_err(|err| JsValue::from_str(&format!("build StreamWorkerHost failed: {err}")))?;

    let response = host
        .fetch(Request::from(req))
        .await
        .map_err(|err| JsValue::from_str(&format!("worker fetch failed: {err:?}")))?;
    Ok(web_sys::Response::from(response))
}
```

### Live Client Listener Against the Direct Worker

Clients use the exact same `StreamClientBuilder` API to append and listen live over SSE or long-poll.
When an SSE connection reaches `sse_lifetime_ms` (default 60 seconds), reconnect from the last control offset to resume with zero lost chunks.

```rust
use foundation_context::Ctx;
use foundation_durables::streams::client::StreamClientBuilder;
use foundation_durables::streams::core::{ReadMode, StreamName};

async fn tail_direct_r2_worker(worker_streams_url: &str) -> Result<(), String> {
    let client = StreamClientBuilder::new(worker_streams_url)
        .with_ctx(Ctx::host())
        .build();
    let name = StreamName::parse("logs/edge-access").map_err(|e| e.to_string())?;
    let stream = client.stream(&name);

    // Catch up from the beginning, then keep listening over live SSE.
    let mut cursor_offset = String::from("-1");
    loop {
        let mut sse = stream
            .read()
            .offset(cursor_offset.clone())
            .mode(ReadMode::Sse)
            .open_sse()
            .await
            .map_err(|e| e.to_string())?;

        while let Some(chunk) = sse.next().await.map_err(|e| e.to_string())? {
            if !chunk.data.is_empty() {
                let payload = String::from_utf8_lossy(&chunk.data);
                tracing::info!(payload = %payload, "live edge log chunk");
            }
            if let Some(next) = sse.next_offset() {
                cursor_offset = next.to_owned();
            }
            if sse.closed() {
                return Ok(());
            }
        }
    }
}
```

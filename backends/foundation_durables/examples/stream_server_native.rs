//! `NativeStreamServer` and `StreamClientBuilder` example in `foundation_durables`.
//!
//! Run this example with:
//!
//! ```sh
//! cargo run -p foundation_durables --features h3,testing --example stream_server_native
//! ```
//!
//! This example shows:
//! - Starting `NativeStreamServer` on an ephemeral local Transmission Control Protocol (TCP) port.
//! - Serving Hypertext Transfer Protocol (HTTP), WebSocket, and `ConnectRPC` from one shared store.
//! - Creating and appending to a stream via `StreamClientBuilder` on `handle.streams_url()`.
//! - Reading chunks back and shutting down the server cleanly.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use foundation_core::valtron::valtron;
use foundation_durables::streams::client::StreamClientBuilder;
use foundation_durables::streams::core::StreamName;
use foundation_durables::streams::native::{NativeProtocolMode, NativeStreamServer};

async fn run() -> Result<(), String> {
    // 1. Bind NativeStreamServer to an ephemeral localhost port with an in-memory store.
    let bind_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0);
    let handle = NativeStreamServer::builder()
        .with_bind_addr(bind_addr)
        .with_protocol(NativeProtocolMode::Http1)
        .with_memory_vfs()
        .start()
        .map_err(|err| format!("start NativeStreamServer failed: {err:?}"))?;

    println!(
        "[1/4] NativeStreamServer listening on {} (streams URL: {})",
        handle.tcp_addr(),
        handle.streams_url()
    );

    // 2. Build a unified stream client against the server's streams Uniform Resource Locator (URL).
    let client = StreamClientBuilder::new(handle.streams_url()).build();
    let stream_name =
        StreamName::parse("demo/events").map_err(|err| format!("parse stream name: {err:?}"))?;
    let stream = client.stream(&stream_name);

    // 3. Create the stream, append two chunks, and inspect head metadata.
    stream
        .create(Some("text/plain"), None, None, false, Vec::new())
        .await
        .map_err(|err| format!("create stream failed: {err:?}"))?;
    stream
        .append(
            b"hello ".to_vec(),
            Some("text/plain"),
            Some("0001"),
            None,
            false,
        )
        .await
        .map_err(|err| format!("append chunk 1 failed: {err:?}"))?;
    stream
        .append(
            b"native durable streams".to_vec(),
            Some("text/plain"),
            Some("0002"),
            None,
            false,
        )
        .await
        .map_err(|err| format!("append chunk 2 failed: {err:?}"))?;

    let head = stream
        .head()
        .await
        .map_err(|err| format!("head stream failed: {err:?}"))?;
    println!(
        "[2/4] Appended 2 chunks to '{}'; head status={}",
        stream_name.as_str(),
        head.status
    );

    // 4. Read chunks back from the beginning of the stream.
    let read = stream
        .read()
        .send()
        .await
        .map_err(|err| format!("read stream failed: {err:?}"))?;
    let payload: Vec<u8> = read
        .chunks
        .into_iter()
        .flat_map(|chunk| chunk.data)
        .collect();
    let text = String::from_utf8(payload).map_err(|err| format!("decode UTF-8: {err}"))?;
    println!(
        "[3/4] Read back '{}' (up_to_date={})",
        text, read.up_to_date
    );

    // 5. Shut down the native server cleanly.
    handle.shutdown();
    println!("[4/4] NativeStreamServer shut down cleanly");
    Ok(())
}

#[valtron]
async fn main() {
    if let Err(err) = run().await {
        eprintln!("stream_server_native failed: {err}");
        std::process::exit(1);
    }
}

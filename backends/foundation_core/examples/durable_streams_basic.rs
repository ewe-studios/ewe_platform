//! Basic Durable Streams lifecycle example in `foundation_core`.
//!
//! Run this example with:
//!
//! ```sh
//! cargo run -p foundation_core --features valtron --example durable_streams_basic
//! ```
//!
//! This example shows:
//! - Building an in-memory Virtual File System (VFS) with `MemoryVfs`.
//! - Wrapping `DurableStream` in `DurableService` with `DurableLimits`.
//! - Creating a stream, appending messages with `StreamSeq`, and reading pages with `ReadLimit`.
//! - Checking tail metadata with `head()`, then closing and deleting the stream.

use std::sync::Arc;

use foundation_context::Ctx;
use foundation_core::durable::streams::{
    AppendRequest, Chunk, CloseRequest, ContentType, CreateSpec, DurableLimits, DurableService,
    DurableStream, MemoryVfs, ReadFrom, ReadLimit, ReadRequest, StoreError, StreamName, StreamSeq,
};
use foundation_core::valtron::{self, valtron};

async fn run() -> Result<(), StoreError> {
    // 1. Build an in-memory VFS, a DurableStream store, and a bounded DurableService.
    let ctx = Ctx::host();
    let vfs = Arc::new(MemoryVfs::new());
    let store = DurableStream::new(vfs, &ctx);
    let limits = DurableLimits::default()
        .with_page_bytes(64 * 1024)
        .with_page_chunks(2);
    let service = DurableService::with_limits(store, limits);

    // 2. Create a JSON stream.
    let name = StreamName::parse("orders/events")?;
    let json_type = ContentType::parse("application/json")?;
    let created = service
        .create(
            name.clone(),
            CreateSpec {
                content_type: Some(json_type.clone()),
                expires: None,
                closed: false,
                initial: None,
                fork: None,
            },
        )
        .await?;
    println!(
        "[1/5] Created stream '{}' at offset {:?}",
        name.as_str(),
        created.head.tail
    );

    // 3. Append three ordered messages with monotonic StreamSeq values.
    let messages = [
        ("0001", br#"{"event":"order.created","id":1}"#.as_slice()),
        ("0002", br#"{"event":"order.paid","id":1}"#.as_slice()),
        ("0003", br#"{"event":"order.shipped","id":1}"#.as_slice()),
    ];
    for (seq, body) in messages {
        let mut req = AppendRequest::new(Chunk::new(body.to_vec()));
        req.content_type = Some(json_type.clone());
        req.stream_seq = Some(StreamSeq::from_bytes(seq.as_bytes()));
        let appended = service.append(&name, req).await?;
        println!(
            "[2/5] Appended seq={seq} -> next={:?}",
            appended.cursor.next
        );
    }

    // 4. Read bounded pages with ReadLimit (two chunks per page).
    let mut cursor = ReadFrom::Start;
    let mut page_number = 0_u32;
    loop {
        page_number += 1;
        let page = service
            .read(
                &name,
                ReadRequest {
                    from: cursor,
                    limit: ReadLimit::new(None, Some(2)),
                },
            )
            .await?;
        println!(
            "[3/5] Page {page_number}: chunks={} up_to_date={} next_offset={:?}",
            page.chunks.len(),
            page.cursor.up_to_date,
            page.cursor.next
        );
        if page.cursor.up_to_date {
            break;
        }
        cursor = ReadFrom::Offset(page.cursor.next);
    }

    // 5. Inspect tail metadata, then close and delete the stream.
    let head = service.head(&name).await?;
    println!(
        "[4/5] Head: content_type={} tail={:?} closed={}",
        head.content_type.as_str(),
        head.tail,
        head.closed
    );

    let closed = service
        .close(
            &name,
            CloseRequest {
                final_chunk: None,
                producer: None,
            },
        )
        .await?;
    let deleted = service.delete(&name).await?;
    println!(
        "[5/5] Closed at offset={:?}, deleted soft_deleted={}",
        closed.cursor.next, deleted.soft_deleted
    );
    Ok(())
}

#[valtron]
async fn main() {
    if let Err(err) = run().await {
        eprintln!("durable_streams_basic failed: {err:?}");
        std::process::exit(1);
    }
}

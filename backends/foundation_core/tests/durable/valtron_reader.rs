//! Tests for the valtron reader wrapper.

use foundation_context::Ctx;
use foundation_core::durable::streams::valtron::DurableStreamReader;
use foundation_core::durable::streams::{
    AppendRequest, Chunk, CloseRequest, CreateSpec, DurableStream, DurableStreams, ForkSpec,
    MemoryVfs, ReadFrom, StreamName, StreamOffset,
};
#[cfg(feature = "multi")]
use foundation_core::valtron::WakeableStream;
use foundation_core::valtron::{
    block_on_future, valtron_test, Stream, StreamExt, StreamIteratorExt, StreamSpread,
};
#[cfg(feature = "multi")]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[valtron_test(timeout = 5000)]
fn given_a_live_reader_when_data_appends_then_it_yields_the_data() {
    let ctx = Ctx::host();
    let stream = DurableStream::new(Arc::new(MemoryVfs::new()), &Ctx::host());
    let name = StreamName::parse("reader/live").expect("valid name");

    foundation_core::valtron::block_on_future_scoped(async {
        let streams = DurableStreams::new(stream.clone());
        streams
            .stream(name.clone())
            .create(CreateSpec::default())
            .await
            .expect("create");
    });

    let mut reader =
        DurableStreamReader::new(stream.clone(), name.clone(), ReadFrom::Tail, true, ctx);

    let mut steps = 0_usize;
    loop {
        steps += 1;
        assert!(steps < 100, "reader must reach the live tail");
        match reader.next() {
            Some(Stream::Wait) => break,
            Some(Stream::Next(_) | Stream::Spread(_)) => panic!("unexpected data"),
            Some(Stream::Pending(_) | Stream::Ignore | Stream::Init | Stream::Delayed(_)) => {}
            None => panic!("live reader ended before data"),
        }
    }

    foundation_core::valtron::block_on_future_scoped(async {
        let streams = DurableStreams::new(stream.clone());
        streams
            .stream(name.clone())
            .append(AppendRequest::new(Chunk::new(b"live".to_vec())))
            .await
            .expect("append");
    });

    let mut bytes = Vec::new();
    steps = 0;
    for item in reader {
        steps += 1;
        assert!(steps < 100, "reader must make progress");

        match item {
            Stream::Next(chunk) => bytes.extend_from_slice(chunk.as_bytes()),
            Stream::Spread(items) => {
                for item in items {
                    if let StreamSpread::Done(chunk) = item {
                        bytes.extend_from_slice(chunk.as_bytes());
                    }
                }
            }
            Stream::Wait
            | Stream::Pending(_)
            | Stream::Ignore
            | Stream::Init
            | Stream::Delayed(_) => {}
        }

        if !bytes.is_empty() {
            break;
        }
    }

    assert_eq!(bytes, b"live");
}

#[valtron_test(timeout = 5000)]
fn given_a_reader_when_it_is_bridged_with_into_next_stream_then_it_yields_chunks() {
    let ctx = Ctx::host();
    let stream = DurableStream::new(Arc::new(MemoryVfs::new()), &Ctx::host());
    let name = StreamName::parse("reader/bridge").expect("valid name");

    foundation_core::valtron::block_on_future_scoped(async {
        let streams = DurableStreams::new(stream.clone());
        let handle = streams.stream(name.clone());
        handle.create(CreateSpec::default()).await.expect("create");
        handle
            .append(AppendRequest::new(Chunk::new(b"bridge".to_vec())))
            .await
            .expect("append");
        handle
            .close(CloseRequest {
                final_chunk: None,
                producer: None,
            })
            .await
            .expect("close");
    });

    let mut bridge =
        DurableStreamReader::new(stream, name, ReadFrom::Start, false, ctx).into_next_stream();
    let bytes = block_on_future(async move {
        let mut bytes = Vec::new();
        while let Some(chunk) = bridge.next().await {
            bytes.extend_from_slice(chunk.as_bytes());
        }
        bytes
    });

    assert_eq!(bytes, b"bridge");
}

#[valtron_test(timeout = 5000)]
fn given_a_closed_stream_when_the_valtron_reader_catches_up_then_it_yields_the_chunks() {
    let ctx = Ctx::host();
    let stream = DurableStream::new(Arc::new(MemoryVfs::new()), &Ctx::host());
    let name = StreamName::parse("reader/valtron").expect("valid name");

    foundation_core::valtron::block_on_future_scoped(async {
        let streams = DurableStreams::new(stream.clone());
        let handle = streams.stream(name.clone());
        handle.create(CreateSpec::default()).await.expect("create");
        handle
            .append(AppendRequest::new(Chunk::new(b"hello".to_vec())))
            .await
            .expect("append");
        handle
            .close(CloseRequest {
                final_chunk: None,
                producer: None,
            })
            .await
            .expect("close");
    });

    let reader = DurableStreamReader::new(stream, name, ReadFrom::Start, false, ctx);
    let mut bytes = Vec::new();
    let mut steps = 0_usize;

    for item in reader {
        steps += 1;
        assert!(steps < 100, "reader must make progress");

        match item {
            Stream::Next(chunk) => bytes.extend_from_slice(chunk.as_bytes()),
            Stream::Spread(items) => {
                for item in items {
                    if let StreamSpread::Done(chunk) = item {
                        bytes.extend_from_slice(chunk.as_bytes());
                    }
                }
            }
            Stream::Pending(_)
            | Stream::Wait
            | Stream::Ignore
            | Stream::Init
            | Stream::Delayed(_) => {}
        }
    }

    assert_eq!(bytes, b"hello");
}

/// Drain a reader until it ends and return the joined bytes.
fn drain(
    reader: impl Iterator<
        Item = Stream<Chunk, foundation_core::durable::streams::valtron::ReaderProgress>,
    >,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut steps = 0_usize;
    for item in reader {
        steps += 1;
        assert!(steps < 100, "reader must make progress");
        match item {
            Stream::Next(chunk) => bytes.extend_from_slice(chunk.as_bytes()),
            Stream::Spread(items) => {
                for item in items {
                    if let StreamSpread::Done(chunk) = item {
                        bytes.extend_from_slice(chunk.as_bytes());
                    }
                }
            }
            Stream::Pending(_)
            | Stream::Wait
            | Stream::Ignore
            | Stream::Init
            | Stream::Delayed(_) => {}
        }
    }
    bytes
}

#[valtron_test(timeout = 5000)]
fn now_live_waits() {
    let ctx = Ctx::host();
    let stream = DurableStream::new(Arc::new(MemoryVfs::new()), &Ctx::host());
    let name = StreamName::parse("reader/now-live").expect("valid name");

    foundation_core::valtron::block_on_future_scoped(async {
        let streams = DurableStreams::new(stream.clone());
        let handle = streams.stream(name.clone());
        handle.create(CreateSpec::default()).await.expect("create");
        handle
            .append(AppendRequest::new(Chunk::new(b"old".to_vec())))
            .await
            .expect("append");
    });

    let mut reader =
        DurableStreamReader::new(stream.clone(), name.clone(), ReadFrom::Tail, true, ctx);

    // `offset=now` at an open tail parks on `Wait`.
    let mut steps = 0_usize;
    loop {
        steps += 1;
        assert!(steps < 100, "reader must reach the live tail");
        match reader.next() {
            Some(Stream::Wait) => break,
            Some(Stream::Next(_) | Stream::Spread(_)) => panic!("tail read returned old data"),
            Some(Stream::Pending(_) | Stream::Ignore | Stream::Init | Stream::Delayed(_)) => {}
            None => panic!("live reader ended before data"),
        }
    }

    foundation_core::valtron::block_on_future_scoped(async {
        DurableStreams::new(stream)
            .stream(name)
            .append(AppendRequest::new(Chunk::new(b"new".to_vec())))
            .await
            .expect("append");
    });

    // After the wake the reader yields the data that landed at the tail.
    let mut bytes = Vec::new();
    steps = 0;
    for item in reader {
        steps += 1;
        assert!(steps < 100, "reader must make progress");
        match item {
            Stream::Next(chunk) => bytes.extend_from_slice(chunk.as_bytes()),
            Stream::Spread(items) => {
                for item in items {
                    if let StreamSpread::Done(chunk) = item {
                        bytes.extend_from_slice(chunk.as_bytes());
                    }
                }
            }
            Stream::Wait
            | Stream::Pending(_)
            | Stream::Ignore
            | Stream::Init
            | Stream::Delayed(_) => {}
        }
        if !bytes.is_empty() {
            break;
        }
    }

    assert_eq!(bytes, b"new");
}

#[cfg(feature = "multi")]
#[valtron_test(timeout = 5000)]
fn wake_callback_fires_on_append() {
    use foundation_core::valtron::WakeResult;

    let stream = DurableStream::new(Arc::new(MemoryVfs::new()), &Ctx::host());
    let name = StreamName::parse("reader/wake-forward").expect("valid name");

    foundation_core::valtron::block_on_future_scoped(async {
        DurableStreams::new(stream.clone())
            .stream(name.clone())
            .create(CreateSpec::default())
            .await
            .expect("create");
    });

    let mut reader = DurableStreamReader::new(
        stream.clone(),
        name.clone(),
        ReadFrom::Tail,
        true,
        Ctx::host(),
    );
    let fired = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&fired);
    let result = reader.wake(Box::new(move || flag.store(true, Ordering::SeqCst)));
    assert_eq!(result, WakeResult::Successful);

    foundation_core::valtron::block_on_future_scoped(async {
        DurableStreams::new(stream)
            .stream(name)
            .append(AppendRequest::new(Chunk::new(b"wake".to_vec())))
            .await
            .expect("append");
    });

    assert!(
        fired.load(Ordering::SeqCst),
        "append must fire the reader wake"
    );
}

#[valtron_test(timeout = 5000)]
fn valtron_reader_spans_fork_boundary() {
    let ctx = Ctx::host();
    let stream = DurableStream::new(Arc::new(MemoryVfs::new()), &Ctx::host());
    let source = StreamName::parse("reader/fork-source").expect("valid name");
    let fork = StreamName::parse("reader/fork-target").expect("valid name");

    foundation_core::valtron::block_on_future_scoped(async {
        let streams = DurableStreams::new(stream.clone());
        streams
            .stream(source.clone())
            .create(CreateSpec::default())
            .await
            .expect("create source");
        streams
            .stream(source.clone())
            .append(AppendRequest::new(Chunk::new(b"abc".to_vec())))
            .await
            .expect("append source");
        streams
            .stream(fork.clone())
            .fork(ForkSpec {
                source: source.clone(),
                at: Some(StreamOffset::from_bytes(2_u64.to_be_bytes())),
                sub_offset: 0,
            })
            .await
            .expect("fork");
        streams
            .stream(fork.clone())
            .append(AppendRequest::new(Chunk::new(b"X".to_vec())))
            .await
            .expect("append fork");
        streams
            .stream(fork.clone())
            .close(CloseRequest {
                final_chunk: None,
                producer: None,
            })
            .await
            .expect("close fork");
    });

    let reader = DurableStreamReader::new(stream, fork, ReadFrom::Start, false, ctx);

    assert_eq!(drain(reader), b"abX");
}

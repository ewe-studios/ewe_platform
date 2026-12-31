//! Contract tests for `BlobStore`'s range, conditional-put and ordered
//! listing APIs, run identically on the memory, JSON-file and R2 (in-process
//! mock) backends.
//!
//! E4 fixes `BlobStore` so objects move as streams, not whole buffers:
//! streamed get/put, byte ranges, conditional put (`If-None-Match: *`,
//! `If-Match: etag`) and ordered listings. These five tests are the contract
//! every backend must satisfy.

#![cfg(feature = "r2")]

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use foundation_core::valtron::valtron_test;
use foundation_db::traits::{
    content_etag, BlobListStream, BlobPutCondition, BlobRange, BlobStore, BlobStream,
};
use foundation_db::{JsonFileStorage, MemoryStorage, R2Store, StorageError};
use futures_lite::StreamExt;

/// A backend under test: the store plus any lifetime guard (the JSON-file
/// backend's temporary directory).
struct Backend {
    store: Arc<dyn BlobStore>,
    _temp: Option<tempfile::TempDir>,
}

fn memory_backend() -> Backend {
    Backend {
        store: Arc::new(MemoryStorage::new()),
        _temp: None,
    }
}

fn file_backend() -> Backend {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.json");
    Backend {
        store: Arc::new(JsonFileStorage::new(&path).unwrap()),
        _temp: Some(dir),
    }
}

fn r2_backend() -> Backend {
    let (store, _objects) = mock_blob_store();
    Backend {
        store: Arc::new(store),
        _temp: None,
    }
}

/// A body source that counts the chunks it yields, so the test can prove the
/// backend pulled from the stream rather than asking for one whole buffer.
fn counting_stream(chunks: Vec<Vec<u8>>, counter: Arc<AtomicUsize>) -> BlobStream {
    Box::pin(
        futures_lite::stream::iter(chunks)
            .inspect(move |_| {
                counter.fetch_add(1, Ordering::SeqCst);
            })
            .map(Ok::<Vec<u8>, StorageError>),
    )
}

async fn collect_bytes(mut stream: BlobStream) -> Vec<u8> {
    let mut out = Vec::new();
    while let Some(chunk) = stream.next().await {
        out.extend_from_slice(&chunk.unwrap());
    }
    out
}

async fn collect_keys(mut stream: BlobListStream) -> Vec<String> {
    let mut out = Vec::new();
    while let Some(key) = stream.next().await {
        out.push(key.unwrap());
    }
    out
}

macro_rules! blob_contract {
    ($mod:ident, $make:expr) => {
        mod $mod {
            use super::*;

            #[valtron_test]
            async fn blob_get_range() {
                let backend = $make();
                let store = &backend.store;

                store.put_blob("k", b"0123456789").await.unwrap();
                let range = BlobRange {
                    start: 2,
                    end: Some(5),
                };
                let stream = store.get_blob_range("k", range).await.unwrap();
                assert_eq!(collect_bytes(stream).await, b"234");

                // An unbounded end reads to the last byte.
                let tail = store
                    .get_blob_range(
                        "k",
                        BlobRange {
                            start: 8,
                            end: None,
                        },
                    )
                    .await
                    .unwrap();
                assert_eq!(collect_bytes(tail).await, b"89");

                // A missing object reads as an empty range.
                let missing = store
                    .get_blob_range(
                        "missing",
                        BlobRange {
                            start: 0,
                            end: Some(4),
                        },
                    )
                    .await
                    .unwrap();
                assert_eq!(collect_bytes(missing).await, Vec::<u8>::new());
            }

            #[valtron_test]
            async fn blob_put_if_none_match_rejects_existing() {
                let backend = $make();
                let store = &backend.store;

                store.put_blob("k", b"first").await.unwrap();
                let err = store
                    .put_blob_conditionally("k", b"second", BlobPutCondition::IfNoneMatch)
                    .await
                    .unwrap_err();
                assert!(matches!(err, StorageError::PreconditionFailed(_)));
                assert_eq!(
                    store.get_blob("k").await.unwrap().unwrap(),
                    b"first".to_vec()
                );
            }

            #[valtron_test]
            async fn blob_put_if_match_rejects_stale_etag() {
                let backend = $make();
                let store = &backend.store;

                store.put_blob("k", b"v1").await.unwrap();
                let etag = store.blob_etag("k").await.unwrap().expect("etag");

                // The content changes, so the remembered etag is now stale.
                store.put_blob("k", b"v2").await.unwrap();
                let err = store
                    .put_blob_conditionally("k", b"v3", BlobPutCondition::IfMatch(etag))
                    .await
                    .unwrap_err();
                assert!(matches!(err, StorageError::PreconditionFailed(_)));
                assert_eq!(store.get_blob("k").await.unwrap().unwrap(), b"v2".to_vec());
            }

            #[valtron_test]
            async fn blob_list_after_is_ordered() {
                let backend = $make();
                let store = &backend.store;

                for (key, value) in [
                    ("c", b"c".to_vec()),
                    ("a", b"a".to_vec()),
                    ("b", b"b".to_vec()),
                    ("d", b"d".to_vec()),
                ] {
                    store.put_blob(&key, &value).await.unwrap();
                }

                let all = collect_keys(store.list_blobs_after("", None, None).await.unwrap()).await;
                assert_eq!(all, vec!["a", "b", "c", "d"]);

                let after_b = collect_keys(
                    store
                        .list_blobs_after("", Some("b"), Some(2))
                        .await
                        .unwrap(),
                )
                .await;
                assert_eq!(after_b, vec!["c", "d"]);
            }

            #[valtron_test]
            async fn blob_put_streams_without_buffering() {
                let backend = $make();
                let store = &backend.store;

                let counter = Arc::new(AtomicUsize::new(0));
                let chunks = vec![b"abc".to_vec(), b"def".to_vec(), b"ghi".to_vec()];
                let length: u64 = chunks.iter().map(|c| c.len() as u64).sum();
                let stream = counting_stream(chunks, Arc::clone(&counter));

                store
                    .put_blob_stream("k", Some(length), stream)
                    .await
                    .unwrap();

                // Every chunk was pulled from the source exactly once.
                assert_eq!(counter.load(Ordering::SeqCst), 3);
                assert_eq!(
                    store.get_blob("k").await.unwrap().unwrap(),
                    b"abcdefghi".to_vec()
                );
            }
        }
    };
}

blob_contract!(memory_contract, memory_backend);
blob_contract!(file_contract, file_backend);
blob_contract!(r2_contract, r2_backend);

// ===========================================================================
// In-process R2 mock (object GET/HEAD/PUT/DELETE plus paged LIST, byte ranges
// and conditional writes).
// ===========================================================================

type Objects = Arc<Mutex<BTreeMap<String, Vec<u8>>>>;

/// Keys per listing page in the mock.
const PAGE: usize = 2;

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap();
            out.push(u8::from_str_radix(hex, 16).unwrap());
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap()
}

fn respond_body(stream: &mut TcpStream, status: &str, extra: &[(&str, &str)], body: &[u8]) {
    let mut head = format!("HTTP/1.1 {status}\r\n");
    for (name, value) in extra {
        write!(head, "{name}: {value}\r\n").unwrap();
    }
    write!(
        head,
        "Content-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .unwrap();
    stream.write_all(head.as_bytes()).unwrap();
    stream.write_all(body).unwrap();
    stream.flush().unwrap();
}

/// Read a chunked (`Transfer-Encoding: chunked`) request body into one buffer.
/// Each chunk is `{size-in-hex}\r\n{data}\r\n`; a zero-size chunk ends the
/// body, optionally followed by trailer lines.
fn read_chunked_body(reader: &mut BufReader<TcpStream>) -> Vec<u8> {
    read_chunks(reader, |_| {})
}

fn read_chunks(reader: &mut BufReader<TcpStream>, mut on_chunk: impl FnMut(&[u8])) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let mut size_line = String::new();
        if reader.read_line(&mut size_line).unwrap() == 0 {
            break;
        }
        let size_hex = size_line.trim().split(';').next().unwrap_or("").trim();
        let size = usize::from_str_radix(size_hex, 16).unwrap_or(0);
        if size == 0 {
            // Trailer section ends at an empty line.
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" || line == "\n" {
                    break;
                }
            }
            break;
        }
        let mut chunk = vec![0; size];
        reader.read_exact(&mut chunk).unwrap();
        let mut crlf = [0u8; 2];
        reader.read_exact(&mut crlf).unwrap();
        on_chunk(&chunk);
        out.extend_from_slice(&chunk);
    }
    out
}

/// `bytes=start-end` or `bytes=start-` → inclusive `[start, end]`, clamped to
/// the body, or `None` when the range is not satisfiable.
fn parse_range(header: &str, len: usize) -> Option<(usize, usize)> {
    let spec = header.strip_prefix("bytes=")?;
    let (start_s, end_s) = spec.split_once('-')?;
    let start: usize = start_s.parse().ok()?;
    let end = if end_s.is_empty() {
        len.saturating_sub(1)
    } else {
        end_s.parse().ok()?
    };
    if start >= len || start > end {
        return None;
    }
    Some((start, end.min(len - 1)))
}

// One request handler: it parses the request line, headers, range and body in sequence.
#[allow(clippy::too_many_lines)]
fn blob_handle(mut stream: TcpStream, objects: &Objects) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap() == 0 {
        return;
    }
    let mut content_length = 0usize;
    let mut expects_continue = false;
    let mut chunked = false;
    let mut range_header: Option<String> = None;
    let mut if_none_match: Option<String> = None;
    let mut if_match: Option<String> = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap() == 0 {
            break;
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            let name = name.trim().to_ascii_lowercase();
            let value = value.trim().to_string();
            match name.as_str() {
                "content-length" => content_length = value.parse().unwrap_or(0),
                "transfer-encoding" => chunked = value.to_ascii_lowercase().contains("chunked"),
                "expect" if value.eq_ignore_ascii_case("100-continue") => expects_continue = true,
                "range" => range_header = Some(value),
                "if-none-match" => if_none_match = Some(value),
                "if-match" => if_match = Some(value),
                _ => {}
            }
        }
    }
    if expects_continue {
        stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n").unwrap();
    }
    let body = if chunked {
        read_chunked_body(&mut reader)
    } else {
        let mut body = vec![0; content_length];
        reader.read_exact(&mut body).unwrap();
        body
    };

    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap().to_string();
    let target = parts.next().unwrap().to_string();
    let (path, query) = target.split_once('?').unwrap_or((target.as_str(), ""));
    let (_, object_path) = path.split_once("/objects").unwrap();

    let mut objects = objects.lock().unwrap();
    match (method.as_str(), object_path) {
        ("GET", "") => {
            let params: BTreeMap<&str, String> = query
                .split('&')
                .filter_map(|kv| kv.split_once('='))
                .map(|(k, v)| (k, percent_decode(v)))
                .collect();
            let prefix = params.get("prefix").cloned().unwrap_or_default();
            let start: usize = params.get("cursor").map_or(0, |c| c.parse().unwrap());
            let keys: Vec<&String> = objects.keys().filter(|k| k.starts_with(&prefix)).collect();
            let page: Vec<_> = keys
                .iter()
                .skip(start)
                .take(PAGE)
                .map(|k| serde_json::json!({ "key": k }))
                .collect();
            let truncated = start + PAGE < keys.len();
            let reply = serde_json::json!({
                "success": true,
                "errors": [],
                "messages": [],
                "result": page,
                "result_info": {
                    "is_truncated": truncated,
                    "cursor": if truncated { (start + PAGE).to_string() } else { String::new() },
                },
            });
            respond_body(
                &mut stream,
                "200 OK",
                &[("Content-Type", "application/json")],
                reply.to_string().as_bytes(),
            );
        }
        ("HEAD", key) => {
            let key = percent_decode(&key[1..]);
            match objects.get(&key) {
                Some(data) => {
                    respond_body(&mut stream, "200 OK", &[("etag", &content_etag(data))], b"");
                }
                None => respond_body(&mut stream, "404 Not Found", &[], b""),
            }
        }
        ("GET", key) => {
            let key = percent_decode(&key[1..]);
            match objects.get(&key) {
                None => respond_body(&mut stream, "404 Not Found", &[], b"{}"),
                Some(data) => match range_header
                    .as_deref()
                    .and_then(|h| parse_range(h, data.len()))
                {
                    Some((start, end)) => {
                        respond_body(&mut stream, "206 Partial Content", &[], &data[start..=end]);
                    }
                    None => respond_body(&mut stream, "200 OK", &[], data),
                },
            }
        }
        ("PUT", key) => {
            let key = percent_decode(&key[1..]);
            // Conditional writes: reject on precondition failure before storing.
            if let Some(value) = &if_none_match {
                if value == "*" && objects.contains_key(&key) {
                    respond_body(&mut stream, "412 Precondition Failed", &[], b"{}");
                    return;
                }
            }
            if let Some(expected) = &if_match {
                match objects.get(&key) {
                    Some(data) if content_etag(data) == *expected => {}
                    _ => {
                        respond_body(&mut stream, "412 Precondition Failed", &[], b"{}");
                        return;
                    }
                }
            }
            objects.insert(key, body);
            respond_body(&mut stream, "200 OK", &[], b"{\"success\":true}");
        }
        ("DELETE", key) => {
            let key = percent_decode(&key[1..]);
            objects.remove(&key);
            respond_body(&mut stream, "200 OK", &[], b"{\"success\":true}");
        }
        _ => respond_body(&mut stream, "405 Method Not Allowed", &[], b"{}"),
    }
}

/// Start the mock and return a blob-mode `R2Store` pointed at it, plus the
/// object map so tests can inspect what landed in the bucket.
fn mock_blob_store() -> (R2Store, Objects) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let objects: Objects = Arc::default();
    let served = Arc::clone(&objects);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            let served = Arc::clone(&served);
            thread::spawn(move || blob_handle(stream, &served));
        }
    });
    let store = R2Store::new_blob_with_base_url("token", "acct", "bucket", "blobs", &base);
    (store, objects)
}

// WHY: A missing tag prevents a caller from updating the version it just read.
// WHAT: The provider exposes the memory backend's tag and rejects an obsolete tag.
#[valtron_test]
async fn provider_preserves_conditional_versions() {
    let store = foundation_db::StorageProvider::memory();
    assert_eq!(store.blob_etag("key").await.unwrap(), None);
    store.put_blob("key", b"one").await.unwrap();
    let tag = content_etag(b"one");
    assert_eq!(store.blob_etag("key").await.unwrap(), Some(tag.clone()));
    let condition = BlobPutCondition::IfMatch(tag);
    store
        .put_blob_conditionally("key", b"two", condition.clone())
        .await
        .unwrap();
    assert!(matches!(
        store
            .put_blob_conditionally("key", b"three", condition)
            .await,
        Err(StorageError::PreconditionFailed(_))
    ));
    assert_eq!(
        store.get_blob("key").await.unwrap().as_deref(),
        Some(b"two".as_slice())
    );
}

/// The backend acknowledges each chunk before the source permits another pull.
struct RecordingBlobs(Arc<AtomicUsize>);

#[async_trait::async_trait]
impl BlobStore for RecordingBlobs {
    async fn get_blob_stream(&self, key: &str) -> Result<BlobStream, StorageError> {
        assert_eq!(key, "entry");
        self.get_blob_range(
            key,
            BlobRange {
                start: 0,
                end: None,
            },
        )
        .await
    }

    async fn get_blob_range(
        &self,
        key: &str,
        range: BlobRange,
    ) -> Result<BlobStream, StorageError> {
        assert_eq!(key, "entry");
        let count = self.0.clone();
        let chunks = (range.start..range.end.unwrap_or(128)).map(move |i| {
            count.fetch_add(1, Ordering::SeqCst);
            if i == 4 {
                return Err(StorageError::Backend("read interrupted".into()));
            }
            Ok(vec![u8::try_from(i).unwrap()])
        });
        Ok(Box::pin(futures_lite::stream::iter(chunks)))
    }

    async fn put_blob(&self, _: &str, _: &[u8]) -> Result<(), StorageError> {
        panic!("unexpected whole write")
    }
    async fn get_blob(&self, _: &str) -> Result<Option<Vec<u8>>, StorageError> {
        panic!("unexpected whole read")
    }
    async fn delete_blob(&self, _: &str) -> Result<(), StorageError> {
        panic!("unexpected delete")
    }
    async fn blob_exists(&self, _: &str) -> Result<bool, StorageError> {
        panic!("unexpected precondition check")
    }
    async fn put_blob_stream(
        &self,
        key: &str,
        length: Option<u64>,
        mut chunks: BlobStream,
    ) -> Result<(), StorageError> {
        assert_eq!((key, length), ("entry", Some(128)));
        while let Some(chunk) = chunks.next().await {
            let data = chunk?;
            let index = self.0.fetch_add(1, Ordering::SeqCst);
            assert_eq!(data, [u8::try_from(index).unwrap()]);
        }
        Ok(())
    }
}

// WHY: Counting pulls after completion cannot detect an eagerly collected upload.
// WHAT: Each source pull requires the backend to have acknowledged the preceding byte.
#[valtron_test]
async fn provider_put_progresses_before_end() {
    let consumed = Arc::new(AtomicUsize::new(0));
    let store =
        foundation_db::StorageProvider::memory().with_blob_store(RecordingBlobs(consumed.clone()));
    let ack = consumed.clone();
    let body = futures_lite::stream::iter((0..128u8).map(move |index| {
        assert_eq!(ack.load(Ordering::SeqCst), usize::from(index));
        Ok(vec![index])
    }));
    store
        .put_blob_stream("entry", Some(128), Box::pin(body))
        .await
        .unwrap();
    assert_eq!(consumed.load(Ordering::SeqCst), 128);
}

// WHY: A stalled reader must not cause the provider to drain a whole object or range.
// WHAT: Full and ranged reads preserve lazy pulls, exclusive bounds, errors and early drop.
#[valtron_test]
async fn provider_get_progresses_before_end() {
    let pulls = Arc::new(AtomicUsize::new(0));
    let store =
        foundation_db::StorageProvider::memory().with_blob_store(RecordingBlobs(pulls.clone()));
    let mut body = store.get_blob_stream("entry").await.unwrap();
    assert_eq!(pulls.load(Ordering::SeqCst), 0);
    assert_eq!(body.next().await.unwrap().unwrap(), [0]);
    drop(body);
    assert_eq!(pulls.load(Ordering::SeqCst), 1);

    let mut part = store
        .get_blob_range(
            "entry",
            BlobRange {
                start: 3,
                end: Some(5),
            },
        )
        .await
        .unwrap();
    assert_eq!(pulls.load(Ordering::SeqCst), 1);
    assert_eq!(part.next().await.unwrap().unwrap(), [3]);
    assert!(
        matches!(part.next().await, Some(Err(StorageError::Backend(message))) if message == "read interrupted")
    );
    assert!(part.next().await.is_none());
    assert_eq!(pulls.load(Ordering::SeqCst), 3);
}

// WHY: The wrapper must preserve the R2 prefix, cursor and page limit.
// WHAT: Uploaded chunks are readable through the provider and only the next matching key is listed.
#[valtron_test]
async fn provider_forwards_blob_operations() {
    let (backend, _) = mock_blob_store();
    let store = foundation_db::StorageProvider::from_r2(backend);
    for key in ["a", "p/a", "p/b", "p/c", "z"] {
        let body = futures_lite::stream::iter([Ok(vec![1]), Ok(vec![2, 3])]);
        store
            .put_blob_stream(key, None, Box::pin(body))
            .await
            .unwrap();
    }
    let keys = store
        .list_blobs_after("p/", Some("p/a"), Some(1))
        .await
        .unwrap();
    assert_eq!(collect_keys(keys).await, ["p/b"]);
    assert_eq!(
        collect_bytes(store.get_blob_stream("p/b").await.unwrap()).await,
        [1, 2, 3]
    );
    let part = store
        .get_blob_range(
            "p/b",
            BlobRange {
                start: 1,
                end: Some(2),
            },
        )
        .await
        .unwrap();
    assert_eq!(collect_bytes(part).await, [2]);
    let tag = store.blob_etag("p/b").await.unwrap().unwrap();
    store
        .put_blob_conditionally("p/b", b"new", BlobPutCondition::IfMatch(tag.clone()))
        .await
        .unwrap();
    assert!(matches!(
        store
            .put_blob_conditionally("p/b", b"stale", BlobPutCondition::IfMatch(tag))
            .await,
        Err(StorageError::PreconditionFailed(_))
    ));
}

/// Accept one loopback request without reading its body.
fn accept_headers(listener: &TcpListener, method: &str) -> BufReader<TcpStream> {
    let mut input = BufReader::new(listener.accept().unwrap().0);
    let mut line = String::new();
    input.read_line(&mut line).unwrap();
    assert!(line.starts_with(method), "{line}");
    loop {
        line.clear();
        assert_ne!(input.read_line(&mut line).unwrap(), 0);
        if line == "\r\n" {
            break;
        }
        if line.trim_end().eq_ignore_ascii_case("expect: 100-continue") {
            input
                .get_mut()
                .write_all(b"HTTP/1.1 100 Continue\r\n\r\n")
                .unwrap();
        }
    }
    input
}

// WHY: A successful round trip alone cannot distinguish streaming from whole-body buffering.
// WHAT: Neither side releases the last byte until the other side receives the first bytes.
// Use eight threads (four task workers) so chunked streaming does not starve
// on 4-core Windows runners where blocking reads hold a worker thread.
#[valtron_test(threads = 8, timeout = 30_000)]
async fn provider_r2_moves_both_prefixes_before_their_tails() {
    use futures_util::task::AtomicWaker;
    use std::sync::atomic::AtomicBool;
    use std::task::Poll;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let store = foundation_db::StorageProvider::from_r2(R2Store::new_blob_with_base_url(
        "token", "acct", "bucket", "blobs", &base,
    ));
    let upload = Arc::new((AtomicBool::new(false), AtomicWaker::new()));
    let ack = upload.clone();
    let (release, wait) = std::sync::mpsc::channel();
    let prefix = vec![42u8; 64 * 1024];
    let expected = prefix.clone();
    let server = thread::spawn(move || {
        let mut request = accept_headers(&listener, "PUT ");
        let mut bytes = read_chunks(&mut request, |chunk| {
            if !chunk.is_empty() {
                ack.0.store(true, Ordering::Release);
                ack.1.wake();
            }
        });
        let last = [bytes.pop().unwrap()];
        assert_eq!(last, [99]);
        assert_eq!(bytes, expected);
        respond_body(request.get_mut(), "200 OK", &[], b"{}");
        drop(request);

        let mut response = accept_headers(&listener, "GET ").into_inner();
        write!(
            response,
            "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
            bytes.len() + 1
        )
        .unwrap();
        response.write_all(&bytes).unwrap();
        wait.recv_timeout(std::time::Duration::from_secs(15))
            .unwrap();
        response.write_all(&last).unwrap();
    });

    let tail = futures_util::stream::once(std::future::poll_fn(move |cx| {
        upload.1.register(cx.waker());
        if upload.0.load(Ordering::Acquire) {
            Poll::Ready(Ok(vec![99]))
        } else {
            Poll::Pending
        }
    }));
    let body = futures_lite::stream::once(Ok(prefix.clone())).chain(tail);
    store
        .put_blob_stream("entry", None, Box::pin(body))
        .await
        .unwrap();
    let mut result = store.get_blob_stream("entry").await.unwrap();
    let first = result.next().await.unwrap().unwrap();
    assert_eq!(first.first(), Some(&42));
    assert!(prefix.starts_with(&first));
    release.send(()).unwrap();
    let mut received = first;
    received.extend(collect_bytes(result).await);
    assert_eq!(received.pop(), Some(99));
    assert_eq!(received, prefix);
    server.join().unwrap();
}

/// The fixture releases one window at a time. The object spans many windows.
const DOWNLOAD_WINDOW: usize = 64 * 1024;

fn large_download_fixture() -> Vec<u8> {
    (0..(16 * DOWNLOAD_WINDOW))
        .map(|index| ((index * 23) ^ (index / 257)).to_le_bytes()[0])
        .collect()
}

struct LargeDownload {
    bytes: Arc<Vec<u8>>,
    emitted: Arc<AtomicUsize>,
}

#[async_trait::async_trait]
impl BlobStore for LargeDownload {
    async fn get_blob_stream(&self, key: &str) -> Result<BlobStream, StorageError> {
        assert_eq!(key, "large");
        let bytes = self.bytes.clone();
        let emitted = self.emitted.clone();
        Ok(Box::pin(futures_lite::stream::iter(
            (0..bytes.len())
                .step_by(DOWNLOAD_WINDOW)
                .map(move |offset| {
                    let chunk = bytes[offset..offset + DOWNLOAD_WINDOW].to_vec();
                    emitted.fetch_add(chunk.len(), Ordering::Release);
                    Ok(chunk)
                }),
        )))
    }

    async fn get_blob(&self, _: &str) -> Result<Option<Vec<u8>>, StorageError> {
        panic!("unexpected whole read")
    }

    async fn put_blob(&self, _: &str, _: &[u8]) -> Result<(), StorageError> {
        panic!("unexpected whole write")
    }

    async fn delete_blob(&self, _: &str) -> Result<(), StorageError> {
        panic!("unexpected delete")
    }

    async fn blob_exists(&self, _: &str) -> Result<bool, StorageError> {
        panic!("unexpected precondition check")
    }
}

async fn verify_stalled_download(
    mut stream: BlobStream,
    expected: &[u8],
    emitted: &AtomicUsize,
    mut acknowledge: impl FnMut(usize),
) {
    use sha2::{Digest, Sha256};

    let mut digest = Sha256::new();
    let mut consumed = 0;
    let mut peak = 0;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.unwrap();
        assert_ne!(chunk, [] as [u8; 0]);
        let end = consumed + chunk.len();
        assert_eq!(chunk, expected[consumed..end]);

        let sent = emitted.load(Ordering::Acquire);
        assert!(sent >= end);
        peak = peak.max(sent - consumed);
        assert!(peak <= DOWNLOAD_WINDOW);

        let window_complete = end == sent && end.is_multiple_of(DOWNLOAD_WINDOW);
        if window_complete {
            for _ in 0..8 {
                futures_lite::future::yield_now().await;
                assert_eq!(emitted.load(Ordering::Acquire), sent);
            }
        }
        digest.update(&chunk);
        drop(chunk);
        consumed = end;
        if window_complete {
            acknowledge(consumed);
        }
    }
    assert_eq!(consumed, expected.len());
    assert_eq!(emitted.load(Ordering::Acquire), consumed);
    assert_eq!(peak, DOWNLOAD_WINDOW);
    assert_eq!(digest.finalize(), Sha256::digest(expected));
}

// WHY: A wrapper must not prefetch data while its caller holds a chunk.
#[valtron_test(timeout = 30_000)]
async fn provider_large_download_stays_bounded_during_consumer_stalls() {
    let bytes = Arc::new(large_download_fixture());
    let emitted = Arc::new(AtomicUsize::new(0));
    let store = foundation_db::StorageProvider::memory().with_blob_store(LargeDownload {
        bytes: bytes.clone(),
        emitted: emitted.clone(),
    });

    let stream = store.get_blob_stream("large").await.unwrap();
    assert_eq!(emitted.load(Ordering::Acquire), 0);
    verify_stalled_download(stream, &bytes, &emitted, |_| {}).await;
}

// WHY: Each window must reach the caller before the mock sends the next one.
// The mock bounds the bytes it sends. This test cannot measure native transport buffers.
#[valtron_test(timeout = 30_000)]
async fn provider_native_r2_large_download_progresses_across_bounded_stalls() {
    use std::time::Duration;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let store = foundation_db::StorageProvider::from_r2(R2Store::new_blob_with_base_url(
        "token", "acct", "bucket", "blobs", &base,
    ));
    let bytes = Arc::new(large_download_fixture());
    let emitted = Arc::new(AtomicUsize::new(0));
    let (acknowledge, wait) = std::sync::mpsc::channel();
    let expected = bytes.clone();
    let sent = emitted.clone();
    let server = thread::spawn(move || {
        let mut response = accept_headers(&listener, "GET ").into_inner();
        response
            .set_write_timeout(Some(Duration::from_secs(15)))
            .unwrap();
        write!(
            response,
            "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
            expected.len()
        )
        .unwrap();

        for (index, chunk) in expected.chunks(DOWNLOAD_WINDOW).enumerate() {
            let end = (index + 1) * DOWNLOAD_WINDOW;
            sent.store(end, Ordering::Release);
            response.write_all(chunk).unwrap();
            assert_eq!(wait.recv_timeout(Duration::from_secs(15)).unwrap(), end);
        }
    });

    let stream = store.get_blob_stream("large").await.unwrap();
    verify_stalled_download(stream, &bytes, &emitted, |offset| {
        acknowledge.send(offset).unwrap();
    })
    .await;
    server.join().unwrap();
}

struct CountedResponse {
    wire: Vec<u8>,
    header_length: usize,
    read: AtomicUsize,
    consumed: AtomicUsize,
    peak: AtomicUsize,
}

#[derive(Clone)]
struct CountedConnection(Arc<CountedResponse>);

impl std::fmt::Debug for CountedConnection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CountedConnection").finish_non_exhaustive()
    }
}

impl Read for CountedConnection {
    fn read(&mut self, output: &mut [u8]) -> std::io::Result<usize> {
        let offset = self.0.read.load(Ordering::Acquire);
        let length = output.len().min(self.0.wire.len() - offset);
        let end = offset + length;
        output[..length].copy_from_slice(&self.0.wire[offset..end]);
        self.0.read.store(end, Ordering::Release);
        let body_read = end.saturating_sub(self.0.header_length);
        let consumed = self.0.consumed.load(Ordering::Acquire);
        self.0
            .peak
            .fetch_max(body_read.saturating_sub(consumed), Ordering::Relaxed);
        Ok(length)
    }
}

impl Write for CountedConnection {
    fn write(&mut self, input: &[u8]) -> std::io::Result<usize> {
        Ok(input.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl foundation_netio::native::connection::OverlayReadWrite for CountedConnection {
    fn clone_box(&self) -> Box<dyn foundation_netio::native::connection::OverlayReadWrite> {
        Box::new(self.clone())
    }

    fn local_addr(&self) -> std::net::SocketAddr {
        ([127, 0, 0, 1], 61111).into()
    }

    fn peer_addr(&self) -> std::net::SocketAddr {
        ([127, 0, 0, 1], 80).into()
    }

    fn set_read_waker(&self, wake: foundation_netio::native::connection::ConnWaker) {
        wake();
    }

    fn set_write_waker(&self, wake: foundation_netio::native::connection::ConnWaker) {
        wake();
    }

    fn readable(&self) -> bool {
        true
    }

    fn writable(&self) -> bool {
        true
    }

    fn should_pool(&self) -> bool {
        false
    }
}

impl foundation_netio::native::connection::Connector for CountedConnection {
    fn connect(
        &self,
        _: &str,
        _: u16,
        _: Option<std::time::Duration>,
    ) -> std::io::Result<foundation_netio::native::connection::Connection> {
        Ok(foundation_netio::native::connection::Connection::Overlay(
            Box::new(self.clone()),
        ))
    }
}

/// Count native ingress while the complete response is available and the caller stalls.
#[valtron_test(timeout = 30_000)]
async fn provider_native_r2_ungated_download_bounds_read_ahead() {
    use foundation_core::io::ioutils::DEFAULT_READ_SIZE;
    use foundation_netio::HttpClientBuilder;
    use sha2::{Digest, Sha256};

    let batch_size = DEFAULT_READ_SIZE / 2;
    // A body pull may fill its batch and leave one parser read buffered.
    let bound = batch_size + DEFAULT_READ_SIZE;
    let expected = large_download_fixture();
    let mut wire = format!(
        "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
        expected.len()
    )
    .into_bytes();
    let header_length = wire.len();
    wire.extend_from_slice(&expected);
    let response = Arc::new(CountedResponse {
        wire,
        header_length,
        read: AtomicUsize::new(0),
        consumed: AtomicUsize::new(0),
        peak: AtomicUsize::new(0),
    });
    let client = HttpClientBuilder::new()
        .batch_size(batch_size)
        .with_connector(Arc::new(CountedConnection(response.clone())))
        .build();
    let r2 = R2Store::new_blob_with_client("token", "bucket", "blobs", "http://127.0.0.1", client);
    let store = foundation_db::StorageProvider::from_r2(r2);
    let mut body = store.get_blob_stream("large").await.unwrap();
    let mut digest = Sha256::new();
    let mut consumed = 0;
    loop {
        let before_stall = response.read.load(Ordering::Acquire);
        for _ in 0..8 {
            futures_lite::future::yield_now().await;
            assert_eq!(response.read.load(Ordering::Acquire), before_stall);
        }
        assert!(response.peak.load(Ordering::Acquire) <= bound);

        let Some(chunk) = body.next().await else {
            break;
        };
        let chunk = chunk.unwrap();
        assert_ne!(chunk, [] as [u8; 0]);
        assert!(chunk.len() <= batch_size);
        let end = consumed + chunk.len();
        assert_eq!(chunk, expected[consumed..end]);
        digest.update(&chunk);
        drop(chunk);
        consumed = end;
        response.consumed.store(consumed, Ordering::Release);
    }

    assert_eq!(consumed, expected.len());
    assert_eq!(response.read.load(Ordering::Acquire), response.wire.len());
    assert_eq!(digest.finalize(), Sha256::digest(expected));
}

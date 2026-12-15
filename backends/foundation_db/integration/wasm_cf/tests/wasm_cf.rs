//! Contract tests for the Cloudflare wasm stores, on the REAL bindings.
//!
//! WHY: the D1, R2 and KV stores call the Workers bindings, whose type rules
//! differ from the REST clients. These tests run inside workerd under
//! `wrangler dev --local`, against real local D1, R2 and KV storage. No stub.
//! WHAT: the same get/set/list/batch/take/blob range/conditional put contract
//! the native stores have, plus the D1 integer type and precision rules.
//! HOW: the testbed worker sets `globalThis.__CF_TEST_ENV__` to the worker
//! `env`; the helpers in this crate build each store over `env.DB`, `env.BUCKET`
//! and `env.KV`.

#![cfg(target_arch = "wasm32")]

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::future::Future;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::task::Poll;

use foundation_db::traits::{BlobPutCondition, BlobRange, BlobStream};
use foundation_db::{
    BlobStore, CfD1R2DocumentStore, D1WasmStorage, DataValue, DocumentStore, KVWasmStorage,
    KeyValueStore, QueryStore, R2Bucket, R2WasmStorage, StorageBackend, StorageError,
    StorageProvider,
};
use foundation_db_wasm_cf_tests::{d1, kv, r2};
use futures_lite::StreamExt;
use js_sys::{Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{ReadableStream, UnderlyingSource};

/// A fresh identifier per call: the local D1 and R2 state persists between runs.
fn unique(prefix: &str) -> String {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let count = NEXT.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}_{}_{count}", js_sys::Date::now() as u64)
}

async fn d1_store(prefix: &str) -> D1WasmStorage {
    let db = Arc::new(d1("DB"));
    let provider = StorageProvider::new(StorageBackend::D1Wasm {
        db: Arc::clone(&db),
        table_prefix: prefix.to_string(),
    })
    .await
    .expect("D1 provider");
    provider.init_schema_async().await.expect("D1 schema");
    D1WasmStorage::new(db, prefix)
}

async fn collect_blob_keys(store: &R2WasmStorage, prefix: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let mut stream = store
        .list_blobs_after(prefix, None, None)
        .await
        .expect("R2 list");
    while let Some(key) = stream.next().await {
        keys.push(key.expect("R2 listed key"));
    }
    keys
}

struct PendingPull {
    resolve: js_sys::Function,
    reject: js_sys::Function,
}

#[derive(Default)]
struct BodyMetrics {
    pulls: Cell<u32>,
    emitted_bytes: Cell<usize>,
    consumed_bytes: Cell<usize>,
    peak_in_flight_bytes: Cell<usize>,
}

struct BodyProbe {
    stream: ReadableStream,
    metrics: Rc<BodyMetrics>,
    pending_pull: Rc<RefCell<Option<PendingPull>>>,
    cancelled: Rc<Cell<bool>>,
}

fn stalled_body(chunks: Vec<Vec<u8>>) -> BodyProbe {
    let chunks = Rc::new(RefCell::new(VecDeque::from(chunks)));
    let pending_pull = Rc::new(RefCell::new(None::<PendingPull>));
    let metrics = Rc::new(BodyMetrics::default());
    let cancelled = Rc::new(Cell::new(false));

    let pull = {
        let chunks = Rc::clone(&chunks);
        let pending_pull = Rc::clone(&pending_pull);
        let metrics = Rc::clone(&metrics);
        Closure::<dyn FnMut(JsValue) -> Promise>::new(move |controller: JsValue| {
            metrics.pulls.set(metrics.pulls.get() + 1);
            if let Some(bytes) = chunks.borrow_mut().pop_front() {
                let emitted_bytes = metrics.emitted_bytes.get() + bytes.len();
                metrics.emitted_bytes.set(emitted_bytes);
                let in_flight_bytes = emitted_bytes - metrics.consumed_bytes.get();
                metrics
                    .peak_in_flight_bytes
                    .set(metrics.peak_in_flight_bytes.get().max(in_flight_bytes));
                let controller: web_sys::ReadableStreamDefaultController =
                    controller.unchecked_into();
                let bytes = Uint8Array::from(bytes.as_slice());
                controller
                    .enqueue_with_chunk(&bytes)
                    .expect("enqueue test chunk");
                return Promise::resolve(&JsValue::UNDEFINED);
            }
            Promise::new(&mut |resolve, reject| {
                *pending_pull.borrow_mut() = Some(PendingPull { resolve, reject });
            })
        })
    };
    let cancel = {
        let pending_pull = Rc::clone(&pending_pull);
        let cancelled = Rc::clone(&cancelled);
        Closure::<dyn FnMut(JsValue)>::new(move |_reason| {
            cancelled.set(true);
            if let Some(pull) = pending_pull.borrow_mut().take() {
                pull.resolve
                    .call0(&JsValue::UNDEFINED)
                    .expect("resolve cancelled pull");
            }
        })
    };

    let source = UnderlyingSource::new();
    source.set_pull(pull.into_js_value().unchecked_ref());
    source.set_cancel(cancel.into_js_value().unchecked_ref());
    let stream = ReadableStream::new_with_underlying_source(&source).expect("test body stream");
    BodyProbe {
        stream,
        metrics,
        pending_pull,
        cancelled,
    }
}

fn bucket_for_body(stream: ReadableStream) -> R2Bucket {
    let body = Object::new();
    Reflect::set(body.as_ref(), &JsValue::from_str("body"), stream.as_ref()).expect("set R2 body");
    let body = JsValue::from(body);
    let get = Closure::<dyn FnMut(JsValue) -> Promise>::new(move |_key| Promise::resolve(&body));
    let bucket = Object::new();
    Reflect::set(bucket.as_ref(), &JsValue::from_str("get"), get.as_ref()).expect("set R2 get");
    get.forget();
    bucket.unchecked_into()
}

async fn yield_to_worker_loop() {
    let _ = wasm_bindgen_futures::JsFuture::from(Promise::resolve(&JsValue::UNDEFINED)).await;
}

async fn collect_blob_stream(mut stream: BlobStream) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    while let Some(chunk) = stream.next().await {
        bytes.extend(chunk.map_err(|error| error.to_string())?);
    }
    Ok(bytes)
}

async fn poll_one_read_pending(stream: &mut BlobStream) {
    let mut read = Box::pin(stream.next());
    let is_pending = futures_lite::future::poll_fn(|context| match read.as_mut().poll(context) {
        Poll::Pending => Poll::Ready(true),
        Poll::Ready(_) => Poll::Ready(false),
    })
    .await;
    assert!(is_pending, "the controlled tail read stays pending");
}

#[wasm_bindgen_test]
async fn d1_kv_contract() {
    let prefix = unique("d1kv");
    let store = d1_store(&prefix).await;

    assert!(store.get::<String>("missing").await.unwrap().is_none());

    store.set("k1", "v1".to_string()).await.unwrap();
    store.set("k2", "v2".to_string()).await.unwrap();
    assert_eq!(store.get::<String>("k1").await.unwrap(), Some("v1".into()));
    assert!(store.exists("k1").await.unwrap());
    assert!(!store.exists("missing").await.unwrap());

    let mut keys = store.list_keys(Some("k")).await.unwrap();
    let mut seen = Vec::new();
    while let Some(key) = keys.next().await {
        seen.push(key.unwrap());
    }
    assert_eq!(seen, vec!["k1".to_string(), "k2".to_string()]);

    // `take` is one statement, so exactly one concurrent caller gets the value.
    assert_eq!(
        store.take::<String>("k1").await.unwrap(),
        Some("v1".to_string())
    );
    assert!(store.get::<String>("k1").await.unwrap().is_none());

    store.delete("k2").await.unwrap();
    assert!(!store.exists("k2").await.unwrap());
}

#[wasm_bindgen_test]
async fn d1_blob_contract() {
    let prefix = unique("d1blob");
    let store = d1_store(&prefix).await;
    let data = b"hello d1 blob".to_vec();

    store.put_blob("blob", &data).await.unwrap();
    assert!(store.blob_exists("blob").await.unwrap());
    assert_eq!(store.get_blob("blob").await.unwrap(), Some(data.clone()));

    let stream = store.get_blob_stream("blob").await.unwrap();
    assert_eq!(collect_blob_stream(stream).await.unwrap(), data);

    // The default range read slices the whole object.
    let mut range = store
        .get_blob_range(
            "blob",
            BlobRange {
                start: 6,
                end: Some(8),
            },
        )
        .await
        .unwrap();
    let mut slice = Vec::new();
    while let Some(chunk) = range.next().await {
        slice.extend(chunk.unwrap());
    }
    assert_eq!(slice, b"d1".to_vec());

    store.delete_blob("blob").await.unwrap();
    assert!(store.get_blob("blob").await.unwrap().is_none());
}

/// E1: an integer parameter is stored as INTEGER in an untyped column, and the
/// full `i64` range round-trips exactly. Read it back with `CAST(v AS TEXT)`,
/// because the binding returns an INTEGER column as a JS number (a double).
#[wasm_bindgen_test]
async fn d1_integer_types_and_i64_precision() {
    let store = d1_store(&unique("d1int")).await;
    let table = unique("ints");
    store
        .execute_batch(&format!("CREATE TABLE {table} (v)"))
        .await
        .unwrap();

    let values = [i64::MAX, i64::MIN, (1_i64 << 53) + 1, 42];
    for value in values {
        store
            .execute(
                &format!("INSERT INTO {table} (v) VALUES (?)"),
                &[DataValue::Integer(value)],
            )
            .await
            .unwrap();
    }

    let mut rows = store
        .query(
            &format!(
                "SELECT typeof(v) AS kind, CAST(v AS TEXT) AS text FROM {table} ORDER BY rowid"
            ),
            &[],
        )
        .await
        .unwrap();
    let mut seen = Vec::new();
    while let Some(row) = rows.next().await {
        let row = row.unwrap();
        let kind: String = row.get_by_name("kind").unwrap();
        let text: String = row.get_by_name("text").unwrap();
        seen.push((kind, text));
    }
    let expected: Vec<(String, String)> = values
        .iter()
        .map(|value| ("integer".to_string(), value.to_string()))
        .collect();
    assert_eq!(seen, expected);
}

#[wasm_bindgen_test]
async fn r2_blob_contract() {
    let store = R2WasmStorage::new(r2("BUCKET"), &unique("r2blob"));
    let data = b"hello r2 blob".to_vec();

    store.put_blob("blob", &data).await.unwrap();
    assert!(store.blob_exists("blob").await.unwrap());
    assert_eq!(store.get_blob("blob").await.unwrap(), Some(data.clone()));

    store.put_blob("other", b"second").await.unwrap();
    let mut keys = collect_blob_keys(&store, "").await;
    keys.sort();
    assert_eq!(keys, vec!["blob".to_string(), "other".to_string()]);

    let etag = store.blob_etag("blob").await.unwrap();
    assert!(etag.is_some(), "R2 exposes an ETag");

    let mut range = store
        .get_blob_range(
            "blob",
            BlobRange {
                start: 6,
                end: Some(8),
            },
        )
        .await
        .unwrap();
    let mut slice = Vec::new();
    while let Some(chunk) = range.next().await {
        slice.extend(chunk.unwrap());
    }
    assert_eq!(slice, b"r2".to_vec());

    store.delete_blob("blob").await.unwrap();
    assert!(store.get_blob("blob").await.unwrap().is_none());
}

#[wasm_bindgen_test]
async fn worker_r2_body_stream_returns_chunks_and_cancels_a_stalled_tail() {
    let probe = stalled_body(vec![b"first chunk".to_vec()]);
    let storage = R2WasmStorage::new(bucket_for_body(probe.stream.clone()), "r2stream")
        .with_max_read_chunk_bytes(16)
        .with_max_read_body_bytes(32);
    let mut body = storage
        .get_blob_stream("object")
        .await
        .expect("stream body");

    assert_eq!(
        body.next().await.expect("first item").expect("first chunk"),
        b"first chunk"
    );
    assert!(
        probe.metrics.pulls.get() >= 1,
        "the reader requests the first chunk"
    );
    poll_one_read_pending(&mut body).await;

    drop(body);
    yield_to_worker_loop().await;
    assert!(
        probe.cancelled.get(),
        "dropping the stream cancels the source"
    );
}

async fn check_stalled_consumer(store: &dyn BlobStore, probe: &BodyProbe, chunks: &[Vec<u8>]) {
    let mut body = store.get_blob_stream("object").await.expect("stream body");
    let chunk_bytes = chunks[0].len();
    let total_bytes = chunk_bytes * chunks.len();

    for (index, expected) in chunks.iter().enumerate() {
        let chunk = body.next().await.expect("next item").expect("body chunk");
        assert_eq!(&chunk, expected);
        probe.metrics.consumed_bytes.set((index + 1) * chunk_bytes);

        // The JavaScript stream can queue one chunk before the caller polls again.
        yield_to_worker_loop().await;
        let pulls = probe.metrics.pulls.get();
        for _ in 0..4 {
            yield_to_worker_loop().await;
            assert_eq!(
                probe.metrics.pulls.get(),
                pulls,
                "no reads during the stall"
            );
        }
        assert!(
            usize::try_from(pulls).unwrap() <= index + 2,
            "the source pulls at most one chunk ahead of the caller"
        );
        assert!(
            probe.metrics.emitted_bytes.get() - probe.metrics.consumed_bytes.get() <= chunk_bytes,
            "at most one chunk remains in flight after the caller consumes a chunk"
        );
    }

    let peak = probe.metrics.peak_in_flight_bytes.get();
    assert_eq!(probe.metrics.emitted_bytes.get(), total_bytes);
    assert!((chunk_bytes..=2 * chunk_bytes).contains(&peak));
    assert!(
        peak < total_bytes,
        "the source never has a whole body in flight"
    );
    drop(body);
    yield_to_worker_loop().await;
    assert!(probe.cancelled.get(), "drop cancels the stalled tail");
}

async fn check_rejected_source(store: &dyn BlobStore, probe: &BodyProbe) {
    let mut body = store.get_blob_stream("object").await.expect("stream body");
    assert_eq!(
        body.next().await.expect("first item").expect("first chunk"),
        b"first chunk"
    );
    poll_one_read_pending(&mut body).await;
    yield_to_worker_loop().await;
    probe
        .pending_pull
        .borrow_mut()
        .take()
        .expect("pending source pull")
        .reject
        .call1(
            &JsValue::UNDEFINED,
            &JsValue::from_str("test source rejected"),
        )
        .expect("reject the source pull");

    let error = body
        .next()
        .await
        .expect("terminal error")
        .expect_err("source read fails");
    let StorageError::Backend(message) = error else {
        panic!("expected a backend error, got {error:?}");
    };
    assert!(message.contains("R2 body read failed"));
    assert!(message.contains("test source rejected"));
    let pulls = probe.metrics.pulls.get();
    assert!(body.next().await.is_none(), "the error ends the stream");
    yield_to_worker_loop().await;
    assert_eq!(
        probe.metrics.pulls.get(),
        pulls,
        "no retry after the terminal error"
    );
}

#[wasm_bindgen_test]
async fn worker_r2_direct_and_wrapped_reads_stay_bounded_during_consumer_stalls() {
    let chunks: Vec<_> = (0_u8..6).map(|index| vec![index; 16]).collect();
    let direct = stalled_body(chunks.clone());
    let storage = R2WasmStorage::new(bucket_for_body(direct.stream.clone()), "bounded-read")
        .with_max_read_chunk_bytes(16)
        .with_max_read_body_bytes(96);
    check_stalled_consumer(&storage, &direct, &chunks).await;

    let wrapped = stalled_body(chunks.clone());
    let provider = StorageProvider::new(StorageBackend::R2Wasm {
        bucket: bucket_for_body(wrapped.stream.clone()),
        prefix: "bounded-read".to_string(),
    })
    .await
    .expect("R2 provider");
    check_stalled_consumer(&provider, &wrapped, &chunks).await;
}

#[wasm_bindgen_test]
async fn worker_r2_direct_and_wrapped_reads_preserve_terminal_source_errors() {
    let direct = stalled_body(vec![b"first chunk".to_vec()]);
    let storage = R2WasmStorage::new(bucket_for_body(direct.stream.clone()), "reject-read");
    check_rejected_source(&storage, &direct).await;

    let wrapped = stalled_body(vec![b"first chunk".to_vec()]);
    let provider = StorageProvider::new(StorageBackend::R2Wasm {
        bucket: bucket_for_body(wrapped.stream.clone()),
        prefix: "reject-read".to_string(),
    })
    .await
    .expect("R2 provider");
    check_rejected_source(&provider, &wrapped).await;
}

#[wasm_bindgen_test]
async fn worker_r2_body_stream_rejects_chunk_and_total_limits() {
    let oversized = stalled_body(vec![vec![7; 5]]);
    let storage = R2WasmStorage::new(bucket_for_body(oversized.stream.clone()), "r2limits")
        .with_max_read_chunk_bytes(4)
        .with_max_read_body_bytes(8);
    let mut body = storage
        .get_blob_stream("oversized")
        .await
        .expect("stream body");
    let error = body
        .next()
        .await
        .expect("oversized chunk result")
        .expect_err("oversized chunk fails before copying");
    assert!(error.to_string().contains("chunk exceeds configured limit"));
    drop(body);
    yield_to_worker_loop().await;
    assert!(
        oversized.cancelled.get(),
        "a rejected chunk cancels the reader"
    );

    let too_long = stalled_body(vec![vec![1; 3], vec![2; 3]]);
    let storage = R2WasmStorage::new(bucket_for_body(too_long.stream.clone()), "r2limits")
        .with_max_read_chunk_bytes(3)
        .with_max_read_body_bytes(4);
    let mut body = storage
        .get_blob_stream("too-long")
        .await
        .expect("stream body");
    let first = body.next().await.expect("first item").expect("first chunk");
    assert_eq!(first.len(), 3);
    let error = body
        .next()
        .await
        .expect("limit error item")
        .expect_err("total read limit applies before copying");
    assert!(error.to_string().contains("exceeds configured read limit"));
    drop(body);
    yield_to_worker_loop().await;
    assert!(
        too_long.cancelled.get(),
        "a total-limit error cancels the reader"
    );
}

#[wasm_bindgen_test]
async fn worker_r2_ranges_validate_bounds_and_return_exact_bytes() {
    let prefix = unique("r2range");
    let store = R2WasmStorage::new(r2("BUCKET"), &prefix)
        .with_max_read_chunk_bytes(1024)
        .with_max_read_body_bytes(32);
    store.put_blob("object", b"abcdefghij").await.unwrap();

    let range = store
        .get_blob_range(
            "object",
            BlobRange {
                start: 2,
                end: Some(7),
            },
        )
        .await
        .expect("valid range");
    assert_eq!(collect_blob_stream(range).await.unwrap(), b"cdefg");

    let invalid = store
        .get_blob_range(
            "object",
            BlobRange {
                start: 7,
                end: Some(6),
            },
        )
        .await;
    assert!(invalid.is_err(), "a reversed range fails");

    let too_large = R2WasmStorage::new(r2("BUCKET"), &prefix)
        .with_max_read_body_bytes(4)
        .get_blob_range(
            "object",
            BlobRange {
                start: 0,
                end: Some(5),
            },
        )
        .await;
    assert!(
        too_large.is_err(),
        "a range over the configured limit fails"
    );

    let unsafe_offset = store
        .get_blob_range(
            "object",
            BlobRange {
                start: (1_u64 << 53),
                end: None,
            },
        )
        .await;
    assert!(unsafe_offset.is_err(), "an inexact JavaScript offset fails");
}

#[wasm_bindgen_test]
async fn r2_wasm_provider_forwards_a_stream_before_the_body_finishes() {
    let probe = stalled_body(vec![b"first chunk".to_vec()]);
    let provider = StorageProvider::new(StorageBackend::R2Wasm {
        bucket: bucket_for_body(probe.stream.clone()),
        prefix: "wrapped-r2".to_string(),
    })
    .await
    .expect("R2 provider");
    let mut body = provider
        .get_blob_stream("object")
        .await
        .expect("wrapped stream");

    assert_eq!(
        body.next().await.expect("first item").expect("first chunk"),
        b"first chunk"
    );
    poll_one_read_pending(&mut body).await;
    drop(body);
    yield_to_worker_loop().await;
    assert!(
        probe.cancelled.get(),
        "the wrapper preserves reader cancellation"
    );
}

#[wasm_bindgen_test]
async fn r2_wasm_provider_streams_real_ranges() {
    let prefix = unique("r2wrapped");
    let provider = StorageProvider::new(StorageBackend::R2Wasm {
        bucket: r2("BUCKET"),
        prefix,
    })
    .await
    .expect("R2 provider");
    provider.put_blob("object", b"abcdefghij").await.unwrap();

    let stream = provider.get_blob_stream("object").await.unwrap();
    assert_eq!(collect_blob_stream(stream).await.unwrap(), b"abcdefghij");
    let range = provider
        .get_blob_range(
            "object",
            BlobRange {
                start: 3,
                end: Some(6),
            },
        )
        .await
        .expect("wrapped range");
    assert_eq!(collect_blob_stream(range).await.unwrap(), b"def");
}

/// R2's conditional put contract, on the real binding. The store uses the
/// trait's check-then-write default (non-atomic) and reports a failed
/// precondition, because workerd's local R2 binding enforces `onlyIf` but
/// resolves the promise instead of rejecting when the condition fails.
#[wasm_bindgen_test]
async fn r2_conditional_put_and_etag() {
    let store = R2WasmStorage::new(r2("BUCKET"), &unique("r2cond"));
    let first = b"first".to_vec();

    store
        .put_blob_conditionally("object", &first, BlobPutCondition::IfNoneMatch)
        .await
        .unwrap();
    assert!(
        store
            .put_blob_conditionally("object", b"second", BlobPutCondition::IfNoneMatch)
            .await
            .is_err(),
        "an existing object fails IfNoneMatch"
    );

    let etag = store.blob_etag("object").await.unwrap().expect("ETag");
    store
        .put_blob_conditionally("object", b"second", BlobPutCondition::IfMatch(etag.clone()))
        .await
        .unwrap();
    assert_eq!(
        store.get_blob("object").await.unwrap(),
        Some(b"second".to_vec())
    );

    assert!(
        store
            .put_blob_conditionally("object", b"stale", BlobPutCondition::IfMatch(etag))
            .await
            .is_err(),
        "a stale ETag fails IfMatch"
    );
    assert_eq!(
        store.get_blob("object").await.unwrap(),
        Some(b"second".to_vec())
    );
}

#[wasm_bindgen_test]
async fn kv_contract() {
    let store = KVWasmStorage::new(kv("KV"), &unique("kv"));
    assert!(store.get::<String>("missing").await.unwrap().is_none());

    store.set("k1", "v1".to_string()).await.unwrap();
    store.set("k2", "v2".to_string()).await.unwrap();
    assert_eq!(store.get::<String>("k1").await.unwrap(), Some("v1".into()));
    assert!(store.exists("k1").await.unwrap());

    let mut keys = store.list_keys(Some("k")).await.unwrap();
    let mut seen = Vec::new();
    while let Some(key) = keys.next().await {
        seen.push(key.unwrap());
    }
    seen.sort();
    assert_eq!(seen, vec!["k1".to_string(), "k2".to_string()]);

    // KV has no conditional delete, so `take` is a documented read-then-delete.
    assert_eq!(
        store.take::<String>("k1").await.unwrap(),
        Some("v1".to_string())
    );
    store.delete("k2").await.unwrap();
    assert!(!store.exists("k2").await.unwrap());
}

#[wasm_bindgen_test]
async fn d1r2_document_store_round_trip() {
    let table = unique("docs");
    let d1 = d1_store(&unique("cfdocs")).await;
    let r2 = R2WasmStorage::new(r2("BUCKET"), &unique("cfdocs_bucket"));
    d1.execute_batch(&format!(
        "CREATE TABLE {table} (\
            id INTEGER PRIMARY KEY AUTOINCREMENT, \
            collection_key TEXT NOT NULL, \
            doc_id TEXT NOT NULL, \
            content TEXT NOT NULL, \
            metadata TEXT NOT NULL DEFAULT '{{}}', \
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP, \
            title TEXT, summary TEXT, record_type TEXT, r2_key TEXT); \
         CREATE UNIQUE INDEX idx_{table}_collection_doc_id \
            ON {table}(collection_key, doc_id)"
    ))
    .await
    .unwrap();
    let store = CfD1R2DocumentStore::new(d1, r2).with_table(&table);

    let key = unique("collection");
    store
        .append(&key, serde_json::json!({ "n": 0 }))
        .await
        .unwrap();
    store
        .append(&key, serde_json::json!({ "n": 1 }))
        .await
        .unwrap();

    let docs = store.scan_documents(&key, 10).await.unwrap();
    assert_eq!(docs.len(), 2);
    // `scan_documents` is newest-first.
    let newest: serde_json::Value = serde_json::from_str(&docs[0].content).unwrap();
    let oldest: serde_json::Value = serde_json::from_str(&docs[1].content).unwrap();
    assert_eq!(newest, serde_json::json!({ "n": 1 }));
    assert_eq!(oldest, serde_json::json!({ "n": 0 }));

    // Past the 4 KB page threshold the content moves to R2 and reads back.
    let big = "x".repeat(5 * 1024);
    let appended = store
        .append(&key, serde_json::json!({ "big": big }))
        .await
        .unwrap();
    let read = store
        .scan_documents_from(&key, &appended.id, 1)
        .await
        .unwrap();
    assert_eq!(read.len(), 1);
    let content: serde_json::Value = serde_json::from_str(&read[0].content).unwrap();
    assert_eq!(content, serde_json::json!({ "big": big }));
}

/// #940: the R2 upload streams a 20 MiB body in parts.
///
/// The source yields 5 MiB per pull, so the stream is pulled once per part,
/// never prefetched: the buffer holds at most one part. R2 chooses its own
/// multipart boundaries from the stream.
#[wasm_bindgen_test]
async fn r2_put_blob_stream_uploads_twenty_mib_in_parts() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::task::Poll;

    use foundation_db::traits::BlobStream;

    const PART: usize = 5 * 1024 * 1024;
    const PARTS: u32 = 4; // 20 MiB

    let produced = Arc::new(AtomicU32::new(0));
    let count = Arc::clone(&produced);
    let chunks: BlobStream = Box::pin(futures_lite::stream::poll_fn(move |_| {
        let n = count.fetch_add(1, Ordering::SeqCst);
        if n < PARTS {
            Poll::Ready(Some(Ok(vec![7u8; PART])))
        } else {
            Poll::Ready(None)
        }
    }));

    let store = R2WasmStorage::new(r2("BUCKET"), &unique("r2stream"))
        .with_part_size(PART)
        .with_max_read_body_bytes(PART * usize::try_from(PARTS).expect("part count fits usize"));
    store
        .put_blob_stream("parts", None, chunks)
        .await
        .expect("the streamed put");

    assert_eq!(
        produced.load(Ordering::SeqCst),
        PARTS + 1,
        "one pull per part and one for the end; nothing is prefetched"
    );
    assert_eq!(
        store.last_part_count(),
        PARTS,
        "one R2 multipart part for each 5 MiB chunk, and nothing buffered ahead"
    );
    let body = store
        .get_blob("parts")
        .await
        .expect("read the object")
        .expect("the object exists");
    assert_eq!(
        body.len(),
        PART * usize::try_from(PARTS).unwrap_or(0),
        "20 MiB arrives"
    );
}

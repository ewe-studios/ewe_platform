//! The create task defers its record writes to the host.
//!
//! A Durable Object (DO) storage promise settles only on the DO's own async
//! task. The create task is a valtron task, and the wake of that promise never
//! reaches it. The create task therefore calls `RecordWriter::defer` and
//! returns at once. The host flushes the queue before it reports success.
//!
//! B1: a writer whose flush never completes does not stall the create task.
//! B2: the record lands before the caller sees `created`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use foundation_connectrpc::{Request, RpcCtx};
use foundation_core::url::Uri;
use foundation_netio::shared::http::{Proto, SimpleHeader, SimpleIncomingRequest, SimpleMethod};
use foundation_sandbox::shared::cloudflare::store::SANDBOX_KEY;
use foundation_sandbox::shared::cloudflare::testing::{response_status, MemoryDoStorage};
use foundation_sandbox::shared::cloudflare::HttpRequestParts;
use foundation_sandbox::shared::cloudflare::{CloudflareHost, DoControlPlane, DoStorage};
use foundation_sandbox::shared::control::service::ControlService;
use foundation_sandbox::shared::control::{DeferredRecord, RecordWriter, SandboxState};
use foundation_sandbox::shared::driver::StoredRecord;
use foundation_sandbox::shared::error::SandboxResult;
use foundation_sandbox::shared::ids::SandboxId;
use foundation_sandbox::shared::rpc::messages::{CreateEvent, CreateRequest};
use foundation_sandbox::shared::rpc::SandboxService;
use foundation_sandbox::shared::{BoxByteStream, BoxFuture};
use futures::future::{select, Either};
use futures::StreamExt;

use super::support::{self, block_on, spec, Harness};

/// A record writer that records its calls and can make every flush wait.
struct RecordingWriter {
    queue: Mutex<Vec<DeferredRecord>>,
    flushed: Mutex<Vec<DeferredRecord>>,
    hang: AtomicBool,
}

impl RecordingWriter {
    fn settled() -> Self {
        Self {
            queue: Mutex::new(Vec::new()),
            flushed: Mutex::new(Vec::new()),
            hang: AtomicBool::new(false),
        }
    }

    fn hanging() -> Self {
        let writer = Self::settled();
        writer.hang.store(true, Ordering::SeqCst);
        writer
    }

    /// The operations that a flush wrote, in order.
    fn flushed(&self) -> Vec<DeferredRecord> {
        self.flushed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

impl RecordWriter for RecordingWriter {
    fn defer(&self, record: StoredRecord) {
        self.queue
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(DeferredRecord::Put(Box::new(record)));
    }

    fn defer_remove(&self, id: SandboxId) {
        self.queue
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(DeferredRecord::Remove(id));
    }

    fn flush(&self) -> BoxFuture<'_, SandboxResult<()>> {
        if self.hang.load(Ordering::SeqCst) {
            return Box::pin(std::future::pending());
        }
        let batch = std::mem::take(
            &mut *self
                .queue
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        self.flushed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .extend(batch);
        Box::pin(async move { Ok(()) })
    }
}

/// A DO storage whose record writes wait forever after the test arms it.
struct SwitchStorage {
    values: MemoryDoStorage,
    hang: AtomicBool,
}

impl SwitchStorage {
    fn new() -> Self {
        Self {
            values: MemoryDoStorage::new(),
            hang: AtomicBool::new(false),
        }
    }

    fn hang(&self) {
        self.hang.store(true, Ordering::SeqCst);
    }
}

impl DoStorage for SwitchStorage {
    fn get(&self, key: &str) -> BoxFuture<'_, SandboxResult<Option<Vec<u8>>>> {
        let key = key.to_string();
        Box::pin(async move { Ok(self.values.value(&key)) })
    }

    fn put(&self, key: &str, value: Vec<u8>) -> BoxFuture<'_, SandboxResult<()>> {
        if key == SANDBOX_KEY && self.hang.load(Ordering::SeqCst) {
            return Box::pin(std::future::pending());
        }
        self.values.insert(key, value);
        Box::pin(async { Ok(()) })
    }

    fn delete(&self, key: &str) -> BoxFuture<'_, SandboxResult<()>> {
        let key = key.to_string();
        Box::pin(async move { DoStorage::delete(&self.values, &key).await })
    }
}

/// A future that fires after a fixed wall-clock wait.
///
/// The watchdog does not use the valtron pool: a plain thread sets the flag and
/// wakes the one waiter. A stalled create then fails the test at once.
struct Watchdog {
    done: Arc<AtomicBool>,
    waker: Arc<Mutex<Option<Waker>>>,
}

impl std::future::Future for Watchdog {
    type Output = ();

    fn poll(self: std::pin::Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.done.load(Ordering::SeqCst) {
            return Poll::Ready(());
        }
        *self
            .waker
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(context.waker().clone());
        if self.done.load(Ordering::SeqCst) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    }
}

fn watchdog(after: Duration) -> Watchdog {
    let done = Arc::new(AtomicBool::new(false));
    let waker: Arc<Mutex<Option<Waker>>> = Arc::new(Mutex::new(None));
    let thread_done = Arc::clone(&done);
    let thread_waker = Arc::clone(&waker);
    std::thread::spawn(move || {
        std::thread::sleep(after);
        thread_done.store(true, Ordering::SeqCst);
        if let Some(waker) = thread_waker
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
        {
            waker.wake();
        }
    });
    Watchdog { done, waker }
}

/// One `Create` request in Connect streaming JSON.
fn create_request() -> HttpRequestParts {
    let path = "/ewe.sandbox.control.v1.SandboxService/Create";
    let full = format!("http://worker.local{path}");
    let uri = Uri::parse(&full).expect("the test URL parses");
    let body = serde_json::to_vec(&CreateRequest { spec: spec() }).unwrap_or_default();
    let mut framed = Vec::with_capacity(body.len() + 5);
    framed.push(0);
    framed.extend_from_slice(&u32::try_from(body.len()).unwrap_or(u32::MAX).to_be_bytes());
    framed.extend_from_slice(&body);
    SimpleIncomingRequest::builder()
        .with_plain_url(path)
        .with_uri(uri)
        .with_method(SimpleMethod::POST)
        .add_header(SimpleHeader::CONTENT_TYPE, "application/connect+json")
        .add_header(SimpleHeader::custom("connect-protocol-version"), "1")
        .with_body_bytes(framed)
        .with_proto(Proto::HTTP11)
        .build()
        .expect("the test request builds")
}

/// Opens a DO whose record writes go to `writer`.
fn planner(
    harness: &Harness,
    storage: &Arc<SwitchStorage>,
    writer: Arc<RecordingWriter>,
) -> DoControlPlane {
    let storage: Arc<dyn DoStorage> = Arc::<SwitchStorage>::clone(storage);
    let host = CloudflareHost {
        container: Arc::clone(&harness.host.container),
        storage,
        alarm: Arc::clone(&harness.host.alarm),
        index: Arc::clone(&harness.host.index),
        service: None,
        record_writer: writer,
        slave_probe: Arc::new(foundation_sandbox::shared::control::HostSlaveProbe::new()),
        config: Arc::clone(&harness.host.config),
    };
    block_on(DoControlPlane::open(
        harness.ctx.clone(),
        host,
        Some(harness.id()),
        support::limits(),
    ))
    .expect("the DO control plane opens")
    .expect("the DO has a stored identifier")
}

/// B1: a writer whose flush never completes does not stall the create task.
///
/// Fails on the old code: the create task awaited the Durable Object storage
/// write, whose wake never reaches the valtron queue.
#[test]
fn the_create_task_never_awaits_the_store() {
    let h = Harness::new(97, true, false);
    let storage = Arc::new(SwitchStorage::new());
    let writer = Arc::new(RecordingWriter::hanging());
    let planner = planner(&h, &storage, Arc::clone(&writer));
    let service = ControlService::new(planner.sandboxes(), support::limits());

    let response = block_on(service.create(
        RpcCtx::client(h.ctx.clone()),
        Request::new(CreateRequest { spec: spec() }),
    ))
    .expect("the create stream opens");
    // Every record write now waits forever, as a Durable Object promise does.
    // The host writes the first record on its own async task before the stream
    // starts; the create task must not await any later write.
    storage.hang();

    let drain = Box::pin(futures::StreamExt::collect::<Vec<_>>(response));
    let events = match block_on(select(drain, Box::pin(watchdog(Duration::from_secs(10))))) {
        Either::Left((events, _)) => events,
        Either::Right(((), _)) => panic!("the create task awaited the store and stalled"),
    };
    assert!(
        matches!(events.last(), Some(Ok(CreateEvent::Created(_)))),
        "the create task reached the created state: {events:?}"
    );
    assert!(
        writer.flushed().is_empty(),
        "the create task did not flush the writer"
    );
}

/// B2: the record lands before the caller sees `created`.
///
/// Fails on the old code: the host had no flush, so `created` arrived before
/// any writer saw the ready record.
#[test]
fn the_record_lands_before_the_host_reports_created() {
    let h = Harness::new(98, true, false);
    let storage = Arc::new(SwitchStorage::new());
    let writer = Arc::new(RecordingWriter::settled());
    let planner = planner(&h, &storage, Arc::clone(&writer));

    let writer_for_body = Arc::clone(&writer);
    let work = async move {
        let response = planner.handle(create_request()).await;
        assert_eq!(response_status(&response), 200);
        let mut body: BoxByteStream = response.body;
        let mut buffer = Vec::new();
        let mut created_seen = false;
        let mut ready_before_created = false;
        while let Some(item) = body.next().await {
            let chunk = item.expect("the response body");
            buffer.extend_from_slice(&chunk);
            if !created_seen && buffer.windows(9).any(|window| window == b"\"Created\"") {
                ready_before_created = writer_for_body.flushed().iter().any(|operation| {
                    matches!(
                        operation,
                        DeferredRecord::Put(record) if record.state == SandboxState::Ready
                    )
                });
                created_seen = true;
            }
        }
        (created_seen, ready_before_created)
    };
    let (created_seen, ready_before_created) = match block_on(select(
        Box::pin(work),
        Box::pin(watchdog(Duration::from_secs(15))),
    )) {
        Either::Left((seen, _)) => seen,
        Either::Right(((), _)) => panic!("the host create stalled"),
    };
    assert!(created_seen, "the create reported created");
    assert!(
        ready_before_created,
        "the host flushed the ready record before created: {:?}",
        writer.flushed()
    );
}

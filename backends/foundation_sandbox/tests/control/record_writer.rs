//! The record writer seam: order, a failed flush, and a native host.
//!
//! A Durable Object (DO) storage promise settles only on the DO's own async
//! task. The create task therefore defers record writes to a [`RecordWriter`],
//! and the host flushes it. These tests prove the queue behaviour and that a
//! native host keeps its observable result.

use std::collections::HashMap;
use std::sync::Mutex;

use foundation_sandbox::shared::control::testing::{spec, ScriptedSlave, SimDriver};
use foundation_sandbox::shared::control::{
    DeferredRecord, ManagerConfig, RecordStore, RecordWriter, SandboxProvider, SandboxState,
    StoreRecordWriter,
};
use foundation_sandbox::shared::driver::{SandboxDriver, StoredRecord};
use foundation_sandbox::shared::error::{SandboxError, SandboxResult};
use foundation_sandbox::shared::ids::{DriverId, SandboxId};
use foundation_sandbox::shared::BoxFuture;
use proptest::prelude::*;

use super::support;

/// A stored record that marks one test sandbox.
fn stored(serial: u8) -> StoredRecord {
    StoredRecord {
        id: id(serial),
        driver: DriverId::Docker,
        spec: spec(),
        state: SandboxState::Creating,
        created_unix_ms: 0,
        expires_at_unix_ms: None,
        manifest: None,
        endpoint: None,
    }
}

fn id(serial: u8) -> SandboxId {
    format!("{serial:012x}")
        .parse()
        .expect("the test id is valid")
}

fn store_error() -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::Io {
        op: "store".to_string(),
        message: "the test store refuses this call".to_string(),
    }
    .into()
}

/// A record store that keeps the order of its calls and can fail one of them.
#[derive(Default)]
struct LogStore {
    state: Mutex<LogState>,
}

#[derive(Default)]
struct LogState {
    records: HashMap<SandboxId, StoredRecord>,
    log: Vec<String>,
    calls: usize,
    fail_at: Option<usize>,
}

impl LogStore {
    /// A store whose call `fail_at` returns an error.
    fn failing_at(fail_at: usize) -> Self {
        let store = Self::default();
        store
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .fail_at = Some(fail_at);
        store
    }

    /// The same store with every call working.
    fn recover(&self) {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .fail_at = None;
    }

    /// What the store saw, in order.
    fn log(&self) -> Vec<String> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .log
            .clone()
    }

    /// The records that the store holds.
    fn records(&self) -> Vec<StoredRecord> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .records
            .values()
            .cloned()
            .collect()
    }

    /// Runs one call, or refuses it at the chosen point.
    fn call(&self, value: String) -> SandboxResult<()> {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let call = state.calls;
        state.calls += 1;
        if state.fail_at == Some(call) {
            return Err(store_error());
        }
        state.log.push(value);
        Ok(())
    }
}

impl RecordStore for LogStore {
    fn put(&self, record: StoredRecord) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(async move {
            self.call(format!("put:{}", record.id))?;
            self.state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .records
                .insert(record.id.clone(), record);
            Ok(())
        })
    }

    fn remove(&self, id: &SandboxId) -> BoxFuture<'_, SandboxResult<()>> {
        let id = id.clone();
        Box::pin(async move {
            self.call(format!("remove:{id}"))?;
            self.state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .records
                .remove(&id);
            Ok(())
        })
    }

    fn list(&self) -> BoxFuture<'_, SandboxResult<Vec<StoredRecord>>> {
        Box::pin(async move { Ok(self.records()) })
    }
}

fn writer(store: &std::sync::Arc<LogStore>) -> StoreRecordWriter {
    let store: std::sync::Arc<dyn RecordStore> = store.clone();
    StoreRecordWriter::new(store)
}

/// B3: a failed flush leaves no record and keeps the operation queued.
#[test]
fn a_failed_flush_leaves_no_record_and_keeps_the_operation() {
    let store = std::sync::Arc::new(LogStore::failing_at(0));
    let writer = writer(&store);
    writer.defer(stored(1));

    let error = support::block_on(writer.flush()).expect_err("the first flush fails");
    assert!(matches!(error.current_context(), SandboxError::Io { .. }));
    assert!(
        store.records().is_empty(),
        "a failed write leaves no record"
    );
    assert_eq!(
        writer.pending(),
        vec![DeferredRecord::Put(Box::new(stored(1)))],
        "the failed operation waits for the next flush"
    );

    store.recover();
    support::block_on(writer.flush()).expect("the retry writes the record");
    assert_eq!(store.records().len(), 1);
    assert!(writer.pending().is_empty());
}

/// B4: the store sees the queue order.
#[test]
fn the_store_sees_the_queue_order() {
    let store = std::sync::Arc::new(LogStore::default());
    let writer = writer(&store);
    writer.defer(stored(1));
    writer.defer_remove(id(1));
    writer.defer(stored(2));

    support::block_on(writer.flush()).expect("the flush writes every operation");
    assert_eq!(
        store.log(),
        vec![
            "put:000000000001".to_string(),
            "remove:000000000001".to_string(),
            "put:000000000002".to_string()
        ]
    );
    assert!(writer.pending().is_empty());
}

/// B3: a failed host flush returns the typed error and leaves no record.
#[test]
fn a_failed_host_flush_returns_the_typed_error() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(95);
    let slave = std::sync::Arc::new(ScriptedSlave::new());
    let driver: std::sync::Arc<dyn SandboxDriver> =
        std::sync::Arc::new(SimDriver::new(support::driver_id()));
    // The prepare write is call 0 and succeeds. The flush write is call 1 and
    // fails.
    let store = std::sync::Arc::new(LogStore::failing_at(1));
    let record_store: std::sync::Arc<dyn RecordStore> = store.clone();
    let manager = support::manager(
        ctx,
        vec![driver],
        slave,
        ManagerConfig::default(),
        record_store,
    );

    let error = support::expect_error(support::block_on(manager.create(spec())), "the flush fails");
    assert!(matches!(error, SandboxError::Io { .. }));
    assert!(
        store.records().is_empty(),
        "a failed flush leaves no record"
    );
    let log = store.log();
    assert_eq!(log.len(), 2, "the prepare write and the removal: {log:?}");
    assert!(log[0].starts_with("put:"));
    assert!(log[1].starts_with("remove:"));
}

/// B6: a native host with a memory store keeps its observable result.
#[test]
fn a_native_host_creates_and_lists_as_before() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(96);
    let slave = std::sync::Arc::new(ScriptedSlave::new());
    let driver = std::sync::Arc::new(SimDriver::new(support::driver_id()));
    let (manager, store) = support::simple_manager(ctx, driver, slave);

    let handle = support::block_on(manager.create(spec())).expect("the create");
    assert_eq!(handle.info().state, SandboxState::Ready);
    let listed = support::block_on(manager.list()).expect("the list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].state, SandboxState::Ready);
    assert_eq!(
        store.records().len(),
        1,
        "the host flushed the record before it reported success"
    );
    assert_eq!(store.records()[0].state, SandboxState::Ready);
}

/// One queued operation of the property tests.
#[derive(Clone, Debug)]
enum Op {
    /// A write of one test record.
    Put(u8),
    /// A removal of one test record.
    Remove(u8),
}

fn any_op() -> impl Strategy<Value = Op> {
    prop_oneof![
        any::<u8>().prop_map(Op::Put),
        any::<u8>().prop_map(Op::Remove),
    ]
}

fn defer_all(writer: &StoreRecordWriter, operations: &[Op]) {
    for operation in operations {
        match operation {
            Op::Put(serial) => writer.defer(stored(*serial)),
            Op::Remove(serial) => writer.defer_remove(id(*serial)),
        }
    }
}

fn expected_log(operations: &[Op]) -> Vec<String> {
    operations
        .iter()
        .map(|operation| match operation {
            Op::Put(serial) => format!("put:{serial:012x}"),
            Op::Remove(serial) => format!("remove:{serial:012x}"),
        })
        .collect()
}

fn deferred(operations: &[Op]) -> Vec<DeferredRecord> {
    operations
        .iter()
        .map(|operation| match operation {
            Op::Put(serial) => DeferredRecord::Put(Box::new(stored(*serial))),
            Op::Remove(serial) => DeferredRecord::Remove(id(*serial)),
        })
        .collect()
}

proptest! {
    #![proptest_config(support::property_config(0x5eed_0010))]

    /// The queue order is total: a flush writes every operation in order.
    #[test]
    fn queue_order_is_total(operations in prop::collection::vec(any_op(), 1..40)) {
        let store = std::sync::Arc::new(LogStore::default());
        let writer = writer(&store);
        defer_all(&writer, &operations);
        support::block_on(writer.flush()).expect("the flush writes every operation");
        prop_assert_eq!(store.log(), expected_log(&operations));
        prop_assert!(writer.pending().is_empty());
    }

    /// A failed flush keeps the failed operation and its tail, in order.
    #[test]
    fn flush_failure_keeps_the_rest(
        operations in prop::collection::vec(any_op(), 1..40),
        fail_at in any::<usize>(),
    ) {
        let fail_at = fail_at % operations.len();
        let store = std::sync::Arc::new(LogStore::failing_at(fail_at));
        let writer = writer(&store);
        defer_all(&writer, &operations);

        support::block_on(writer.flush()).expect_err("the chosen call fails");
        prop_assert_eq!(writer.pending(), deferred(&operations[fail_at..]));
        prop_assert_eq!(store.log(), expected_log(&operations[..fail_at]));
    }
}

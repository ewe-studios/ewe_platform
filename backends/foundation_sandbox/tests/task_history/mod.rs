//! Check the operator flow in [the task recovery guide](../../docs/guides/local/how-to-recover-a-sandbox-task.md).

use std::sync::Arc;

use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_sandbox::host_client::{FileHostRegistry, HostIdentity, HostName};
use foundation_sandbox::native::task_history::{TaskRun, TaskStore, TaskStoreError};
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::personal_host::PersonalHostKey;
use foundation_sandbox::shared::task_history::{
    TaskCaller, TaskDescriptor, TaskEvent, TaskEventMetadata, TaskEvidence, TaskHistorySnapshot,
    TaskHistorySyncResponse, TaskId, TaskOperation, TaskReason, TaskScope, TaskState, TaskStep,
    TaskTarget, TaskTiming, TaskToolVersion, TaskWriter,
};

#[test]
fn task_history_reopens_only_in_its_verified_scope() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let files = NativeFs::new(root.path()).unwrap();
        let limits = SandboxLimits::default();
        let store = Arc::new(TaskStore::new(&ctx, files.clone(), &limits));
        let descriptor = selection(&ctx, "alice@example.test");
        let run = TaskRun::start(&ctx, Arc::clone(&store), descriptor.clone(), None)
            .await
            .unwrap();
        let saved = run.current().await.unwrap();
        assert_eq!(saved.revision, 1);
        assert_eq!(saved.client_events[0].step, TaskStep::RecordIntent);
        let reopened = TaskStore::new(&ctx, files, &limits);
        assert_eq!(
            reopened
                .read(&descriptor.scope, &descriptor.id)
                .await
                .unwrap(),
            Some(saved)
        );
        assert_eq!(
            reopened
                .list(&selection(&ctx, "bob@example.test").scope)
                .await
                .unwrap(),
            Vec::new()
        );
        assert!(matches!(
            reopened.lease(&descriptor.scope, &descriptor.id).await,
            Err(TaskStoreError::Busy)
        ));
        drop(run);
        assert!(reopened
            .lease(&descriptor.scope, &descriptor.id)
            .await
            .is_ok());
    });
}

#[test]
fn task_sync_saves_duplicate_delivery_once_and_rejects_gaps() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let files = NativeFs::new(root.path()).unwrap();
        let store = TaskStore::new(&ctx, files, &SandboxLimits::default());
        let descriptor = selection(&ctx, "alice@example.test");
        let (saved, _lease) = store.begin(&ctx, descriptor.clone()).await.unwrap();
        let event = TaskEvent {
            task: descriptor.id.clone(),
            writer: TaskWriter::ControlPlane,
            sequence: 1,
            attempt: 1,
            timestamp_ms: 1,
            step: TaskStep::Select,
            previous: TaskState::Queued,
            state: TaskState::Completed,
            evidence: Some(TaskEvidence::Selected {
                id: "000000000001".parse().unwrap(),
                address: None,
            }),
            reason: None,
            metadata: TaskEventMetadata::default(),
        };
        let response = TaskHistorySyncResponse {
            snapshot: TaskHistorySnapshot {
                descriptor: descriptor.clone(),
                revision: 1,
                state: TaskState::Completed,
                attempt: 1,
                last_server_sequence: 1,
            },
            acknowledged_client_sequence: 1,
            client_events: Vec::new(),
            events: vec![event],
        };
        let apply =
            |revision, reply| store.apply_sync(&descriptor.scope, &descriptor.id, revision, reply);
        let first = apply(saved.revision, response.clone()).await.unwrap();
        assert!(matches!(
            apply(saved.revision, response.clone()).await,
            Err(TaskStoreError::Stale)
        ));
        let repeated = apply(first.revision, response.clone()).await.unwrap();
        assert_eq!(repeated.server_events.len(), 1);
        assert_eq!(repeated.sync_request(8).after_server_sequence, 1);
        assert_eq!(repeated.sync_request(8).events, Vec::new());

        let mut gap = response;
        gap.events[0].sequence = 3;
        gap.snapshot.last_server_sequence = 3;
        assert!(matches!(
            apply(repeated.revision, gap).await,
            Err(TaskStoreError::Conflict)
        ));
        assert_eq!(
            store.read(&descriptor.scope, &descriptor.id).await.unwrap(),
            Some(repeated)
        );
    });
}

#[test]
fn task_history_retains_the_retry_claim_across_interruption() {
    use std::time::Duration;

    use foundation_core::valtron::SimulatedClock;
    use foundation_sandbox::shared::control::record::created_unix_ms;
    use foundation_sandbox::shared::task_history::TaskRecovery;

    crate::pool::block_on(async {
        let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
        clock.advance_wall(Duration::from_millis(100));
        let ctx = Ctx::with_seed(clock.clone(), 412);
        let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let files = NativeFs::new(root.path()).unwrap();
        let limits = SandboxLimits::default();
        let store = Arc::new(TaskStore::new(&ctx, files.clone(), &limits));
        let mut descriptor = selection(&ctx, "alice@example.test");
        descriptor.created_ms = created_unix_ms(&ctx);
        let run = TaskRun::start(&ctx, Arc::clone(&store), descriptor.clone(), None)
            .await
            .unwrap();
        clock.advance_wall(Duration::from_millis(25));
        let claim = run
            .recovery_intent(&ctx, TaskRecovery::Retry)
            .await
            .unwrap();
        run.mark_release_ready(&claim).await.unwrap();
        let original = run.current().await.unwrap();
        assert_eq!(original.client_events.len(), 1);
        assert_eq!(original.client_events[0].metadata.deadline_ms, None);
        let retry = original.local_retries[0];
        assert_eq!(retry.attempt, 2);
        assert_eq!(retry.timestamp_ms, 125);
        let version = original.client_events[0].metadata.tool_version.unwrap();
        assert_eq!(
            format!("{}.{}.{}", version.major, version.minor, version.patch),
            foundation_sandbox::VERSION,
        );
        drop(run);
        drop(store);
        clock.advance_wall(Duration::from_millis(300));

        let reopened = Arc::new(TaskStore::new(&ctx, files, &limits));
        let run = TaskRun::recover(reopened, descriptor, None).await.unwrap();
        assert_eq!(
            run.recovery_intent(&ctx, TaskRecovery::Retry)
                .await
                .unwrap(),
            claim
        );
        assert!(matches!(
            run.recovery_intent(&ctx, TaskRecovery::Resume).await,
            Err(TaskStoreError::Busy)
        ));
        let saved = run.current().await.unwrap();
        assert_eq!(saved.attempt, 2);
        assert_eq!(saved.client_events, original.client_events);
        assert_eq!(saved.local_retries, [retry]);
        assert!(saved.recovery.unwrap().release_ready);
        run.release_intent(&claim).await.unwrap();
        let released = run.current().await.unwrap();
        assert!(released.recovery.is_none());
        let timing = released.client_timing();
        assert_eq!(timing.created_ms, Some(100));
        assert_eq!(timing.last_retry_ms, Some(125));
        assert_eq!(timing.updated_ms, Some(125));
        assert_eq!(timing.completed_ms, None);
    });
}

#[test]
fn task_history_rehydrates_cancellation_on_a_replacement_client() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let files = NativeFs::new(root.path()).unwrap();
        let store = Arc::new(TaskStore::new(&ctx, files, &SandboxLimits::default()));
        let descriptor = selection(&ctx, "alice@example.test");
        let saved = store.import(descriptor.clone()).await.unwrap();
        let events = vec![
            TaskEvent {
                task: descriptor.id.clone(),
                writer: TaskWriter::Client,
                sequence: 1,
                attempt: 1,
                timestamp_ms: 1,
                step: TaskStep::RecordIntent,
                previous: TaskState::Queued,
                state: TaskState::Running,
                evidence: None,
                reason: None,
                metadata: TaskEventMetadata::default(),
            },
            TaskEvent {
                task: descriptor.id.clone(),
                writer: TaskWriter::Client,
                sequence: 2,
                attempt: 1,
                timestamp_ms: 2,
                step: TaskStep::Reconcile,
                previous: TaskState::Running,
                state: TaskState::Running,
                evidence: None,
                reason: Some(TaskReason::CancelRequested),
                metadata: TaskEventMetadata::default(),
            },
        ];
        let replayed = store
            .apply_sync(
                &descriptor.scope,
                &descriptor.id,
                saved.revision,
                TaskHistorySyncResponse {
                    snapshot: TaskHistorySnapshot {
                        descriptor: descriptor.clone(),
                        revision: 2,
                        state: TaskState::Waiting,
                        attempt: 1,
                        last_server_sequence: 0,
                    },
                    acknowledged_client_sequence: 2,
                    client_events: events,
                    events: Vec::new(),
                },
            )
            .await
            .unwrap();
        assert!(replayed.cancellation_requested);
        let run = TaskRun::recover(store, descriptor, None).await.unwrap();
        assert!(matches!(
            run.check_cancel().await,
            Err(TaskStoreError::CancellationRequested)
        ));
    });
}

#[test]
fn task_evidence_rejects_signed_links_and_arbitrary_receipts() {
    let id = "000000000001".parse().unwrap();
    assert!(!TaskEvidence::Selected {
        id,
        address: Some("https://run.example.workers.dev/?signed=anything".into()),
    }
    .is_safe());
    assert!(!TaskEvidence::NativeReceipt {
        receipt: "raw command arguments".into()
    }
    .is_safe());
}

#[test]
fn task_history_metadata_keeps_old_events_readable_and_rejects_free_text() {
    let legacy = serde_json::json!({
        "task": "0000000000000001",
        "writer": "client",
        "sequence": 1,
        "attempt": 1,
        "timestamp_ms": 10,
        "step": "record_intent",
        "previous": "queued",
        "state": "running",
        "evidence": null,
        "reason": null,
    });
    let event: TaskEvent = serde_json::from_value(legacy.clone()).unwrap();
    assert_eq!(event.metadata, TaskEventMetadata::default());
    assert_eq!(serde_json::to_value(&event).unwrap(), legacy);
    let timing = TaskTiming::from_events(Some(9), std::slice::from_ref(&event));
    assert_eq!(timing.created_ms, Some(9));
    assert_eq!(timing.started_ms, None);
    assert_eq!(timing.updated_ms, Some(10));
    assert_eq!(timing.last_deadline_ms, None);
    assert_eq!(timing.last_retry_ms, None);
    assert_eq!(timing.completed_ms, None);

    let mut unsafe_event = legacy;
    unsafe_event["metadata"] = serde_json::json!({ "authorization": "private-value" });
    assert!(serde_json::from_value::<TaskEvent>(unsafe_event).is_err());
    assert!(serde_json::from_value::<TaskToolVersion>(serde_json::json!("private-value")).is_err());
}

#[test]
fn task_history_cli_lists_shows_and_cancels_a_private_local_record() {
    let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let registry = root.path().join("registry");
    std::fs::create_dir(&registry).unwrap();
    let (id, scope) = crate::pool::block_on(async {
        let ctx = Ctx::host();
        let files = NativeFs::new(&registry).unwrap();
        let mut descriptor = selection(&ctx, "alice@example.test");
        descriptor.target.host = HostName::local();
        descriptor.scope = TaskScope {
            plane: FileHostRegistry::new(&ctx, files.clone())
                .local_identity(&ctx)
                .await
                .unwrap(),
            personal: None,
            caller: TaskCaller::Local,
        };
        let store = TaskStore::new(&ctx, files, &SandboxLimits::default());
        store.begin(&ctx, descriptor.clone()).await.unwrap();
        (descriptor.id, descriptor.scope)
    });
    let command = |arguments: &[&str]| {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_ewe_sandbox"))
            .env("EWE_SANDBOX_CONFIG_DIR", root.path().join("config"))
            .env("EWE_SANDBOX_STATE_DIR", root.path().join("state"))
            .env("EWE_SANDBOX_CACHE_DIR", root.path().join("cache"))
            .env("EWE_SANDBOX_REGISTRY_DIR", &registry)
            .env_remove("EWE_SANDBOX_CONNECT")
            .args(arguments)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    };
    assert!(command(&[
        "tasks",
        "list",
        "--workload",
        "site",
        "--type",
        "deploy",
        "--status",
        "running",
        "--since-ms",
        "0",
        "--until-ms",
        "0"
    ])
    .contains(id.as_str()));
    assert_eq!(command(&["tasks", "list", "--workload", "other"]), "");
    assert!(command(&["tasks", "show", id.as_str()]).contains("\"record_intent\""));
    command(&["tasks", "cancel", id.as_str()]);
    let detail = command(&["tasks", "show", id.as_str()]);
    assert!(detail.contains("\"canceled\""));
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let files = NativeFs::new(&registry).unwrap();
        let store = TaskStore::new(&ctx, files, &SandboxLimits::default());
        let record = store.read(&scope, &id).await.unwrap().unwrap();
        assert_eq!(record.state, TaskState::Canceled);
        assert!(record.cancellation_requested);
    });
}

fn selection(ctx: &Ctx, owner: &str) -> TaskDescriptor {
    TaskDescriptor {
        id: TaskId::generate(ctx),
        parent: None,
        operation: TaskOperation::Deploy,
        scope: TaskScope {
            plane: HostIdentity::new([12; 32]),
            personal: Some(
                PersonalHostKey::new("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", owner, "work").unwrap(),
            ),
            caller: TaskCaller::Access {
                email: owner.into(),
            },
        },
        target: TaskTarget {
            host: "edge".parse::<HostName>().unwrap(),
            workload: Some("site".parse().unwrap()),
        },
        created_ms: 0,
    }
}

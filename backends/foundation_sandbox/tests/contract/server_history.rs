use foundation_sandbox::host_client::HostIdentity;
use foundation_sandbox::shared::control::history::{HistoryAuthority, HistoryRecord};
use foundation_sandbox::shared::task_history::{
    TaskCaller, TaskDescriptor, TaskEvent, TaskEventMetadata, TaskHistoryRecoverRequest,
    TaskHistoryReleaseRequest, TaskHistorySyncRequest, TaskOperation, TaskRecovery, TaskScope,
    TaskState, TaskStep, TaskTarget, TaskWriter,
};

fn fixture() -> (HistoryAuthority, TaskDescriptor) {
    let authority = HistoryAuthority {
        scope: TaskScope {
            plane: HostIdentity::new([1; 32]),
            personal: None,
            caller: TaskCaller::Certificate,
        },
        subject: "verified-principal".into(),
    };
    let descriptor = TaskDescriptor {
        id: "0123456789abcdef".parse().unwrap(),
        parent: None,
        operation: TaskOperation::Deploy,
        scope: authority.scope.clone(),
        target: TaskTarget {
            host: "fixture-host".parse().unwrap(),
            workload: Some("example".parse().unwrap()),
        },
        created_ms: 1,
    };
    (authority, descriptor)
}

fn sync_request(descriptor: &TaskDescriptor) -> TaskHistorySyncRequest {
    TaskHistorySyncRequest {
        id: descriptor.id.clone(),
        initial: Some(descriptor.clone()),
        events: Vec::new(),
        after_client_sequence: 0,
        after_server_sequence: 0,
    }
}

fn client_event(descriptor: &TaskDescriptor) -> TaskEvent {
    TaskEvent {
        task: descriptor.id.clone(),
        writer: TaskWriter::Client,
        sequence: 1,
        attempt: 1,
        timestamp_ms: 2,
        step: TaskStep::RecordIntent,
        previous: TaskState::Queued,
        state: TaskState::Running,
        evidence: None,
        reason: None,
        metadata: TaskEventMetadata::default(),
    }
}

#[test]
fn replacing_a_client_replays_each_writer_without_repeating_writes() {
    let (authority, descriptor) = fixture();
    let mut task = HistoryRecord::new(descriptor.clone(), authority.clone()).unwrap();
    let mut first = sync_request(&descriptor);
    first.events.push(client_event(&descriptor));
    first.after_client_sequence = 1;
    let ack = task.synchronize(&first, 16).unwrap();
    assert_eq!(ack.acknowledged_client_sequence, 1);
    assert_eq!(ack.client_events, Vec::new());
    let duplicate = task.synchronize(&first, 16).unwrap();
    assert_eq!(duplicate.snapshot.revision, ack.snapshot.revision);

    task.record(3, TaskStep::Select, TaskState::Completed, None, None)
        .unwrap();
    let durable = serde_json::to_vec(&task).unwrap();
    let mut replacement: HistoryRecord = serde_json::from_slice(&durable).unwrap();
    replacement.authorize(&authority).unwrap();
    let mut query = sync_request(&descriptor);
    query.initial = None;
    let recovered = replacement.synchronize(&query, 16).unwrap();
    assert_eq!(recovered.client_events, first.events);
    assert_eq!(recovered.events.len(), 1);
    assert_eq!(recovered.events[0].writer, TaskWriter::ControlPlane);
    assert_eq!(recovered.snapshot.state, TaskState::Completed);
    assert_eq!(replacement.synchronize(&query, 16).unwrap(), recovered);
    query.after_client_sequence = 1;
    query.after_server_sequence = 1;
    let acknowledged = replacement.synchronize(&query, 16).unwrap();
    assert_eq!(acknowledged.client_events, Vec::new());
    assert_eq!(acknowledged.events, Vec::new());
}

#[test]
fn rejects_foreign_principals_and_conflicting_or_spoofed_events() {
    let (authority, descriptor) = fixture();
    let mut task = HistoryRecord::new(descriptor.clone(), authority.clone()).unwrap();
    let mut foreign = authority.clone();
    foreign.subject = "another-verified-principal".into();
    assert!(task.authorize(&foreign).is_err());
    foreign = authority;
    foreign.scope.plane = HostIdentity::new([2; 32]);
    assert!(task.authorize(&foreign).is_err());
    assert!(HistoryRecord::new(descriptor.clone(), foreign).is_err());

    let mut query = sync_request(&descriptor);
    let event = client_event(&descriptor);
    let mut false_retry = event.clone();
    false_retry.metadata.retry_started = true;
    query.events = vec![false_retry];
    assert!(task.synchronize(&query, 16).is_err());
    let mut spoof = event.clone();
    spoof.writer = TaskWriter::ControlPlane;
    query.events = vec![event.clone(), spoof];
    assert!(task.synchronize(&query, 16).is_err());
    assert_eq!(task.snapshot().revision, 1);
    assert_eq!(task.snapshot().state, TaskState::Queued);

    query.events = vec![event.clone()];
    task.synchronize(&query, 16).unwrap();
    let mut conflict = event;
    conflict.timestamp_ms += 1;
    query.events = vec![conflict];
    assert!(task.synchronize(&query, 16).is_err());
    assert_eq!(task.snapshot().revision, 2);
}

#[test]
fn only_one_recovery_claim_wins_at_an_expected_revision() {
    let (authority, descriptor) = fixture();
    let mut task = HistoryRecord::new(descriptor.clone(), authority).unwrap();
    let mut input = TaskHistoryRecoverRequest {
        id: descriptor.id,
        expected_revision: task.snapshot().revision,
        action: TaskRecovery::Resume,
        claim: "fedcba9876543210".parse().unwrap(),
    };
    let first = task.recover(&input, 2).unwrap().clone();
    let duplicate = task.recover(&input, 3).unwrap();
    assert_eq!(duplicate, &first);
    let release = TaskHistoryReleaseRequest {
        id: input.id.clone(),
        expected_revision: first.revision,
        claim: input.claim.clone(),
    };
    input.claim = "fedcba9876543211".parse().unwrap();
    assert!(task.recover(&input, 3).is_err());
    assert_eq!(task.release(&release, 4).unwrap().state, TaskState::Queued);
    assert_eq!(task.release(&release, 5).unwrap().state, TaskState::Queued);
    assert!(task.recover(&input, 5).is_err());
}

#[test]
fn server_history_persists_the_first_accepted_retry_time() {
    use foundation_sandbox::shared::task_history::TaskTiming;

    let (authority, descriptor) = fixture();
    let mut task = HistoryRecord::new(descriptor.clone(), authority.clone()).unwrap();
    let input = TaskHistoryRecoverRequest {
        id: descriptor.id.clone(),
        expected_revision: task.snapshot().revision,
        action: TaskRecovery::Retry,
        claim: "fedcba9876543210".parse().unwrap(),
    };
    assert_eq!(task.recover(&input, 12).unwrap().attempt, 2);
    let saved = serde_json::to_vec(&task).unwrap();
    let mut reopened: HistoryRecord = serde_json::from_slice(&saved).unwrap();
    reopened.authorize(&authority).unwrap();
    assert_eq!(reopened.recover(&input, 21).unwrap().attempt, 2);
    let reply = reopened
        .synchronize(&sync_request(&descriptor), 16)
        .unwrap();
    assert_eq!(reply.events.len(), 1);
    assert!(reply.events[0].metadata.retry_started);
    assert!(reply.events[0].metadata.tool_version.is_some());
    assert_eq!(
        TaskTiming::from_events(None, &reply.events).last_retry_ms,
        Some(12)
    );
}

#[test]
fn only_original_operation_and_workload_can_write_an_open_task() {
    let (authority, descriptor) = fixture();
    let mut task = HistoryRecord::new(descriptor.clone(), authority).unwrap();
    let workload = descriptor.target.workload.as_ref().unwrap();
    assert!(task
        .authorize_operation(&descriptor.id, None, &[TaskOperation::Deploy], workload)
        .is_ok());
    assert!(task
        .authorize_operation(&descriptor.id, None, &[TaskOperation::Cleanup], workload)
        .is_err());
    assert!(task
        .authorize_operation(
            &descriptor.id,
            None,
            &[TaskOperation::Deploy],
            &"other".parse().unwrap()
        )
        .is_err());
    assert!(task
        .authorize_operation(
            &"fedcba9876543210".parse().unwrap(),
            None,
            &[TaskOperation::Deploy],
            workload
        )
        .is_err());
    task.record(2, TaskStep::Complete, TaskState::Completed, None, None)
        .unwrap();
    assert!(task
        .authorize_operation(&descriptor.id, None, &[TaskOperation::Deploy], workload)
        .is_err());
}

#[test]
fn recovery_reconciles_an_unconfirmed_write_without_allowing_another() {
    let (authority, descriptor) = fixture();
    let mut task = HistoryRecord::new(descriptor.clone(), authority).unwrap();
    task.record(2, TaskStep::Select, TaskState::Running, None, None)
        .unwrap();
    let claim = "fedcba9876543210".parse().unwrap();
    let mut input = TaskHistoryRecoverRequest {
        id: descriptor.id.clone(),
        expected_revision: task.snapshot().revision,
        action: TaskRecovery::Retry,
        claim,
    };
    assert!(task.recover(&input, 3).is_err());
    input.action = TaskRecovery::Resume;
    let result = task.recover(&input, 3).unwrap();
    assert_eq!(result.state, TaskState::Recovering);
    assert_eq!(result.attempt, 1);
    let workload = descriptor.target.workload.as_ref().unwrap();
    assert!(task
        .authorize_operation(
            &descriptor.id,
            Some(&input.claim),
            &[TaskOperation::Deploy],
            workload
        )
        .is_err());
    assert!(task
        .authorize_operation(&descriptor.id, None, &[TaskOperation::Deploy], workload)
        .is_err());
}

#[test]
fn cancel_claim_is_limited_to_the_exact_recorded_candidate() {
    use foundation_sandbox::shared::ids::SandboxId;
    use foundation_sandbox::shared::task_history::TaskEvidence;

    let (authority, descriptor) = fixture();
    let mut task = HistoryRecord::new(descriptor.clone(), authority).unwrap();
    let receipt: SandboxId = "0123456789ab".parse().unwrap();
    task.record(
        2,
        TaskStep::Stage,
        TaskState::Waiting,
        Some(TaskEvidence::Receipt {
            receipt: receipt.clone(),
        }),
        None,
    )
    .unwrap();
    let input = TaskHistoryRecoverRequest {
        id: descriptor.id.clone(),
        expected_revision: task.snapshot().revision,
        action: TaskRecovery::Cancel,
        claim: "fedcba9876543210".parse().unwrap(),
    };
    task.recover(&input, 3).unwrap();
    let workload = descriptor.target.workload.as_ref().unwrap();
    assert!(task
        .authorize_cancel_cleanup(&descriptor.id, Some(&input.claim), workload, Some(&receipt))
        .unwrap());
    assert!(task
        .authorize_cancel_cleanup(&descriptor.id, Some(&input.claim), workload, None)
        .is_err());
    assert!(task
        .authorize_cancel_cleanup(
            &descriptor.id,
            Some(&input.claim),
            workload,
            Some(&"0123456789ac".parse().unwrap())
        )
        .is_err());
    assert!(task
        .authorize_operation(
            &descriptor.id,
            Some(&input.claim),
            &[TaskOperation::Deploy],
            workload
        )
        .is_err());
}

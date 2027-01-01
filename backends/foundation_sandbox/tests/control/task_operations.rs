//! [Task recovery guide](../../docs/guides/local/how-to-recover-a-sandbox-task.md).

use std::sync::Arc;

use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_sandbox::host_client::HostName;
use foundation_sandbox::native::storage::NativeDeploymentManager;
use foundation_sandbox::shared::command::Command;
use foundation_sandbox::shared::control::service::ControlService;
use foundation_sandbox::shared::control::testing::{
    in_memory_control_transport, spec, ScriptedSlave, SimDriver,
};
use foundation_sandbox::shared::control::{
    BackgroundExecCaller, ManagerConfig, MemoryRecordStore, SandboxProvider, SandboxRpcClient,
};
use foundation_sandbox::shared::host::{HostConfig, SandboxHost};
use foundation_sandbox::shared::ids::SandboxId;
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::rpc::messages::ExecEventKind;
use foundation_sandbox::shared::task_history::{
    TaskCaller, TaskDescriptor, TaskEvent, TaskEventMetadata, TaskEvidence, TaskHistorySyncRequest,
    TaskHistorySyncResponse, TaskId, TaskOperation, TaskScope, TaskState, TaskStep, TaskTarget,
    TaskTiming, TaskWriter,
};
use foundation_storage::DeploymentStore;

use super::support;

#[test]
fn shared_remote_operations_save_verified_results_in_both_histories() {
    let _serial = support::serial();
    let (ctx, clock) = support::ctx(1152);
    support::block_on(async {
        let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let scope = bind_native_history(&ctx, root.path()).await;
        let limits = SandboxLimits::default();
        let transport = operation_fixture_transport(&ctx, &limits);
        let socket = |task: Option<&TaskId>| {
            let client = ctx.fork();
            if let Some(task) = task {
                client.store(task.clone());
            }
            SandboxRpcClient::new(client, transport.clone(), limits.clone())
        };
        let reader = socket(None);
        let created = create_task(&reader, &ctx, &scope, TaskOperation::Create, None).await;
        let handle = socket(Some(&created)).create(spec()).await.unwrap();
        let id = handle.id().clone();
        assert_history(
            &reader,
            created,
            TaskStep::Create,
            TaskEvidence::Selected {
                id: id.clone(),
                address: None,
            },
        )
        .await;

        let listed = create_task(&reader, &ctx, &scope, TaskOperation::List, None).await;
        clock.advance_wall(std::time::Duration::from_millis(420));
        assert_eq!(socket(Some(&listed)).list().await.unwrap().len(), 1);
        assert!(socket(Some(&listed)).list().await.is_err());
        let result = assert_history(
            &reader,
            listed,
            TaskStep::Read,
            TaskEvidence::Listed { count: 1 },
        )
        .await;
        assert_list_timing(&result, 420, limits.rpc_timeout);

        let executed = create_task(
            &reader,
            &ctx,
            &scope,
            TaskOperation::Exec,
            Some((TaskStep::Execute, id.clone())),
        )
        .await;
        let bound = socket(Some(&executed)).get(id.clone()).await.unwrap();
        let result = bound.run(Command::new(["private", "argv"])).await.unwrap();
        assert_eq!(result.stdout, b"private output");
        assert_history(
            &reader,
            executed,
            TaskStep::Execute,
            TaskEvidence::ExecExit {
                code: Some(0),
                signal: None,
                timed_out: false,
            },
        )
        .await;

        let killed = create_task(
            &reader,
            &ctx,
            &scope,
            TaskOperation::Kill,
            Some((TaskStep::Stop, id.clone())),
        )
        .await;
        let foreign = reader.create(spec()).await.unwrap();
        assert!(socket(Some(&killed))
            .kill(foreign.id().clone())
            .await
            .is_err());
        assert_eq!(
            reader.get(foreign.id().clone()).await.unwrap().id(),
            foreign.id()
        );
        assert!(socket(Some(&killed)).stop(id.clone()).await.is_err());
        let report = socket(Some(&killed)).kill(id.clone()).await.unwrap();
        assert!(report.killed);
        assert_history(
            &reader,
            killed,
            TaskStep::Stop,
            TaskEvidence::Stopped {
                id,
                code: report.substrate_exit_code,
                killed: true,
            },
        )
        .await;
    });
}

fn assert_list_timing(result: &TaskHistorySyncResponse, now: u64, timeout: std::time::Duration) {
    let observed = TaskTiming::from_events(None, &result.events);
    let expected_deadline = now + u64::try_from(timeout.as_millis()).unwrap();
    assert_eq!(observed.started_ms, Some(now));
    assert_eq!(observed.updated_ms, Some(now));
    assert_eq!(observed.completed_ms, Some(now));
    assert_eq!(observed.last_deadline_ms, Some(expected_deadline));
    assert_eq!(observed.last_retry_ms, None);
    assert!(result.events[0].metadata.tool_version.is_some());
    assert_eq!(result.events[1].metadata.deadline_ms, None);
}

fn operation_fixture_transport(
    ctx: &Ctx,
    limits: &SandboxLimits,
) -> Arc<dyn foundation_connectrpc::shared::transport::Transport> {
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_exec_events(vec![
        ExecEventKind::Started { pid: 70 },
        ExecEventKind::Stdout {
            data: b"private output".to_vec(),
        },
        ExecEventKind::Exit {
            code: Some(0),
            signal: None,
        },
    ]);
    let driver = Arc::new(SimDriver::new(support::driver_id()));
    let manager = Arc::new(support::manager(
        ctx.clone(),
        vec![driver],
        Arc::clone(&slave),
        ManagerConfig::default(),
        Arc::new(MemoryRecordStore::new()),
    ));
    let service = Arc::new(ControlService::new(manager, limits.clone()));
    in_memory_control_transport(ctx.clone(), service)
}

async fn bind_native_history(ctx: &Ctx, root: &std::path::Path) -> TaskScope {
    ctx.store(NativeFs::for_host(root).unwrap());
    ctx.store(SandboxHost::native(HostConfig {
        state_dir: root.join("state"),
        cache_dir: root.join("cache"),
        registry_dir: root.join("registry"),
        ..HostConfig::default()
    }));
    ctx.store(BackgroundExecCaller::verified("native-local".into()));
    let storage = NativeDeploymentManager::from_ctx(ctx)
        .unwrap()
        .open()
        .await
        .unwrap();
    let plane = storage.key().clone();
    ctx.store(storage);
    TaskScope {
        plane,
        personal: None,
        caller: TaskCaller::Local,
    }
}

async fn create_task(
    client: &SandboxRpcClient,
    ctx: &Ctx,
    scope: &TaskScope,
    operation: TaskOperation,
    resource: Option<(TaskStep, SandboxId)>,
) -> TaskId {
    let id = TaskId::generate(ctx);
    let event = |sequence, step, previous, evidence| TaskEvent {
        task: id.clone(),
        writer: TaskWriter::Client,
        sequence,
        attempt: 1,
        timestamp_ms: 0,
        step,
        previous,
        state: TaskState::Running,
        evidence,
        reason: None,
        metadata: TaskEventMetadata::default(),
    };
    let mut events = vec![event(1, TaskStep::RecordIntent, TaskState::Queued, None)];
    if let Some((step, id)) = resource {
        events.push(event(
            2,
            step,
            TaskState::Running,
            Some(TaskEvidence::SandboxTarget { id }),
        ));
    }
    let reply = client
        .task_history_sync(TaskHistorySyncRequest {
            id: id.clone(),
            initial: Some(TaskDescriptor {
                id: id.clone(),
                parent: None,
                operation,
                scope: scope.clone(),
                target: TaskTarget {
                    host: HostName::local(),
                    workload: None,
                },
                created_ms: 0,
            }),
            after_client_sequence: events.len() as u64,
            events,
            after_server_sequence: 0,
        })
        .await
        .unwrap();
    assert_eq!(reply.snapshot.state, TaskState::Queued);
    id
}

async fn assert_history(
    client: &SandboxRpcClient,
    id: TaskId,
    step: TaskStep,
    evidence: TaskEvidence,
) -> TaskHistorySyncResponse {
    let result = client
        .task_history_sync(TaskHistorySyncRequest {
            id,
            initial: None,
            events: Vec::new(),
            after_client_sequence: 0,
            after_server_sequence: 0,
        })
        .await
        .unwrap();
    assert_eq!(result.snapshot.state, TaskState::Completed);
    assert_eq!(result.events.len(), 2);
    assert_eq!(result.events[0].step, step);
    assert_eq!(result.events[0].state, TaskState::Running);
    assert_eq!(result.events[1].step, step);
    assert_eq!(result.events[1].evidence, Some(evidence));
    let raw = serde_json::to_string(&result).unwrap();
    assert!(!raw.contains("private"));
    result
}

//! End-to-end acceptance scenarios running `DurableTaskClient<RemotePromiseTransport>`
//! and `DurableWorker` with `#[valtron::durable_task]` parent and child workflows across
//! In-Process, HTTP/1.1, HTTP/2, and (when `h3` is enabled) HTTP/3.

use super::valtron;
use crate::infra::{ActorRole, InProcessDriver, NativeServerDriver, PromiseTransportDriver};
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::time::Duration;
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_compact::crypto::ActorSigner;
use foundation_context::{Ctx, MonotonicClock};
use foundation_core::durable::promises::shared::{
    ActionRegistry, ClientConfig, DurableTaskClient, DurableWorker, Promise, PromisePayload,
    PromiseStatus, PromiseTransport, TaskContext, WorkerConfig,
};
use foundation_core::valtron as valtron_rt;
use std::sync::Arc;

fn payload_text(payload: &PromisePayload) -> &str {
    match payload {
        PromisePayload::Text { value, .. } => value.as_str(),
        _ => "empty",
    }
}

#[allow(clippy::unused_async)]
#[valtron_rt::durable_task(name = "remote_child_step", version = "1.0.0")]
async fn remote_child_step(
    _ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let text = payload_text(&payload);
    Ok(PromisePayload::text(format!("child:{text}")))
}

#[valtron_rt::durable_task(name = "remote_parent_workflow", version = "1.0.0")]
async fn remote_parent_workflow(
    ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let text = payload_text(&payload);
    let child_handle = ctx
        .task::<remote_child_step>(PromisePayload::text(text))
        .with_child_id("step_one")
        .schedule()
        .await
        .map_err(|err| PromisePayload::text(format!("spawn_error:{err}")))?;
    let settled_child = child_handle
        .wait()
        .await
        .map_err(|err| PromisePayload::text(format!("child_error:{err}")))?;
    let child_text = settled_child
        .result
        .as_ref()
        .map_or("missing", payload_text);
    Ok(PromisePayload::text(format!("parent({child_text})")))
}

/// Shared DSL fixture running `DurableTaskClient` + `DurableWorker` over any transport driver.
pub struct WorkflowTransportDsl<D: PromiseTransportDriver> {
    driver: D,
    settled_root: Option<Promise>,
}

impl<D: PromiseTransportDriver> WorkflowTransportDsl<D> {
    fn new(driver: D) -> Self {
        Self {
            driver,
            settled_root: None,
        }
    }

    fn given_connected_client_and_worker(&mut self) {
        self.settled_root = None;
    }

    async fn when_client_schedules_parent_and_worker_executes_parent_and_child(&mut self) {
        let transport = self.driver.remote_transport();
        let requester: Arc<dyn ActorSigner> =
            Arc::new(self.driver.harness().signer(ActorRole::Requester).clone());
        let worker_signer: Arc<dyn ActorSigner> =
            Arc::new(self.driver.harness().signer(ActorRole::WorkerA).clone());

        let client = DurableTaskClient::new(
            transport.clone(),
            requester,
            self.driver.harness().ctx.fork(),
            ClientConfig::default(),
        );

        let mut registry = ActionRegistry::new();
        registry
            .register::<remote_parent_workflow>()
            .expect("register parent task");
        registry
            .register::<remote_child_step>()
            .expect("register child task");

        let dyn_transport: Arc<dyn PromiseTransport> = transport.clone();
        let worker = DurableWorker::new(
            dyn_transport,
            worker_signer,
            self.driver.harness().ctx.fork(),
            registry,
            WorkerConfig::default(),
        );

        let handle = client
            .task::<remote_parent_workflow>(PromisePayload::text("order-42"))
            .with_root_id("remote_workflow_order_42")
            .schedule()
            .await
            .expect("schedule parent workflow");

        let root_id = handle.id();
        // Use a real monotonic clock so poll backoff advances while the test harness uses a simulated clock.
        let poll_clock_ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
        let poll_backoff = Duration::from_millis(20);
        let parent_run = worker.dispatch_promise(root_id);
        let child_drive = async {
            loop {
                match transport
                    .poll_pending_task(&[(
                        String::from("remote_child_step"),
                        String::from("1.0.0"),
                    )])
                    .await
                {
                    Ok(Some(pending)) => {
                        let _ = worker
                            .dispatch_promise(pending.id)
                            .await
                            .map_err(|err| format!("child dispatch failed: {err}"))?;
                        return Ok::<(), String>(());
                    }
                    Ok(None) => {
                        valtron_rt::sleep_async(poll_backoff, &poll_clock_ctx).await;
                    }
                    Err(err) => {
                        return Err(format!("poll_pending_task failed: {err}"));
                    }
                }
            }
        };
        // Stop child polling immediately when parent_run exits early with an error.
        futures_util::pin_mut!(parent_run, child_drive);
        let parent_res = match futures_util::future::select(parent_run, child_drive).await {
            futures_util::future::Either::Left((parent_res, _remaining_child_drive)) => parent_res,
            futures_util::future::Either::Right((child_res, remaining_parent_run)) => {
                child_res.expect("child workflow execution");
                remaining_parent_run.await
            }
        };
        let _ = parent_res.expect("parent workflow execution");
        self.settled_root = Some(handle.wait().await.expect("await settled root promise"));
    }

    fn then_root_workflow_resolves_with_child_step_output(&self) {
        let root = self.settled_root.as_ref().expect("settled root promise");
        assert_eq!(root.status, PromiseStatus::Resolved);
        assert_eq!(
            root.result,
            Some(PromisePayload::text("parent(child:order-42)"))
        );
    }
}

/// In-process `ConnectRPC` workflow fixture.
pub struct InProcessWorkflowFixture {
    dsl: WorkflowTransportDsl<InProcessDriver>,
}

impl AsyncFixture for InProcessWorkflowFixture {
    type ProtocolDriver = WorkflowTransportDsl<InProcessDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: WorkflowTransportDsl::new(InProcessDriver::default()),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Live HTTP/1.1 workflow fixture.
pub struct Http1WorkflowFixture {
    dsl: WorkflowTransportDsl<NativeServerDriver>,
}

impl AsyncFixture for Http1WorkflowFixture {
    type ProtocolDriver = WorkflowTransportDsl<NativeServerDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: WorkflowTransportDsl::new(NativeServerDriver::http1()),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Live HTTP/2 workflow fixture.
pub struct Http2WorkflowFixture {
    dsl: WorkflowTransportDsl<NativeServerDriver>,
}

impl AsyncFixture for Http2WorkflowFixture {
    type ProtocolDriver = WorkflowTransportDsl<NativeServerDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: WorkflowTransportDsl::new(NativeServerDriver::http2()),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Live HTTP/3 workflow fixture.
#[cfg(feature = "h3")]
pub struct Http3WorkflowFixture {
    dsl: WorkflowTransportDsl<NativeServerDriver>,
}

#[cfg(feature = "h3")]
impl AsyncFixture for Http3WorkflowFixture {
    type ProtocolDriver = WorkflowTransportDsl<NativeServerDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: WorkflowTransportDsl::new(NativeServerDriver::http3()),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for end-to-end parent + child workflows over any transport.
pub struct WorkflowSpec<'a, D: PromiseTransportDriver> {
    dsl: &'a mut WorkflowTransportDsl<D>,
}

impl<D: PromiseTransportDriver> Deref for WorkflowSpec<'_, D> {
    type Target = WorkflowTransportDsl<D>;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl<D: PromiseTransportDriver> DerefMut for WorkflowSpec<'_, D> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

#[specification(tests = in_process_workflow_cases, async_fixture)]
impl<'a> WorkflowSpec<'a, InProcessDriver> {
    pub(crate) fn new(fixture: &'a mut InProcessWorkflowFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn durable_client_and_worker_execute_parent_and_child_over_in_process_connectrpc(
        &mut self,
    ) {
        self.given_connected_client_and_worker();
        self.when_client_schedules_parent_and_worker_executes_parent_and_child()
            .await;
        self.then_root_workflow_resolves_with_child_step_output();
    }
}

/// Executable specification for HTTP/1.1 workflow execution.
pub struct Http1WorkflowSpec<'a> {
    dsl: &'a mut WorkflowTransportDsl<NativeServerDriver>,
}

impl Deref for Http1WorkflowSpec<'_> {
    type Target = WorkflowTransportDsl<NativeServerDriver>;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for Http1WorkflowSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

#[specification(tests = http1_workflow_cases, async_fixture)]
impl<'a> Http1WorkflowSpec<'a> {
    pub(crate) fn new(fixture: &'a mut Http1WorkflowFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn durable_client_and_worker_execute_parent_and_child_over_http1(&mut self) {
        self.given_connected_client_and_worker();
        self.when_client_schedules_parent_and_worker_executes_parent_and_child()
            .await;
        self.then_root_workflow_resolves_with_child_step_output();
    }
}

/// Executable specification for HTTP/2 workflow execution.
pub struct Http2WorkflowSpec<'a> {
    dsl: &'a mut WorkflowTransportDsl<NativeServerDriver>,
}

impl Deref for Http2WorkflowSpec<'_> {
    type Target = WorkflowTransportDsl<NativeServerDriver>;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for Http2WorkflowSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

#[specification(tests = http2_workflow_cases, async_fixture)]
impl<'a> Http2WorkflowSpec<'a> {
    pub(crate) fn new(fixture: &'a mut Http2WorkflowFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn durable_client_and_worker_execute_parent_and_child_over_http2(&mut self) {
        self.given_connected_client_and_worker();
        self.when_client_schedules_parent_and_worker_executes_parent_and_child()
            .await;
        self.then_root_workflow_resolves_with_child_step_output();
    }
}

/// Executable specification for HTTP/3 workflow execution.
#[cfg(feature = "h3")]
pub struct Http3WorkflowSpec<'a> {
    dsl: &'a mut WorkflowTransportDsl<NativeServerDriver>,
}

#[cfg(feature = "h3")]
impl Deref for Http3WorkflowSpec<'_> {
    type Target = WorkflowTransportDsl<NativeServerDriver>;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

#[cfg(feature = "h3")]
impl DerefMut for Http3WorkflowSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

#[cfg(feature = "h3")]
#[specification(tests = http3_workflow_cases, async_fixture)]
impl<'a> Http3WorkflowSpec<'a> {
    pub(crate) fn new(fixture: &'a mut Http3WorkflowFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn durable_client_and_worker_execute_parent_and_child_over_http3(&mut self) {
        self.given_connected_client_and_worker();
        self.when_client_schedules_parent_and_worker_executes_parent_and_child()
            .await;
        self.then_root_workflow_resolves_with_child_step_output();
    }
}

in_process_workflow_cases!(in_process, InProcessWorkflowFixture);
http1_workflow_cases!(http1, Http1WorkflowFixture);
http2_workflow_cases!(http2, Http2WorkflowFixture);
#[cfg(feature = "h3")]
http3_workflow_cases!(http3, Http3WorkflowFixture);

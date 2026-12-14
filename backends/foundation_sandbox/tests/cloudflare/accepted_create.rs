//! Check the persisted creation slot without a provider connection.

use foundation_sandbox::host_client::HostIdentity;
use foundation_sandbox::shared::cloudflare::{
    accepted_create::{AcceptedCreatePhase, AcceptedCreateSlot, CreateReservation},
    workload::WorkloadOwner,
};
use foundation_sandbox::shared::error::SandboxError;

use super::support::{block_on, Harness};

fn owner(subject: &str) -> WorkloadOwner {
    WorkloadOwner::from_access(HostIdentity::new([9; 32]), "fixture", subject)
}

#[test]
fn reopening_the_slot_preserves_the_reservation() {
    let harness = Harness::new(2324, true, false);
    let owner = owner("first");
    block_on(async {
        let slot = AcceptedCreateSlot::new(harness.storage.clone());
        assert_eq!(
            slot.reserve(&owner, [1; 32], [2; 32]).await.unwrap(),
            CreateReservation::Start
        );
        drop(slot);

        let retry = AcceptedCreateSlot::new(harness.storage.clone());
        assert_eq!(
            retry.reserve(&owner, [1; 32], [2; 32]).await.unwrap(),
            CreateReservation::Observe(AcceptedCreatePhase::Pending)
        );
        assert!(retry.finish(&owner, true).await.unwrap());
        assert_eq!(
            retry.reserve(&owner, [1; 32], [2; 32]).await.unwrap(),
            CreateReservation::Observe(AcceptedCreatePhase::Ready)
        );
    });
}

#[test]
fn cancellation_cannot_replace_a_completed_operation() {
    let harness = Harness::new(2325, true, false);
    let owner = owner("first");
    let slot = AcceptedCreateSlot::new(harness.storage.clone());
    block_on(async {
        slot.reserve(&owner, [1; 32], [2; 32]).await.unwrap();
        assert!(slot.finish(&owner, true).await.unwrap());
        assert!(!slot.cancel(&owner).await.unwrap());
    });
}

#[test]
fn cancellation_wins_before_completion_and_keeps_owner_isolation() {
    let harness = Harness::new(2326, true, false);
    let first = owner("first");
    let other = owner("other");
    let slot = AcceptedCreateSlot::new(harness.storage.clone());
    block_on(async {
        slot.reserve(&first, [1; 32], [2; 32]).await.unwrap();
        let foreign_retry = slot.reserve(&other, [1; 32], [2; 32]).await.unwrap_err();
        assert!(matches!(
            foreign_retry.current_context(),
            SandboxError::Unauthorized
        ));
        let foreign_cancel = slot.cancel(&other).await.unwrap_err();
        assert!(matches!(
            foreign_cancel.current_context(),
            SandboxError::Unauthorized
        ));
        let changed_input = slot.reserve(&first, [1; 32], [3; 32]).await.unwrap_err();
        assert!(matches!(
            changed_input.current_context(),
            SandboxError::InvalidSpec { .. }
        ));

        assert!(slot.cancel(&first).await.unwrap());
        assert!(!slot.finish(&first, true).await.unwrap());
        assert_eq!(
            slot.phase(&first).await.unwrap(),
            Some(AcceptedCreatePhase::Cancelling)
        );
        slot.complete_cancellation(&first).await.unwrap();
        assert_eq!(
            slot.reserve(&first, [1; 32], [2; 32]).await.unwrap(),
            CreateReservation::Observe(AcceptedCreatePhase::Cancelled)
        );
    });
}

#[test]
fn concurrent_retries_get_one_start_and_replay_the_failure() {
    let harness = Harness::new(2327, true, false);
    let owner = owner("first");
    let slot = AcceptedCreateSlot::new(harness.storage.clone());
    block_on(async {
        let (first, second) = futures::join!(
            slot.reserve(&owner, [1; 32], [2; 32]),
            slot.reserve(&owner, [1; 32], [2; 32])
        );
        let results = [first.unwrap(), second.unwrap()];
        assert_eq!(
            results
                .iter()
                .filter(|result| **result == CreateReservation::Start)
                .count(),
            1
        );
        assert!(results.contains(&CreateReservation::Observe(AcceptedCreatePhase::Pending)));
        assert!(slot.fail(&owner, &SandboxError::StreamLost).await.unwrap());
        assert_eq!(
            slot.failure_kind(&owner).await.unwrap().as_deref(),
            Some("StreamLost")
        );
        assert_eq!(
            slot.reserve(&owner, [1; 32], [2; 32]).await.unwrap(),
            CreateReservation::Observe(AcceptedCreatePhase::Failed)
        );
    });
}

#[test]
fn retry_routes_are_stable_and_owner_scoped() {
    use foundation_sandbox::shared::cloudflare::accepted_create::CreateScope;

    let first = owner("first");
    let other = owner("other");
    let retry_key = "0000000000000001".parse().unwrap();
    let first_scope = CreateScope::new(&first, &retry_key).unwrap();
    let retry = CreateScope::new(&first, &retry_key).unwrap();
    let other_scope = CreateScope::new(&other, &retry_key).unwrap();

    assert_eq!(first_scope.id(), retry.id());
    assert_eq!(first_scope.digest(), retry.digest());
    assert_ne!(first_scope.id(), other_scope.id());
    assert_ne!(first_scope.digest(), other_scope.digest());
}

#[derive(Default)]
struct HeldHost {
    launch: std::sync::Mutex<Option<foundation_sandbox::shared::BoxFuture<'static, ()>>>,
    starts: std::sync::atomic::AtomicUsize,
}

impl foundation_sandbox::shared::control::HostSpawn for HeldHost {
    fn reaps_exits(&self) -> bool {
        true
    }

    fn spawn(&self, future: foundation_sandbox::shared::BoxFuture<'static, ()>) {
        if self
            .starts
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
            == 0
        {
            *self.launch.lock().unwrap() = Some(future);
        } else {
            std::thread::spawn(move || futures::executor::block_on(future));
        }
    }
}

impl HeldHost {
    fn release(&self) {
        let launch = self
            .launch
            .lock()
            .unwrap()
            .take()
            .expect("one accepted task");
        block_on(launch);
    }
}

#[test]
fn an_accepted_create_can_finish_after_the_response_is_lost() {
    use foundation_connectrpc::{Request, RpcCtx};
    use foundation_sandbox::shared::cloudflare::{
        accepted_create::CreateScope, testing::accepted_create_context,
    };
    use foundation_sandbox::shared::control::service::ControlService;
    use foundation_sandbox::shared::rpc::messages::{CreateEvent, CreateRequest};
    use foundation_sandbox::shared::rpc::SandboxService;
    use futures::StreamExt;

    let host = std::sync::Arc::new(HeldHost::default());
    let harness = Harness::new(2328, true, false).with_host_spawn(host.clone());
    let owner = owner("first");
    let key = "0000000000000001".parse().unwrap();
    let scope = CreateScope::new(&owner, &key).unwrap();
    let id = scope.id().clone();
    let planner = std::sync::Arc::new(super::support::planner(&harness, Some(id.clone())));
    let service = ControlService::new(planner.sandboxes(), super::support::limits());
    let context =
        accepted_create_context(&harness.ctx, planner.clone(), owner.clone(), scope, [1; 32]);
    let request = || {
        Request::new(CreateRequest {
            spec: super::support::spec(),
        })
    };

    let response = block_on(service.create(RpcCtx::client(context.clone()), request())).unwrap();
    drop(response);
    assert_eq!(harness.container.start_count(), 0);
    host.release();

    let mut retry = block_on(service.create(RpcCtx::client(context), request())).unwrap();
    let events = block_on(async {
        let mut events = Vec::new();
        while let Some(event) = retry.next().await {
            events.push(event.unwrap());
        }
        events
    });
    assert!(matches!(events.last(), Some(CreateEvent::Created(info)) if info.id == id.as_str()));
    assert_eq!(harness.container.start_count(), 1);
}

#[test]
fn only_the_owner_can_cancel_a_pending_launch() {
    use foundation_connectrpc::{Request, RpcCtx};
    use foundation_sandbox::shared::cloudflare::{
        accepted_create::CreateScope,
        testing::{accepted_create_context, cancel_accepted_creation},
    };
    use foundation_sandbox::shared::control::service::ControlService;
    use foundation_sandbox::shared::rpc::messages::{CreateEvent, CreateRequest};
    use foundation_sandbox::shared::rpc::SandboxService;
    use futures::StreamExt;

    let host = std::sync::Arc::new(HeldHost::default());
    let harness = Harness::new(2329, true, false).with_host_spawn(host.clone());
    let first = owner("first");
    let foreign = owner("foreign");
    let scope = CreateScope::new(&first, &"0000000000000001".parse().unwrap()).unwrap();
    let planner = std::sync::Arc::new(super::support::planner(&harness, Some(scope.id().clone())));
    let service = ControlService::new(planner.sandboxes(), super::support::limits());
    let context =
        accepted_create_context(&harness.ctx, planner.clone(), first.clone(), scope, [1; 32]);
    let request = || {
        Request::new(CreateRequest {
            spec: super::support::spec(),
        })
    };
    let mut response =
        block_on(service.create(RpcCtx::client(context.clone()), request())).unwrap();
    assert!(matches!(
        block_on(response.next()),
        Some(Ok(CreateEvent::Progress(_)))
    ));
    let error = block_on(cancel_accepted_creation(&planner, &foreign)).unwrap_err();
    assert!(matches!(
        error.current_context(),
        SandboxError::Unauthorized
    ));
    assert!(block_on(cancel_accepted_creation(&planner, &first)).unwrap());
    assert!(!block_on(cancel_accepted_creation(&planner, &first)).unwrap());
    drop(response);
    host.release();
    assert_eq!(harness.container.start_count(), 0);
    let mut retry = block_on(service.create(RpcCtx::client(context), request())).unwrap();
    assert!(matches!(
        block_on(retry.next()),
        Some(Ok(CreateEvent::Progress(_)))
    ));
    assert!(matches!(block_on(retry.next()), Some(Err(_))));
}

type CreateReply = std::pin::Pin<
    Box<
        dyn futures::Stream<
                Item = foundation_connectrpc::ConnectResult<
                    foundation_sandbox::shared::rpc::messages::CreateEvent,
                >,
            > + Send,
    >,
>;

struct RestartFixture {
    harness: Harness,
    host: std::sync::Arc<HeldHost>,
    owner: WorkloadOwner,
    id: foundation_sandbox::shared::ids::SandboxId,
    key: foundation_sandbox::shared::ids::UploadId,
}

impl RestartFixture {
    fn new(seed: u64) -> Self {
        use foundation_sandbox::shared::cloudflare::accepted_create::CreateScope;
        let host = std::sync::Arc::new(HeldHost::default());
        let harness = Harness::new(seed, true, false).with_host_spawn(host.clone());
        let key = "0000000000000001".parse().unwrap();
        let owner = owner("restart-owner");
        let id = CreateScope::new(&owner, &key).unwrap().id().clone();
        Self {
            harness,
            host,
            owner,
            id,
            key,
        }
    }

    fn open(&self) -> std::sync::Arc<foundation_sandbox::shared::cloudflare::DoControlPlane> {
        std::sync::Arc::new(super::support::planner(
            &self.harness,
            Some(self.id.clone()),
        ))
    }

    fn request(
        &self,
        planner: std::sync::Arc<foundation_sandbox::shared::cloudflare::DoControlPlane>,
    ) -> foundation_connectrpc::ConnectResult<CreateReply> {
        use foundation_connectrpc::{Request, RpcCtx};
        use foundation_sandbox::shared::cloudflare::accepted_create::CreateScope;
        use foundation_sandbox::shared::cloudflare::testing::accepted_create_context;
        use foundation_sandbox::shared::control::service::ControlService;
        use foundation_sandbox::shared::rpc::messages::CreateRequest;
        use foundation_sandbox::shared::rpc::SandboxService;
        let scope = CreateScope::new(&self.owner, &self.key).unwrap();
        let context = accepted_create_context(
            &self.harness.ctx,
            planner.clone(),
            self.owner.clone(),
            scope,
            [1; 32],
        );
        let service = ControlService::new(planner.sandboxes(), super::support::limits());
        block_on(service.create(
            RpcCtx::client(context),
            Request::new(CreateRequest {
                spec: super::support::spec(),
            }),
        ))
    }

    fn interrupt(&self) {
        drop(
            self.host
                .launch
                .lock()
                .unwrap()
                .take()
                .expect("original host task"),
        );
    }

    fn orphan_container(&self) {
        use foundation_sandbox::shared::cloudflare::ContainerApi;
        self.harness
            .container
            .start(
                self.harness
                    .host
                    .config
                    .start_for_spec(&super::support::spec()),
            )
            .unwrap();
    }

    fn phase(&self) -> Option<AcceptedCreatePhase> {
        block_on(AcceptedCreateSlot::new(self.harness.storage.clone()).phase(&self.owner)).unwrap()
    }
}

/// See the [accepted creation guide](../../docs/guides/how-to-run-a-cloudflare-sandbox.md#create-progress-and-disconnects).
#[test]
fn a_retry_after_restart_cleans_up_and_returns_a_saved_failure() {
    use futures::StreamExt;
    let fixture = RestartFixture::new(2330);
    let old = fixture.open();
    drop(fixture.request(old.clone()).unwrap());
    fixture.orphan_container();
    fixture.interrupt();
    drop(old);

    let new = fixture.open();
    let mut retry = fixture.request(new.clone()).unwrap();
    assert_eq!(fixture.phase(), Some(AcceptedCreatePhase::Failed));
    assert!(block_on(retry.next()).unwrap().is_ok());
    assert!(block_on(retry.next()).unwrap().is_err());
    assert_eq!(fixture.harness.container.start_count(), 1);
    assert_eq!(fixture.harness.container.destroy_count(), 1);
    assert!(!fixture.harness.container.is_running());
    block_on(new.on_alarm());
    assert_eq!(fixture.harness.container.destroy_count(), 1);
}

#[test]
fn a_restart_alarm_waits_for_cleanup_before_completing_cancellation() {
    use foundation_sandbox::shared::cloudflare::testing::cancel_accepted_creation;
    let fixture = RestartFixture::new(2331);
    let old = fixture.open();
    drop(fixture.request(old.clone()).unwrap());
    fixture.orphan_container();
    assert!(block_on(cancel_accepted_creation(&old, &fixture.owner)).unwrap());
    fixture.interrupt();
    drop(old);

    let new = fixture.open();
    fixture
        .harness
        .container
        .fail_next_destroy("provider must retry cleanup");
    block_on(new.on_alarm());
    assert_eq!(fixture.phase(), Some(AcceptedCreatePhase::Cancelling));
    assert!(fixture.harness.alarm.value().is_some());
    assert!(fixture.harness.container.is_running());

    block_on(new.on_alarm());
    assert_eq!(fixture.phase(), Some(AcceptedCreatePhase::Cancelled));
    assert!(!fixture.harness.container.is_running());
    assert_eq!(fixture.harness.container.start_count(), 1);
    assert_eq!(fixture.harness.container.destroy_count(), 2);
}

#[test]
fn an_accepted_ready_guest_survives_a_restart_before_the_terminal_write() {
    use foundation_sandbox::shared::cloudflare::SandboxIndex;
    use foundation_sandbox::shared::rpc::messages::CreateEvent;
    use futures::StreamExt;
    const SLOT_KEY: &str = "sandbox.accepted_create.v1";
    let fixture = RestartFixture::new(2332);
    let old = fixture.open();
    drop(fixture.request(old.clone()).unwrap());
    let pending = fixture.harness.storage.value(SLOT_KEY).unwrap();
    fixture.host.release();
    assert_eq!(fixture.phase(), Some(AcceptedCreatePhase::Ready));

    // Recreate the durable state after the guest is saved and before the terminal write.
    fixture.harness.storage.insert(SLOT_KEY, pending);
    block_on(fixture.harness.index.remove(&fixture.id)).unwrap();
    drop(old);
    let new = fixture.open();
    let mut retry = fixture.request(new).unwrap();
    assert_eq!(fixture.phase(), Some(AcceptedCreatePhase::Ready));
    assert!(fixture.harness.index.get(&fixture.id).is_some());
    assert!(matches!(
        block_on(retry.next()),
        Some(Ok(CreateEvent::Progress(_)))
    ));
    assert!(
        matches!(block_on(retry.next()), Some(Ok(CreateEvent::Created(info))) if info.id == fixture.id.as_str())
    );
    assert_eq!(fixture.harness.container.start_count(), 1);
    assert_eq!(fixture.harness.container.destroy_count(), 0);
}

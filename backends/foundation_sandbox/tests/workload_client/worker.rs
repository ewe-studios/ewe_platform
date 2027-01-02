//! Check the local Worker operations in the named host deployment guide.
//!
//! See [the Worker deployment guide](../../docs/guides/cloudflare/how-to-deploy-worker-to-project.md).
//! See [the task recovery guide](../../docs/guides/local/how-to-recover-a-sandbox-task.md).

use std::sync::atomic::Ordering;

use foundation_context::Ctx;
use foundation_sandbox::host_client::{
    HostEndpoint, HostIdentity, HostRegistration, NamedHostError, RegisteredHost,
};
use foundation_sandbox::native::workload::{cleanup_worker, stop_workload};
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::ids::SlaveName;
use foundation_sandbox::shared::personal_host::{PersonalHostKey, PersonalHostSession};
use foundation_sandbox::shared::worker_workload::{
    WorkerCleanupCandidate, WorkerPublicationDestination,
};
use sha2::{Digest as _, Sha256};

use super::transport::{personal_client, program_client};

mod deployment;

#[test]
fn stopping_a_named_python_program_removes_its_route_without_worker_cleanup() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let (owner, identity, url) = plane("owner@example.net");
        let registration =
            registration(HostEndpoint::CloudflareToken { host: owner, url }, identity);
        let host = registration.registration.name.clone();
        let name: SlaveName = "python".parse().unwrap();
        let (client, registry) = program_client(
            &ctx,
            registration,
            "000000000001".parse().unwrap(),
            name.clone(),
        )
        .await;
        let stopped = stop_workload(&ctx, &client, Some(&host), &name, false)
            .await
            .unwrap();
        assert_eq!(stopped.substrate_exit_code, Some(0));
        assert_eq!(registry.routes(&name).await.unwrap(), Vec::new());
    });
}

#[test]
fn task_history_fetches_only_the_saved_generation_in_the_original_scope() {
    use foundation_sandbox::shared::ids::SandboxId;
    use foundation_sandbox::shared::task_history::{TaskCaller, TaskScope};
    use futures::TryStreamExt as _;

    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let (owner, identity, url) = plane("owner@example.net");
        let registration = registration(
            HostEndpoint::CloudflareToken {
                host: owner.clone(),
                url,
            },
            identity.clone(),
        );
        let host = registration.registration.name.clone();
        let name: SlaveName = "python".parse().unwrap();
        let id: SandboxId = "000000000001".parse().unwrap();
        let other_generation = "000000000002".parse().unwrap();
        let (client, _) = program_client(&ctx, registration, id.clone(), name.clone()).await;
        let scope = TaskScope {
            plane: identity,
            personal: Some(owner),
            caller: TaskCaller::TokenOwner,
        };
        assert!(matches!(
            client
                .workload_fetch_root(&host, &name, &other_generation, &scope)
                .await,
            Err(NamedHostError::Sandbox(SandboxError::Unauthorized))
        ));
        let mut foreign = scope.clone();
        foreign.personal = Some(plane("other@example.net").0);
        assert!(matches!(
            client
                .workload_fetch_root(&host, &name, &id, &foreign)
                .await,
            Err(NamedHostError::Sandbox(SandboxError::Unauthorized))
        ));
        let response = client
            .workload_fetch_root(&host, &name, &id, &scope)
            .await
            .unwrap();
        assert_eq!(response.status, 200);
        let chunks = response.body.try_collect::<Vec<_>>().await.unwrap();
        assert_eq!(chunks, [b"same ".to_vec(), b"selection".to_vec()]);
    });
}

#[test]
fn worker_cleanup_with_no_candidates_needs_only_the_verified_host_session() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let (owner, identity, url) = plane("owner@example.net");
        let registration =
            registration(HostEndpoint::CloudflareToken { host: owner, url }, identity);
        let host = registration.registration.name.clone();
        let (client, credential_reads) = personal_client(&ctx, registration, Vec::new());
        cleanup_worker(&ctx, &client, &host, &"web".parse().unwrap(), None)
            .await
            .unwrap();
        assert_eq!(credential_reads.load(Ordering::Relaxed), 1);
    });
}

#[test]
fn worker_cleanup_rejects_a_foreign_endpoint_before_reading_the_saved_credential() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let (owner, identity, _) = plane("owner@example.net");
        let (_, _, foreign) = plane("other@example.net");
        let registration = registration(
            HostEndpoint::CloudflareToken {
                host: owner,
                url: foreign,
            },
            identity,
        );
        let host = registration.registration.name.clone();
        let (client, credential_reads) = personal_client(&ctx, registration, Vec::new());
        let result = cleanup_worker(&ctx, &client, &host, &"web".parse().unwrap(), None).await;
        assert!(matches!(
            result,
            Err(NamedHostError::Sandbox(SandboxError::Unauthorized))
        ));
        assert_eq!(credential_reads.load(Ordering::Relaxed), 0);
    });
}

#[test]
fn worker_cleanup_rejects_a_grantee_before_reading_the_saved_credential() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let (plane, identity, url) = plane("owner@example.net");
        let endpoint = HostEndpoint::CloudflarePersonal {
            url,
            session: PersonalHostSession {
                host: plane,
                signed_in_email: "grantee@example.net".into(),
                application: "app".into(),
                audience: "audience".into(),
            },
        };
        let registration = registration(endpoint, identity);
        let host = registration.registration.name.clone();
        let (client, credential_reads) = personal_client(&ctx, registration, Vec::new());
        let result = cleanup_worker(&ctx, &client, &host, &"web".parse().unwrap(), None).await;
        assert!(matches!(
            result,
            Err(NamedHostError::Sandbox(SandboxError::Unauthorized))
        ));
        assert_eq!(credential_reads.load(Ordering::Relaxed), 0);
    });
}

#[test]
fn worker_cleanup_checks_the_entire_batch_before_using_provider_credentials() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let (owner, identity, url) = plane("owner@example.net");
        let (foreign, foreign_identity, foreign_url) = plane("other@example.net");
        let local_receipt = "000000000001".parse().unwrap();
        let foreign_receipt = "000000000002".parse().unwrap();
        let candidates = vec![
            WorkerCleanupCandidate {
                destination: WorkerPublicationDestination::for_receipt(
                    &owner,
                    &identity,
                    &url,
                    &local_receipt,
                )
                .unwrap(),
                receipt: local_receipt,
            },
            WorkerCleanupCandidate {
                destination: WorkerPublicationDestination::for_receipt(
                    &foreign,
                    &foreign_identity,
                    &foreign_url,
                    &foreign_receipt,
                )
                .unwrap(),
                receipt: foreign_receipt,
            },
        ];
        let registration =
            registration(HostEndpoint::CloudflareToken { host: owner, url }, identity);
        let host = registration.registration.name.clone();
        let (client, credential_reads) = personal_client(&ctx, registration, candidates);
        let result = cleanup_worker(&ctx, &client, &host, &"web".parse().unwrap(), None).await;
        assert!(matches!(
            result,
            Err(NamedHostError::Sandbox(SandboxError::Unauthorized))
        ));
        assert_eq!(credential_reads.load(Ordering::Relaxed), 1);
    });
}

fn plane(owner: &str) -> (PersonalHostKey, HostIdentity, String) {
    let key = PersonalHostKey::new(&"a".repeat(32), owner, "dev").unwrap();
    let script = format!("ewe-ph-{}", &key.digest()[..56]);
    let identity = HostIdentity::new(
        Sha256::new()
            .chain_update(key.account())
            .chain_update([0_u8])
            .chain_update(&script)
            .finalize()
            .into(),
    );
    (
        key,
        identity,
        format!("https://{script}.example.workers.dev"),
    )
}

fn registration(endpoint: HostEndpoint, identity: HostIdentity) -> RegisteredHost {
    RegisteredHost {
        registration: HostRegistration {
            name: "edge".parse().unwrap(),
            endpoint,
            credential: "fixture".into(),
        },
        identity,
    }
}

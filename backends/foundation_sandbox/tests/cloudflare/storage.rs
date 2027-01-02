//! Exercise the Worker provider with persistent object storage and the existing recovery path.
//! See the [personal host guide](../../docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md).

use std::sync::Arc;

use foundation_db::{BlobStore, JsonFileStorage, StorageError};
use foundation_nativeapis::shared::vfs::{
    AsyncVfsDirectory, AsyncVfsFile, AsyncVfsFileSystem, OpenMode,
};
use foundation_sandbox::host_client::HostIdentity;
use foundation_sandbox::shared::cloudflare::control::SANDBOX_ID_KEY;
use foundation_sandbox::shared::cloudflare::storage::{WorkerBinding, WorkerDeploymentManager};
use foundation_sandbox::shared::cloudflare::store::SANDBOX_KEY;
use foundation_sandbox::shared::cloudflare::DoControlPlane;
use foundation_sandbox::shared::control::{RecordStore, SandboxState};
use foundation_sandbox::shared::driver::{SlaveEndpoint, StoredRecord};
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::ids::DriverId;
use foundation_sandbox::shared::personal_host::PersonalHostKey;
use foundation_storage::{DeploymentStore, DeploymentStoreProvider};
use sha2::{Digest, Sha256};

use super::support::{block_on, limits, spec, Harness};

const FILE: &str = "projects/web/config.toml";

fn keys() -> [PersonalHostKey; 4] {
    let a = "a".repeat(32);
    let b = "b".repeat(32);
    [
        PersonalHostKey::new(&a, "Alice@Example.test", "dev").unwrap(),
        PersonalHostKey::new(&a, "bob@example.test", "dev").unwrap(),
        PersonalHostKey::new(&b, "alice@example.test", "dev").unwrap(),
        PersonalHostKey::new(&a, "alice@example.test", "prod").unwrap(),
    ]
}

fn fingerprint(key: &PersonalHostKey) -> HostIdentity {
    let input = format!("{}\0ewe-ph-{}", key.account(), &key.digest()[..56]);
    HostIdentity::new(Sha256::digest(input.as_bytes()).into())
}

fn record(h: &Harness, value: u64) -> StoredRecord {
    StoredRecord {
        id: h.id(),
        driver: DriverId::CloudflareContainer,
        spec: spec().with_name("web".parse().unwrap()),
        state: SandboxState::Ready,
        created_unix_ms: value,
        expires_at_unix_ms: None,
        manifest: None,
        endpoint: Some(SlaveEndpoint::CloudflarePort { port: 1024 }),
    }
}

#[test]
fn worker_reopens_four_object_namespaces_with_the_same_guest_and_file() {
    let directory = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    for pass in 0..3 {
        for (index, key) in keys().into_iter().enumerate() {
            let mut h = Harness::new(40 + index as u64, true, false);
            let binding = WorkerBinding::verify(key.clone(), &fingerprint(&key)).unwrap();
            let path = directory.path().join(format!("{}.json", key.digest()));
            h.host.storage = Arc::new(JsonFileStorage::new(path).unwrap());
            block_on(async {
                let manager = WorkerDeploymentManager::for_test(&h.ctx, &h.host, &binding);
                let pair = manager.open(key.clone()).await.unwrap();
                assert_eq!(pair.key(), &key);
                let mut value = u8::try_from(index).expect("the fixture index fits in one byte");
                if pass == 0 {
                    pair.files()
                        .mkdir_async("projects/web".into())
                        .await
                        .unwrap();
                } else if pass == 1 && index == 0 {
                    value = 9;
                } else {
                    if pass == 2 && index == 0 {
                        value = 9;
                    }
                    let rows = pair.repository().list().await.unwrap();
                    assert_eq!(rows, vec![record(&h, u64::from(value))]);
                    let dir = pair
                        .files()
                        .open_directory_async("projects/web".into())
                        .await
                        .unwrap();
                    assert_eq!(dir.list_async().await.unwrap().len(), 1);
                    let file = pair
                        .files()
                        .open_async(FILE.into(), OpenMode::Read)
                        .await
                        .unwrap();
                    assert_eq!(file.read_at_async(1, 0).await.unwrap(), vec![value]);
                    check_record_and_traversal(&h, &pair, value).await;
                    return;
                }
                pair.repository()
                    .put(record(&h, u64::from(value)))
                    .await
                    .unwrap();
                let file = pair.files().create_async(FILE.into(), 0o600).await.unwrap();
                assert_eq!(file.write_at_async(vec![value], 0).await.unwrap(), 1);
                file.sync_data_async().await.unwrap();
            });
        }
    }
}

async fn check_record_and_traversal(
    h: &Harness,
    pair: &foundation_sandbox::shared::cloudflare::storage::WorkerDeploymentStore,
    value: u8,
) {
    let bytes = h.host.storage.get_blob(SANDBOX_KEY).await.unwrap().unwrap();
    assert_eq!(
        serde_json::from_slice::<StoredRecord>(&bytes).unwrap(),
        record(h, u64::from(value))
    );
    for path in ["../sandbox", "web/../../sandbox", "web\\..\\sandbox"] {
        assert!(pair.files().create_async(path.into(), 0o600).await.is_err());
    }
    assert!(pair.files().store().get_blob(SANDBOX_KEY).await.is_err());
    assert_eq!(
        h.host.storage.get_blob(SANDBOX_KEY).await.unwrap(),
        Some(bytes)
    );
}

#[test]
fn worker_alarm_recovers_an_existing_ready_guest_and_its_file() {
    let h = Harness::new(52, true, false);
    h.scripted.with_info_prepared(true);
    let key = keys()[0].clone();
    let binding = WorkerBinding::verify(key.clone(), &fingerprint(&key)).unwrap();
    let bytes = serde_json::to_vec(&record(&h, 0)).unwrap();
    h.storage.insert(SANDBOX_KEY, bytes.clone());
    h.storage
        .insert(SANDBOX_ID_KEY, h.id().to_string().into_bytes());
    block_on(async {
        {
            let manager = WorkerDeploymentManager::for_test(&h.ctx, &h.host, &binding);
            let pair = manager.open(key.clone()).await.unwrap();
            let file = pair.files().create_async(FILE.into(), 0o600).await.unwrap();
            assert_eq!(file.write_at_async(b"web".to_vec(), 0).await.unwrap(), 3);
        }
        let manager = WorkerDeploymentManager::for_test(&h.ctx, &h.host, &binding);
        let reopened = Arc::new(manager.open(key.clone()).await.unwrap());
        let plane = DoControlPlane::open_personal(
            h.ctx.clone(),
            h.host.clone(),
            None,
            limits(),
            &binding,
            reopened,
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(plane.id(), &h.id());
        assert_eq!(h.storage.value(SANDBOX_KEY), Some(bytes));
        let pair = plane.deployment().unwrap();
        assert_eq!(pair.key(), &key);
        assert_eq!(
            pair.files().read_file_async(FILE.into()).await.unwrap(),
            b"web"
        );
        plane.restore().await;
        assert_eq!(h.container.start_count(), 1);
        assert_eq!(plane.sandboxes().list().await.unwrap().len(), 1);
    });
}

struct FailRead(&'static str);

#[async_trait::async_trait]
impl BlobStore for FailRead {
    async fn get_blob(&self, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        if key == self.0 {
            return Err(StorageError::Backend("injected read failure".into()));
        }
        assert_eq!(key, SANDBOX_KEY);
        Ok(None)
    }
    async fn blob_exists(&self, key: &str) -> Result<bool, StorageError> {
        Ok(self.get_blob(key).await?.is_some())
    }
    async fn put_blob(&self, _: &str, _: &[u8]) -> Result<(), StorageError> {
        panic!("a failed open must not write")
    }
    async fn delete_blob(&self, _: &str) -> Result<(), StorageError> {
        panic!("a failed open must not delete")
    }
}

#[test]
fn worker_rejects_other_bindings_and_fails_if_either_view_cannot_open() {
    let mut h = Harness::new(53, true, false);
    let key = keys()[0].clone();
    let binding = WorkerBinding::verify(key.clone(), &fingerprint(&key)).unwrap();
    for failed in [SANDBOX_KEY, "vfs/meta/"] {
        h.host.storage = Arc::new(FailRead(failed));
        let manager = WorkerDeploymentManager::for_test(&h.ctx, &h.host, &binding);
        for other in keys().into_iter().skip(1) {
            assert!(WorkerBinding::verify(key.clone(), &fingerprint(&other)).is_err());
            assert!(WorkerBinding::verify(other.clone(), &fingerprint(&key)).is_err());
            let error = block_on(manager.open(other)).err().unwrap();
            assert!(matches!(
                error.current_context(),
                SandboxError::Unauthorized
            ));
        }
        let error = block_on(manager.open(key.clone())).err().unwrap();
        assert!(matches!(error.current_context(), SandboxError::Io { .. }));
    }
}

#[test]
fn recovery_rejects_a_different_object_or_binding_before_writing_the_identifier() {
    let h = Harness::new(54, true, false);
    let other = Harness::new(55, true, false);
    let [alice, bob, ..] = keys();
    let binding = WorkerBinding::verify(alice.clone(), &fingerprint(&alice)).unwrap();
    let foreign = WorkerBinding::verify(bob.clone(), &fingerprint(&bob)).unwrap();
    let manager = WorkerDeploymentManager::for_test(&h.ctx, &h.host, &binding);
    let pair = Arc::new(block_on(manager.open(alice)).unwrap());
    let mut storage = h.host.clone();
    storage.storage = Arc::clone(&other.host.storage);
    let mut index = h.host.clone();
    index.index = Arc::clone(&other.host.index);
    let mut alarm = h.host.clone();
    alarm.alarm = Arc::clone(&other.host.alarm);
    for (host, identity) in [
        (other.host.clone(), &binding),
        (storage, &binding),
        (index, &binding),
        (alarm, &binding),
        (h.host.clone(), &foreign),
    ] {
        let error = block_on(DoControlPlane::open_personal(
            h.ctx.clone(),
            host,
            Some(h.id()),
            limits(),
            identity,
            Arc::clone(&pair),
        ))
        .err()
        .unwrap();
        assert!(matches!(
            error.current_context(),
            SandboxError::Unauthorized
        ));
        assert_eq!(h.storage.keys(), Vec::<String>::new());
        assert_eq!(other.storage.keys(), Vec::<String>::new());
    }
}

#[test]
fn staged_workload_reopens_the_original_part_and_receipt_keys() {
    use foundation_sandbox::shared::cloudflare::workload::{
        ClaimedWorkload, CloudflareWorkloadLimits, WorkloadOwner,
    };
    use foundation_sandbox::shared::guest_deploy::WorkloadUpload;
    use foundation_sandbox::shared::Secret;
    use futures::TryStreamExt;

    let h = Harness::new(56, true, false);
    let key = keys()[0].clone();
    let binding = WorkerBinding::verify(key.clone(), &fingerprint(&key)).unwrap();
    let owner = WorkloadOwner::from_bearer(fingerprint(&key), &Secret::new("caller"));
    block_on(async {
        {
            let manager = WorkerDeploymentManager::for_test(&h.ctx, &h.host, &binding);
            let pair = manager.open(key.clone()).await.unwrap();
            let slot = pair.workload_slot(CloudflareWorkloadLimits::default());
            slot.stage(
                &h.ctx,
                owner.clone(),
                super::workload::begin(b"onetwo"),
                futures::stream::iter([
                    Ok(WorkloadUpload::Chunk(b"one".to_vec())),
                    Ok(WorkloadUpload::Chunk(b"two".to_vec())),
                ]),
                &limits(),
            )
            .await
            .unwrap();
        }
        assert_eq!(h.storage.value("workload:part:0").unwrap(), b"one");
        assert_eq!(h.storage.value("workload:part:1").unwrap(), b"two");
        assert!(h.storage.value("workload:receipt").is_some());
        let manager = WorkerDeploymentManager::for_test(&h.ctx, &h.host, &binding);
        let pair = manager.open(key).await.unwrap();
        let slot = pair.workload_slot(CloudflareWorkloadLimits::default());
        let ClaimedWorkload::Activate { bytes, .. } = slot.claim(&h.ctx, &owner).await.unwrap()
        else {
            panic!("the workload must still await activation");
        };
        assert_eq!(
            bytes.try_collect::<Vec<_>>().await.unwrap(),
            [b"one".to_vec(), b"two".to_vec()]
        );
    });
}

#[test]
fn worker_rejects_exchanged_files_in_both_directions_before_reading() {
    let mut alice = Harness::new(57, true, false);
    let mut bob = Harness::new(58, true, false);
    alice.host.storage = Arc::new(FailRead(SANDBOX_KEY));
    bob.host.storage = Arc::new(FailRead(SANDBOX_KEY));
    let [a, b, ..] = keys();
    for (left, right) in [(&a, &b), (&b, &a), (&a, &a)] {
        let first = WorkerBinding::verify(left.clone(), &fingerprint(left)).unwrap();
        let second = WorkerBinding::verify(right.clone(), &fingerprint(right)).unwrap();
        let records = WorkerDeploymentManager::for_test(&alice.ctx, &alice.host, &first);
        let files = WorkerDeploymentManager::for_test(&bob.ctx, &bob.host, &second);
        let error = block_on(records.with_test_files(&files).open(left.clone()))
            .err()
            .unwrap();
        assert!(matches!(
            error.current_context(),
            SandboxError::Unauthorized
        ));
    }
}

#[test]
fn worker_rejects_corrupt_files_without_changing_the_existing_record() {
    let h = Harness::new(59, true, false);
    let key = keys()[0].clone();
    let binding = WorkerBinding::verify(key.clone(), &fingerprint(&key)).unwrap();
    let bytes = serde_json::to_vec(&record(&h, 0)).unwrap();
    h.storage.insert(SANDBOX_KEY, bytes.clone());
    h.storage.insert("vfs/meta/", b"corrupt".to_vec());
    let manager = WorkerDeploymentManager::for_test(&h.ctx, &h.host, &binding);
    assert!(block_on(manager.open(key)).is_err());
    assert_eq!(h.storage.value(SANDBOX_KEY), Some(bytes));
    assert_eq!(h.storage.value("vfs/meta/"), Some(b"corrupt".to_vec()));
    assert!(h.storage.value(SANDBOX_ID_KEY).is_none());
}

#[test]
fn worker_does_not_rebind_an_existing_workload_or_guest() {
    use foundation_sandbox::shared::cloudflare::workload::{
        CloudflareWorkloadLimits, WorkloadOwner,
    };
    use foundation_sandbox::shared::Secret;

    let h = Harness::new(60, true, false);
    let [alice, bob, ..] = keys();
    let binding = WorkerBinding::verify(alice.clone(), &fingerprint(&alice)).unwrap();
    let other = WorkerBinding::verify(bob.clone(), &fingerprint(&bob)).unwrap();
    let owner = WorkloadOwner::from_bearer(fingerprint(&alice), &Secret::new("caller"));
    let registered = b"123456abcdef".to_vec();
    h.storage.insert(SANDBOX_ID_KEY, registered.clone());
    block_on(async {
        let manager = WorkerDeploymentManager::for_test(&h.ctx, &h.host, &binding);
        let pair = Arc::new(manager.open(alice).await.unwrap());
        let slot = pair.workload_slot(CloudflareWorkloadLimits::default());
        slot.bind_owner(&owner).await.unwrap();
        let wrong = WorkerDeploymentManager::for_test(&h.ctx, &h.host, &other);
        assert!(wrong.open(bob).await.is_err());
        assert_eq!(slot.bound_owner().await.unwrap(), Some(owner));
        assert!(DoControlPlane::open_personal(
            h.ctx.clone(),
            h.host.clone(),
            Some(h.id()),
            limits(),
            &binding,
            pair,
        )
        .await
        .is_err());
        assert_eq!(h.storage.value(SANDBOX_ID_KEY), Some(registered));
    });
}

#[test]
fn worker_reopens_a_file_across_a_block_boundary() {
    use foundation_nativeapis::shared::vfs::blob_delta::BlobDeltaConfig;
    let h = Harness::new(61, true, false);
    let key = keys()[0].clone();
    let binding = WorkerBinding::verify(key.clone(), &fingerprint(&key)).unwrap();
    let width = BlobDeltaConfig::default().chunk_size;
    block_on(async {
        {
            let manager = WorkerDeploymentManager::for_test(&h.ctx, &h.host, &binding);
            let pair = manager.open(key.clone()).await.unwrap();
            let file = pair.files().create_async(FILE.into(), 0o600).await.unwrap();
            assert_eq!(file.write_at_async(vec![1; width], 0).await.unwrap(), width);
            assert_eq!(
                file.write_at_async(vec![2, 3], width as u64 - 1)
                    .await
                    .unwrap(),
                2
            );
            file.sync_data_async().await.unwrap();
        }
        let manager = WorkerDeploymentManager::for_test(&h.ctx, &h.host, &binding);
        let pair = manager.open(key).await.unwrap();
        let file = pair
            .files()
            .open_async(FILE.into(), OpenMode::Read)
            .await
            .unwrap();
        assert_eq!(
            file.read_at_async(3, width as u64 - 2).await.unwrap(),
            [1, 2, 3]
        );
        let blocks: Vec<_> = h
            .storage
            .keys()
            .into_iter()
            .filter(|key| key.starts_with("vfs/data-id/"))
            .map(|key| h.storage.value(&key).unwrap().len())
            .collect();
        assert_eq!(blocks, [width, 1]);
    });
}

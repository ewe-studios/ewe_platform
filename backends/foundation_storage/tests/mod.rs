//! Check a service adapter against the public provider and store contracts.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use foundation_context::Ctx;
use foundation_core::valtron::valtron_test;
use foundation_nativeapis::MemoryFs;
use foundation_storage::{DeploymentStore, DeploymentStoreProvider};
use foundation_vfs::AsyncVfsFileSystem;

// The fixture supplies verified opaque keys. Each real service defines its own key type.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Key(u8);

type Records = Arc<Mutex<BTreeMap<String, String>>>;

#[derive(Clone, Debug)]
struct Pair {
    key: Key,
    records: Records,
    files: MemoryFs,
}

impl DeploymentStore for Pair {
    type Key = Key;
    type Repository = Records;
    type Files = MemoryFs;

    fn key(&self) -> &Key {
        &self.key
    }

    fn repository(&self) -> &Records {
        &self.records
    }

    fn files(&self) -> &MemoryFs {
        &self.files
    }
}

#[derive(Clone, Debug, Default)]
struct Provider {
    revoked: Option<Key>,
    records: BTreeMap<Key, (Key, Records)>,
    files: BTreeMap<Key, (Key, MemoryFs)>,
}

impl Provider {
    fn register(&mut self, key: Key) {
        self.records.insert(key, (key, Records::default()));
        self.files.insert(key, (key, MemoryFs::new(Ctx::host())));
    }
}

#[derive(Debug, PartialEq, Eq)]
enum OpenError {
    Missing,
    Mismatch,
    Revoked,
}

impl DeploymentStoreProvider for Provider {
    type Key = Key;
    type Store = Pair;
    type Error = OpenError;

    async fn open(&self, key: Key) -> Result<Pair, OpenError> {
        if self.revoked == Some(key) {
            return Err(OpenError::Revoked);
        }
        let (record_key, records) = self.records.get(&key).ok_or(OpenError::Missing)?;
        let (file_key, files) = self.files.get(&key).ok_or(OpenError::Missing)?;
        if record_key != &key || file_key != &key {
            return Err(OpenError::Mismatch);
        }
        files
            .stat_async("/".into())
            .await
            .map_err(|_| OpenError::Missing)?;
        Ok(Pair {
            key,
            records: Arc::clone(records),
            files: files.clone(),
        })
    }
}

async fn save(store: &impl DeploymentStore<Repository = Records>, marker: &str) {
    store
        .files()
        .write_file_async("/config".into(), marker.as_bytes().to_vec())
        .await
        .unwrap();
    store
        .repository()
        .lock()
        .unwrap()
        .insert("web".into(), marker.into());
}

async fn verify<P: DeploymentStoreProvider<Key = Key, Error = OpenError>>(
    provider: &P,
    key: Key,
    expected: &str,
) where
    P::Store: DeploymentStore<Repository = Records>,
{
    let store = provider.open(key).await.unwrap();
    assert_eq!(store.key(), &key);
    assert_eq!(store.repository().lock().unwrap()["web"], expected);
    assert_eq!(
        store
            .files()
            .read_file_async("/config".into())
            .await
            .unwrap(),
        expected.as_bytes()
    );
}

// WHY: Two identities and two roles can use the same path and guest name.
// WHAT: Reopening each pair finds its own files and records after another pair changes.
#[valtron_test]
async fn reopen_by_key_keeps_roles_and_identities_separate() {
    let mut client = Provider::default();
    let mut plane = Provider::default();
    client.register(Key(1));
    client.register(Key(2));
    plane.register(Key(1));
    save(&client.open(Key(1)).await.unwrap(), "first").await;
    save(&client.open(Key(2)).await.unwrap(), "other").await;
    save(&plane.open(Key(1)).await.unwrap(), "server").await;
    save(&client.open(Key(1)).await.unwrap(), "updated").await;

    verify(&client, Key(1), "updated").await;
    verify(&client, Key(2), "other").await;
    verify(&plane, Key(1), "server").await;
}

// WHY: A previous success must not authorize a mismatched or revoked binding after restart.
// WHAT: A fresh provider rejects either foreign handle, a missing half and revocation without changing stored values.
#[valtron_test]
async fn reopening_rechecks_both_bindings_and_revocation() {
    let mut original = Provider::default();
    let a = Key(1);
    let b = Key(2);
    original.register(a);
    original.register(b);
    save(&original.open(a).await.unwrap(), "alice").await;
    save(&original.open(b).await.unwrap(), "bob").await;

    let mut restarted = original.clone();
    restarted.records.insert(a, original.records[&b].clone());
    assert_eq!(restarted.open(a).await.unwrap_err(), OpenError::Mismatch);
    restarted.records.remove(&a);
    assert_eq!(restarted.open(a).await.unwrap_err(), OpenError::Missing);

    let mut restarted = original.clone();
    restarted.files.insert(a, original.files[&b].clone());
    assert_eq!(restarted.open(a).await.unwrap_err(), OpenError::Mismatch);
    restarted.files.remove(&a);
    assert_eq!(restarted.open(a).await.unwrap_err(), OpenError::Missing);

    let mut restarted = original.clone();
    restarted.revoked = Some(a);
    assert_eq!(restarted.open(a).await.unwrap_err(), OpenError::Revoked);
    verify(&original, a, "alice").await;
    verify(&restarted, b, "bob").await;
}

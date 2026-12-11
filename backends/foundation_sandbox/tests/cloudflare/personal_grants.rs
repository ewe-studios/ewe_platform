use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::Poll;

use foundation_core::valtron::valtron_test;
use foundation_db::core::storage_provider::BlobStore;
use foundation_sandbox::shared::cloudflare::personal_grants::{
    GrantCoordinator, GrantError, GrantPolicy,
};
use foundation_sandbox::shared::cloudflare::testing::MemoryDoStorage;
use foundation_sandbox::shared::personal_host::PersonalHostKey;

#[derive(Default)]
struct Policy {
    emails: Mutex<BTreeSet<String>>,
    restrictions: Mutex<Vec<String>>,
    interrupt: AtomicBool,
}

impl GrantPolicy for Policy {
    async fn ensure_email(&self, email: &str) -> Result<(), GrantError> {
        let mut snapshot = self.emails.lock().unwrap().clone();
        let mut first = true;
        futures::future::poll_fn(|cx| {
            if std::mem::take(&mut first) {
                cx.waker().wake_by_ref();
                Poll::Pending
            } else {
                Poll::Ready(())
            }
        })
        .await;
        snapshot.insert(email.to_owned());
        *self.emails.lock().unwrap() = snapshot;
        if self.interrupt.swap(false, Ordering::SeqCst) {
            return Err(GrantError::Provider);
        }
        Ok(())
    }
}

#[valtron_test]
async fn independent_grants_survive_an_interrupted_update_and_preserve_other_users() {
    let store: Arc<dyn BlobStore> = Arc::new(MemoryDoStorage::new());
    let host = PersonalHostKey::new("lab", "owner@example.test").unwrap();
    let policy = Policy::default();
    *policy.restrictions.lock().unwrap() = vec!["require:team-engineering".into()];
    let coordinator = GrantCoordinator::new(store.clone());
    let (alice, bob) = futures::join!(
        coordinator.grant(&host, host.owner(), "alice@example.test", &policy),
        coordinator.grant(&host, host.owner(), "bob@example.test", &policy),
    );
    alice.unwrap();
    bob.unwrap();
    assert_eq!(
        coordinator
            .grant(&host, "alice@example.test", "eve@example.test", &policy)
            .await,
        Err(GrantError::Forbidden)
    );
    policy.interrupt.store(true, Ordering::SeqCst);
    assert_eq!(
        coordinator
            .grant(&host, host.owner(), "chris@example.test", &policy)
            .await,
        Err(GrantError::Provider)
    );
    assert_eq!(
        store.get_blob("pending").await.unwrap().unwrap(),
        b"chris@example.test"
    );
    drop(coordinator);
    let recovered = GrantCoordinator::new(store.clone());
    recovered
        .grant(&host, host.owner(), "dana@example.test", &policy)
        .await
        .unwrap();
    recovered
        .grant(&host, host.owner(), "dana@example.test", &policy)
        .await
        .unwrap();
    assert!(store.get_blob("pending").await.unwrap().is_none());
    let emails = policy.emails.lock().unwrap().clone();
    assert_eq!(
        emails,
        [
            "alice@example.test",
            "bob@example.test",
            "chris@example.test",
            "dana@example.test"
        ]
        .into_iter()
        .map(String::from)
        .collect()
    );
    assert_eq!(
        *policy.restrictions.lock().unwrap(),
        ["require:team-engineering"]
    );
}

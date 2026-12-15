//! Concurrent personal Worker grants keep every email and every restriction.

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
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::personal_host::PersonalHostKey;

/// One provider policy document. A write replaces the whole document, as the
/// Cloudflare Access policy update does.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct PolicyDocument {
    include: BTreeSet<String>,
    restrictions: Vec<String>,
}

#[derive(Default)]
struct Policy {
    document: Mutex<PolicyDocument>,
    interrupt: AtomicBool,
}

impl Policy {
    fn with_restrictions(restrictions: &[&str]) -> Self {
        Self {
            document: Mutex::new(PolicyDocument {
                include: BTreeSet::new(),
                restrictions: restrictions
                    .iter()
                    .map(|value| (*value).to_owned())
                    .collect(),
            }),
            interrupt: AtomicBool::new(false),
        }
    }

    fn document(&self) -> PolicyDocument {
        self.document
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

async fn yield_once() {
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
}

impl GrantPolicy for Policy {
    async fn ensure_emails(&self, emails: &[String]) -> Result<(), GrantError> {
        // Read the whole document, then let another writer run. The provider
        // replaces the document, so a stale snapshot loses every other change.
        let mut after = self.document();
        yield_once().await;
        if self.interrupt.swap(false, Ordering::SeqCst) {
            return Err(GrantError::Provider);
        }
        let mut changed = false;
        for email in emails {
            changed |= after.include.insert(email.clone());
        }
        if changed {
            *self
                .document
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = after.clone();
        }
        if self.document() != after {
            return Err(GrantError::Conflict);
        }
        Ok(())
    }
}

fn rounds() -> usize {
    SandboxLimits::default().max_grant_attempts
}

#[valtron_test]
async fn independent_administrators_keep_both_emails_and_every_restriction() {
    let store: Arc<dyn BlobStore> = Arc::new(MemoryDoStorage::new());
    let host = PersonalHostKey::new(
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "owner@example.test",
        "lab",
    )
    .unwrap();
    let policy =
        Policy::with_restrictions(&["require:team-engineering", "exclude:blocked@example.test"]);
    // Two administration copies share the one authoritative grant set, as two
    // clients of the same Durable Object do.
    let first = GrantCoordinator::new(store.clone(), rounds());
    let second = GrantCoordinator::new(store.clone(), rounds());
    let (alice, bob) = futures::join!(
        first.grant(&host, host.owner(), "alice@example.test", &policy),
        second.grant(&host, host.owner(), "bob@example.test", &policy),
    );
    alice.unwrap();
    bob.unwrap();
    let expected_include: BTreeSet<String> = ["alice@example.test", "bob@example.test"]
        .into_iter()
        .map(String::from)
        .collect();
    assert_eq!(
        policy.document(),
        PolicyDocument {
            include: expected_include,
            restrictions: vec![
                "require:team-engineering".into(),
                "exclude:blocked@example.test".into()
            ],
        }
    );
}

#[valtron_test]
async fn an_interrupted_or_repeated_grant_reconciles_the_authoritative_set() {
    let store: Arc<dyn BlobStore> = Arc::new(MemoryDoStorage::new());
    let host = PersonalHostKey::new(
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "owner@example.test",
        "lab",
    )
    .unwrap();
    let policy = Policy::with_restrictions(&["require:team-engineering"]);
    let coordinator = GrantCoordinator::new(store.clone(), rounds());
    assert_eq!(
        coordinator
            .grant(
                &host,
                "not-the-owner@example.test",
                "eve@example.test",
                &policy
            )
            .await,
        Err(GrantError::Forbidden)
    );
    assert!(coordinator
        .grant(&host, host.owner(), "alice@example.test", &policy)
        .await
        .is_ok());
    policy.interrupt.store(true, Ordering::SeqCst);
    assert_eq!(
        coordinator
            .grant(&host, host.owner(), "chris@example.test", &policy)
            .await,
        Err(GrantError::Provider)
    );
    // The durable set holds the interrupted email before the provider call.
    let stored = store
        .get_blob("grants")
        .await
        .unwrap()
        .expect("a grant set");
    let stored: serde_json::Value = serde_json::from_slice(&stored).unwrap();
    assert!(stored["emails"]
        .as_array()
        .unwrap()
        .iter()
        .any(|email| email == "chris@example.test"));
    drop(coordinator);
    // A fresh coordinator, as after a Durable Object restart, applies the
    // complete set.
    let recovered = GrantCoordinator::new(store.clone(), rounds());
    recovered
        .grant(&host, host.owner(), "dana@example.test", &policy)
        .await
        .unwrap();
    recovered
        .grant(&host, host.owner(), "dana@example.test", &policy)
        .await
        .unwrap();
    let document = policy.document();
    let expected_include: BTreeSet<String> = [
        "alice@example.test",
        "chris@example.test",
        "dana@example.test",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    assert_eq!(document.include, expected_include);
    let expected_restrictions: Vec<String> = vec!["require:team-engineering".into()];
    assert_eq!(document.restrictions, expected_restrictions);
}

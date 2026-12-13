use std::sync::{mpsc, Arc, Mutex};

use foundation_context::Ctx;
use foundation_db::{
    AsyncQueryStream, DataValue, QueryStore, RusqliteConfig, RusqliteStore, StorageResult,
};
use futures_lite::future::{block_on, zip};
use tracing_test::traced_test;
use ui_gallery::{
    ports::{
        GalleryRepository, GalleryViewStateStore, PendingScope, SelectionRequest, ServerLoadResult,
    },
    storage::SqlGalleryStore,
    AssetKey, GalleryError, GalleryId, ImageId, LocalCandidate, LocalFingerprint, LocalReference,
    PageRequest, SavedViewState, ServerReference, Theme,
};

pub(super) async fn store() -> SqlGalleryStore {
    let db = RusqliteStore::open(RusqliteConfig::memory(), Ctx::host())
        .await
        .unwrap();
    SqlGalleryStore::new(Arc::new(db)).await.unwrap()
}

pub(super) fn server(id: &str, name: &str, version: &str) -> ServerReference {
    ServerReference {
        id: id.into(),
        name: name.into(),
        version: version.into(),
        location: format!("/images/{id}/{version}"),
    }
}

pub(super) fn local(id: &str, name: &str) -> LocalReference {
    LocalReference {
        file: LocalCandidate {
            id: id.into(),
            name: name.into(),
            token: format!("local/{id}"),
        },
        fingerprint: LocalFingerprint {
            modified_ms: 0,
            size: 1,
            checksum: "test-checksum".into(),
        },
        asset: AssetKey(format!("local:{id}")),
    }
}

struct PausedWriter {
    database: Arc<RusqliteStore>,
    gate: Mutex<Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>>,
}

impl PausedWriter {
    async fn wait(&self) {
        let gate = self.gate.lock().unwrap().take();
        if let Some((reached, release)) = gate {
            reached.send(()).unwrap();
            blocking::unblock(move || release.recv().unwrap()).await;
        }
    }
}

#[async_trait::async_trait]
impl QueryStore for PausedWriter {
    async fn query(&self, sql: &str, params: &[DataValue]) -> StorageResult<AsyncQueryStream> {
        if sql.trim_start().starts_with("INSERT") {
            self.wait().await;
        }
        self.database.query(sql, params).await
    }

    async fn execute(&self, sql: &str, params: &[DataValue]) -> StorageResult<u64> {
        self.wait().await;
        self.database.execute(sql, params).await
    }

    async fn execute_batch(&self, sql: &str) -> StorageResult<()> {
        self.database.execute_batch(sql).await
    }

    async fn execute_batch_statements(
        &self,
        statements: &[(String, Vec<DataValue>)],
    ) -> StorageResult<()> {
        self.wait().await;
        self.database.execute_batch_statements(statements).await
    }

    fn batch_is_transactional(&self) -> bool {
        true
    }
}

#[test]
fn interleaved_local_imports_keep_each_image_reachable() {
    block_on(async {
        let database = Arc::new(
            RusqliteStore::open(RusqliteConfig::memory(), Ctx::host())
                .await
                .unwrap(),
        );
        let (reached, wait_for_first) = mpsc::channel();
        let (release_first, release) = mpsc::channel();
        let first = SqlGalleryStore::new(Arc::new(PausedWriter {
            database: Arc::clone(&database),
            gate: Mutex::new(Some((reached, release))),
        }))
        .await
        .unwrap();
        let second = SqlGalleryStore::new(database).await.unwrap();
        let gallery = GalleryId::from("shared");
        let shared = local("shared", "Shared");
        let first_batch = [local("late", "Late"), shared.clone()];
        let second_batch = [local("early", "Early"), shared.clone()];

        let (first_count, second_count) = zip(first.append_local(&gallery, &first_batch), async {
            blocking::unblock(move || wait_for_first.recv().unwrap()).await;
            let count = second.append_local(&gallery, &second_batch).await;
            release_first.send(()).unwrap();
            count
        })
        .await;
        assert_eq!(first_count.unwrap(), 1);
        assert_eq!(second_count.unwrap(), 2);
        assert_eq!(first.append_local(&gallery, &[shared]).await.unwrap(), 0);

        let mut page = first.page(&gallery, &PageRequest::First, 1).await.unwrap();
        for (expected, store) in [("early", &second), ("shared", &first), ("late", &second)] {
            assert_eq!(page.items[0].id, ImageId::local(expected));
            let Some(cursor) = page.next else {
                assert_eq!(expected, "late");
                return;
            };
            page = store
                .page(&gallery, &PageRequest::After(cursor), 1)
                .await
                .unwrap();
        }
        panic!("The Gallery has an unexpected fourth image");
    });
}

#[test]
#[traced_test]
fn snapshot_keeps_local_order_and_a_ready_replacement() {
    block_on(async {
        let store = store().await;
        let id = GalleryId::from("mountains");
        let coast = server("coast", "Coast", "1");
        let forest = server("forest", "Forest", "1");
        let dunes = local("coast", "Coast");
        let lake = local("lake", "Lake");
        store
            .publish_snapshot(
                &id,
                &store.snapshot_marker(&id).await.unwrap(),
                "tag-one",
                &[coast.clone(), forest.clone()],
            )
            .await
            .unwrap();
        for reference in [&coast, &forest] {
            store
                .finish_image(
                    &id,
                    reference,
                    ServerLoadResult::Ready(AssetKey(reference.id.clone())),
                )
                .await
                .unwrap();
        }
        store
            .append_local(&id, &[dunes.clone(), lake.clone(), dunes])
            .await
            .unwrap();
        let first = store.page(&id, &PageRequest::First, 2).await.unwrap();
        assert_eq!(
            first
                .items
                .into_iter()
                .map(|item| item.id)
                .collect::<Vec<_>>(),
            [ImageId::server("coast"), ImageId::server("forest")]
        );
        let saved_cursor = first.next.unwrap();

        let updated = server("coast", "Coast", "2");
        let applied = store
            .publish_snapshot(
                &id,
                &store.snapshot_marker(&id).await.unwrap(),
                "tag-two",
                &[forest.clone(), updated.clone()],
            )
            .await
            .unwrap();
        assert_eq!(applied.retired, Vec::<AssetKey>::new());
        let displayed = store.page(&id, &PageRequest::First, 2).await.unwrap();
        assert_eq!(displayed.items[1].asset.0, "coast");

        // The version check must reject a delayed result for an old snapshot.
        let stale = store
            .finish_image(&id, &coast, ServerLoadResult::Exhausted)
            .await
            .unwrap();
        assert!(!stale.applied);
        let new_asset = AssetKey("coast:2".into());
        let ready = store
            .finish_image(&id, &updated, ServerLoadResult::Ready(new_asset.clone()))
            .await
            .unwrap();
        assert_eq!(ready.retired, Some(AssetKey("coast".into())));

        // The original tail identity now comes first. The cursor follows it.
        let after = store
            .page(&id, &PageRequest::After(saved_cursor), 2)
            .await
            .unwrap();
        let earlier = store
            .page(&id, &PageRequest::Before(after.previous.unwrap()), 2)
            .await
            .unwrap();
        assert_eq!(earlier.items[0].id, ImageId::server("forest"));
        assert_eq!(after.items[0].asset, new_asset);
        assert_eq!(after.items[1].id, ImageId::local("coast"));
        let later = store
            .page(&id, &PageRequest::After(after.next.unwrap()), 2)
            .await
            .unwrap();
        assert_eq!(later.items[0].id, ImageId::local("lake"));
        let current = store.snapshot_marker(&id).await.unwrap();
        assert_eq!(current.validator.as_deref(), Some("tag-two"));

        let duplicate = store
            .publish_snapshot(&id, &current, "invalid", &[updated.clone(), updated])
            .await;
        assert!(matches!(duplicate, Err(GalleryError::InvalidSnapshot(_))));
        assert_eq!(store.snapshot_marker(&id).await.unwrap(), current);
    });
}

#[test]
#[traced_test]
fn restored_identity_then_position_then_first_and_theme_are_per_gallery() {
    block_on(async {
        let store = store().await;
        let gallery = GalleryId::from("beach");
        let other = GalleryId::from("forest");
        let files = [local("dunes", "Dunes"), local("lake", "Lake")];
        store.append_local(&gallery, &files).await.unwrap();
        let saved = SavedViewState {
            selected: Some(ImageId::local("lake")),
            position: Some(0),
            theme: Theme::Dark,
        };
        store.save(&gallery, &saved).await.unwrap();
        assert_eq!(store.load(&other).await.unwrap(), None);
        assert_eq!(store.load(&gallery).await.unwrap().unwrap(), saved);
        let anchor = store
            .anchor(&gallery, &SelectionRequest::Restore(saved.clone()), 2)
            .await
            .unwrap();
        assert_eq!(anchor.selected.unwrap().1, 1);

        // At reopen the former identity is unavailable. Its previous position still exists.
        let missing = SavedViewState {
            selected: Some(ImageId::local("missing")),
            position: Some(1),
            ..saved.clone()
        };
        let anchor = store
            .anchor(&gallery, &SelectionRequest::Restore(missing.clone()), 2)
            .await
            .unwrap();
        assert_eq!(anchor.selected.unwrap().0.id, ImageId::local("lake"));
        let too_far = SavedViewState {
            position: Some(10),
            ..missing
        };
        let anchor = store
            .anchor(&gallery, &SelectionRequest::Restore(too_far), 2)
            .await
            .unwrap();
        assert_eq!(anchor.selected.unwrap().0.id, ImageId::local("dunes"));
        assert_eq!(anchor.available_count, 2);
    });
}

#[test]
#[traced_test]
fn exhausted_version_is_hidden_until_next_launch() {
    block_on(async {
        let store = store().await;
        let id = GalleryId::from("beach");
        let image = server("coast", "Coast", "1");
        store
            .publish_snapshot(
                &id,
                &store.snapshot_marker(&id).await.unwrap(),
                "tag",
                std::slice::from_ref(&image),
            )
            .await
            .unwrap();
        store
            .finish_image(&id, &image, ServerLoadResult::Exhausted)
            .await
            .unwrap();
        store
            .publish_snapshot(
                &id,
                &store.snapshot_marker(&id).await.unwrap(),
                "same-version",
                std::slice::from_ref(&image),
            )
            .await
            .unwrap();
        let page = store.page(&id, &PageRequest::First, 2).await.unwrap();
        assert_eq!(page.items, Vec::<ui_gallery::GalleryItem>::new());
        assert!(store
            .pending_images(&id, &PendingScope::First, 2)
            .await
            .unwrap()
            .is_empty());
        store.reopen_failures(&id).await.unwrap();
        let pending = store
            .pending_images(&id, &PendingScope::First, 2)
            .await
            .unwrap();
        assert_eq!(pending[0].reference, image);
    });
}

#[test]
#[traced_test]
fn store_rejects_a_provider_without_atomic_batches() {
    block_on(async {
        let provider = Arc::new(foundation_db::MemoryStorage::new());
        assert!(matches!(
            SqlGalleryStore::new(provider).await,
            Err(GalleryError::NonTransactionalStore)
        ));
    });
}

#[test]
#[traced_test]
fn late_snapshot_cannot_replace_a_newer_generation_with_the_same_validator() {
    block_on(async {
        let store = store().await;
        let gallery = GalleryId::from("beach");
        let coast = server("coast", "Coast", "1");
        let forest = server("forest", "Forest", "1");

        let empty = store.snapshot_marker(&gallery).await.unwrap();
        store
            .publish_snapshot(&gallery, &empty, "coast", std::slice::from_ref(&coast))
            .await
            .unwrap();
        let stale = store.snapshot_marker(&gallery).await.unwrap();

        store
            .append_local(&gallery, &[local("dunes", "Dunes")])
            .await
            .unwrap();
        store
            .publish_snapshot(&gallery, &stale, "forest", &[forest])
            .await
            .unwrap();
        let middle = store.snapshot_marker(&gallery).await.unwrap();
        store
            .publish_snapshot(&gallery, &middle, "coast", std::slice::from_ref(&coast))
            .await
            .unwrap();
        let current = store.snapshot_marker(&gallery).await.unwrap();
        assert_eq!(stale.validator, current.validator);

        let late = store
            .publish_snapshot(&gallery, &stale, "older-response", &[])
            .await;
        assert_eq!(late.unwrap_err(), GalleryError::StaleSnapshot);
        assert_eq!(store.snapshot_marker(&gallery).await.unwrap(), current);

        let pending = store
            .pending_images(&gallery, &PendingScope::First, 2)
            .await
            .unwrap();
        assert_eq!(pending[0].reference, coast);
        let available = store.page(&gallery, &PageRequest::First, 2).await.unwrap();
        assert_eq!(available.items[0].id, ImageId::local("dunes"));
    });
}

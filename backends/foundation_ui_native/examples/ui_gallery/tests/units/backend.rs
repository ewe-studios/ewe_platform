use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::{Arc, Mutex},
};

use foundation_context::{Ctx, Duration};
use futures_lite::future::block_on;
use futures_util::{stream, StreamExt};
use tracing_test::traced_test;
use ui_gallery::{
    ports::{
        GalleryEnv, GalleryObserver, GalleryRepository, GalleryStream, GalleryTask, GalleryTasks,
        GalleryViewStateStore, ImageBody, LocalImageSource, LocalRead, ServerImageCache,
        ServerSnapshotSource, SnapshotResponse,
    },
    AssetKey, Direction, GalleryBackendService, GalleryConfig, GalleryError, GalleryId,
    GalleryViewService, GalleryViewState, ImageId, LocalCandidate, LocalFingerprint, PageRequest,
    RefreshTrigger, SavedViewState, ServerReference, SyncStatus, Theme,
};

use super::storage::{local, server, store};

#[derive(Default)]
struct Host {
    snapshots: Mutex<VecDeque<SnapshotResponse>>,
    tags: Mutex<Vec<Option<String>>>,
    image_requests: Mutex<Vec<String>>,
    unavailable_images: Mutex<HashSet<String>>,
    local_availability: Mutex<HashMap<String, bool>>,
    observations: Mutex<Vec<GalleryViewState>>,
    jobs: Mutex<VecDeque<GalleryTask>>,
}

#[async_trait::async_trait]
impl ServerSnapshotSource for Host {
    async fn snapshot(
        &self,
        _: &GalleryId,
        validator: Option<&str>,
    ) -> Result<SnapshotResponse, GalleryError> {
        self.tags.lock().unwrap().push(validator.map(str::to_owned));
        self.snapshots
            .lock()
            .unwrap()
            .pop_front()
            .ok_or_else(|| GalleryError::Source("The test server is unavailable".into()))
    }

    async fn image(
        &self,
        _: &GalleryId,
        reference: &ServerReference,
    ) -> Result<ImageBody, GalleryError> {
        self.image_requests
            .lock()
            .unwrap()
            .push(reference.id.clone());
        if self
            .unavailable_images
            .lock()
            .unwrap()
            .contains(&reference.id)
        {
            return Err(GalleryError::Source(
                "The Server image is unavailable".into(),
            ));
        }
        Ok(ImageBody {
            media_type: "image/png".into(),
            chunks: Box::pin(stream::iter([Ok(vec![1, 2]), Ok(vec![3, 4])])),
        })
    }
}

#[async_trait::async_trait]
impl ServerImageCache for Host {
    async fn publish(
        &self,
        _: &GalleryId,
        reference: &ServerReference,
        mut body: ImageBody,
        maximum_bytes: u64,
    ) -> Result<AssetKey, GalleryError> {
        assert_eq!(body.media_type, "image/png");
        let mut bytes = 0;
        while let Some(chunk) = body.chunks.next().await {
            bytes += chunk?.len();
        }
        assert!(bytes as u64 <= maximum_bytes);
        Ok(AssetKey(format!("{}:{}", reference.id, reference.version)))
    }

    async fn remove(&self, _: &GalleryId, _: &AssetKey) -> Result<(), GalleryError> {
        Ok(())
    }
}

#[async_trait::async_trait]
impl LocalImageSource for Host {
    async fn pick_images(
        &self,
        _: &GalleryId,
    ) -> Result<Option<GalleryStream<LocalCandidate>>, GalleryError> {
        panic!("The Server-only test must not open a file picker");
    }

    async fn pick_folder(
        &self,
        _: &GalleryId,
        _: u32,
    ) -> Result<Option<GalleryStream<LocalCandidate>>, GalleryError> {
        panic!("The Server-only test must not open a folder picker");
    }

    async fn inspect(
        &self,
        _: &GalleryId,
        candidate: &LocalCandidate,
        _: Option<&LocalFingerprint>,
    ) -> Result<LocalRead, GalleryError> {
        match self.local_availability.lock().unwrap().get(&candidate.id) {
            Some(true) => Ok(LocalRead::Unchanged),
            Some(false) => Ok(LocalRead::Unavailable),
            None => panic!("The host did not register this private file"),
        }
    }
}

impl GalleryObserver for Host {
    fn changed(&self, _: &GalleryId, state: &GalleryViewState) {
        self.observations.lock().unwrap().push(state.clone());
    }
}

impl GalleryTasks for Host {
    fn spawn(&self, task: GalleryTask) {
        self.jobs.lock().unwrap().push_back(task);
    }
}

#[test]
#[traced_test]
fn refresh_reads_only_a_bounded_page_and_rejects_an_incomplete_snapshot() {
    block_on(async {
        let db = Arc::new(store().await);
        let host = Arc::new(Host::default());
        let gallery = GalleryId::from("seaside");
        let ctx = Ctx::host();
        ctx.store(GalleryEnv {
            repository: db.clone(),
            views: db.clone(),
            server: host.clone(),
            cache: host.clone(),
            local: host.clone(),
            observer: host.clone(),
            tasks: host.clone(),
        });
        let config = GalleryConfig::default()
            .with_page_size(2)
            .with_retries(Duration::ZERO, 2, 2);
        let service = GalleryBackendService::new(ctx, config).unwrap();
        let images = [
            server("c", "Coast", "1"),
            server("d", "Dunes", "1"),
            server("l", "Lake", "1"),
            server("f", "Forest", "1"),
            server("s", "Sand", "1"),
        ];
        host.snapshots.lock().unwrap().extend([
            SnapshotResponse::Changed {
                validator: "first".into(),
                references: Box::pin(stream::iter(images.into_iter().map(Ok))),
            },
            SnapshotResponse::Unchanged,
            SnapshotResponse::Changed {
                validator: "interrupted".into(),
                references: Box::pin(stream::iter([
                    Ok(server("x", "Rock", "1")),
                    Err(GalleryError::Source("The snapshot ended early".into())),
                ])),
            },
        ]);

        let refreshed = service
            .refresh_server(gallery.clone(), RefreshTrigger::Open)
            .await
            .unwrap();
        assert_eq!(refreshed.added, 5);
        assert_eq!(*host.image_requests.lock().unwrap(), ["c", "d"]);
        let first = service
            .page(gallery.clone(), PageRequest::First)
            .await
            .unwrap();
        let second = service
            .page(gallery.clone(), PageRequest::After(first.next.unwrap()))
            .await
            .unwrap();
        assert_eq!(second.items[0].id, ImageId::server("l"));
        assert_eq!(*host.image_requests.lock().unwrap(), ["c", "d", "l", "f"]);

        let unchanged = service
            .refresh_server(gallery.clone(), RefreshTrigger::Manual)
            .await
            .unwrap();
        assert!(!unchanged.changed);
        assert_eq!(*host.image_requests.lock().unwrap(), ["c", "d", "l", "f"]);
        let failed = service
            .refresh_server(gallery.clone(), RefreshTrigger::Scheduled)
            .await;
        assert!(matches!(failed, Err(GalleryError::Source(_))));
        assert_eq!(
            db.snapshot_marker(&gallery)
                .await
                .unwrap()
                .validator
                .as_deref(),
            Some("first")
        );
        assert_eq!(
            *host.tags.lock().unwrap(),
            [None, Some("first".into()), Some("first".into())]
        );
    });
}

#[test]
#[traced_test]
fn view_commits_direction_theme_and_snapshot_retry_status() {
    block_on(async {
        let db = Arc::new(store().await);
        let host = Arc::new(Host::default());
        let gallery = GalleryId::from("seaside");
        let ctx = Ctx::host();
        ctx.store(GalleryEnv {
            repository: db.clone(),
            views: db.clone(),
            server: host.clone(),
            cache: host.clone(),
            local: host.clone(),
            observer: host.clone(),
            tasks: host.clone(),
        });
        let images = [server("c", "Coast", "1"), server("d", "Dunes", "1")];
        db.publish_snapshot(
            &gallery,
            &db.snapshot_marker(&gallery).await.unwrap(),
            "saved",
            &images,
        )
        .await
        .unwrap();
        for image in images {
            let asset = AssetKey(image.id.clone());
            db.finish_image(
                &gallery,
                &image,
                ui_gallery::ports::ServerLoadResult::Ready(asset),
            )
            .await
            .unwrap();
        }
        host.snapshots.lock().unwrap().extend([
            SnapshotResponse::Unchanged,
            SnapshotResponse::Changed {
                validator: "interrupted".into(),
                references: Box::pin(stream::iter([Err(GalleryError::Source(
                    "The server dropped the request".into(),
                ))])),
            },
            SnapshotResponse::Unchanged,
        ]);
        let config = GalleryConfig::default().with_retries(Duration::ZERO, 2, 2);
        let view = GalleryViewService::new(ctx, config).unwrap();
        let opened = view.open(gallery.clone()).await.unwrap();
        assert_eq!(opened.sync, SyncStatus::Syncing);
        assert_eq!(opened.selection.unwrap().id, ImageId::server("c"));
        assert!(!opened.can_go_back);
        assert!(opened.can_go_forward);

        let first_check = {
            let mut jobs = host.jobs.lock().unwrap();
            drop(jobs.pop_front().unwrap()); // No scheduled clock advances in this case.
            jobs.pop_front().unwrap()
        };
        first_check.await;
        view.select_image(gallery.clone(), ImageId::server("d"))
            .await
            .unwrap();
        let advanced = host.observations.lock().unwrap().last().unwrap().clone();
        assert_eq!(advanced.selection.unwrap().id, ImageId::server("d"));
        assert_eq!(advanced.transition, Some(Direction::Next));
        assert!(!advanced.can_go_forward);

        view.select_image(gallery.clone(), ImageId::server("c"))
            .await
            .unwrap();
        let returned = host.observations.lock().unwrap().last().unwrap().clone();
        assert_eq!(returned.transition, Some(Direction::Previous));
        let updates = host.observations.lock().unwrap().len();
        view.select_image(gallery.clone(), ImageId::server("c"))
            .await
            .unwrap();
        assert_eq!(host.observations.lock().unwrap().len(), updates);
        view.set_theme(gallery.clone(), Theme::Dark).await.unwrap();

        view.refresh(gallery.clone()).await.unwrap();
        let refresh = host.jobs.lock().unwrap().pop_front().unwrap();
        refresh.await;
        let ready = view.state(gallery.clone()).await.unwrap();
        assert_eq!(ready.sync, SyncStatus::Synced);
        assert_eq!(ready.theme, Theme::Dark);
        assert_eq!(ready.selection.unwrap().id, ImageId::server("c"));
        assert!(ready.message.is_none());
        assert!(host.observations.lock().unwrap().iter().any(|state| {
            state.sync == SyncStatus::Offline
                && state.message.as_ref().is_some_and(|message| {
                    message.text == "unable to sync with server, retry later"
                })
        }));
        view.close(gallery).await;
        host.jobs.lock().unwrap().clear();
    });
}

#[test]
#[traced_test]
fn service_returns_typed_errors_for_missing_environment_and_clock() {
    block_on(async {
        assert!(matches!(
            GalleryBackendService::new(Ctx::host(), GalleryConfig::default()),
            Err(GalleryError::MissingEnvironment)
        ));
        let ctx = Ctx::incomplete_for_test(
            Arc::new(foundation_context::MonotonicClock::new()),
            foundation_context::MinimumElement::Clock,
        );
        let db = Arc::new(store().await);
        let host = Arc::new(Host::default());
        ctx.store(GalleryEnv {
            repository: db.clone(),
            views: db,
            server: host.clone(),
            cache: host.clone(),
            local: host.clone(),
            observer: host.clone(),
            tasks: host,
        });
        assert!(matches!(
            GalleryViewService::new(ctx, GalleryConfig::default()),
            Err(GalleryError::MissingClock)
        ));
    });
}

// WHY: A failed first range must not leave the gallery empty when a later image is available.
// WHAT: The initial refresh advances past an exhausted range and stops at a ready image.
#[test]
#[traced_test]
fn first_refresh_advances_past_an_exhausted_range() {
    block_on(async {
        let database = Arc::new(store().await);
        let host = Arc::new(Host::default());
        let gallery = GalleryId::from("seaside");
        let context = Ctx::host();
        context.store(GalleryEnv {
            repository: database.clone(),
            views: database.clone(),
            server: host.clone(),
            cache: host.clone(),
            local: host.clone(),
            observer: host.clone(),
            tasks: host.clone(),
        });
        let configuration =
            GalleryConfig::default()
                .with_page_size(1)
                .with_retries(Duration::ZERO, 1, 2);
        let service = GalleryBackendService::new(context, configuration).unwrap();
        host.unavailable_images
            .lock()
            .unwrap()
            .insert("coast".into());
        let images = [
            server("coast", "Coast", "1"),
            server("forest", "Forest", "1"),
            server("dunes", "Dunes", "1"),
        ];
        host.snapshots
            .lock()
            .unwrap()
            .push_back(SnapshotResponse::Changed {
                validator: "first".into(),
                references: Box::pin(stream::iter(images.into_iter().map(Ok))),
            });

        service
            .refresh_server(gallery.clone(), RefreshTrigger::Open)
            .await
            .unwrap();
        let page = database
            .page(&gallery, &PageRequest::First, 1)
            .await
            .unwrap();
        assert_eq!(
            page.items.first().map(|item| &item.id),
            Some(&ImageId::server("forest"))
        );
        assert_eq!(
            *host.image_requests.lock().unwrap(),
            ["coast", "coast", "forest"]
        );
    });
}

struct LocalGallery {
    database: Arc<ui_gallery::storage::SqlGalleryStore>,
    host: Arc<Host>,
    gallery: GalleryId,
    view: GalleryViewService,
    dunes_asset: AssetKey,
}

async fn local_gallery(config: GalleryConfig) -> LocalGallery {
    let database = Arc::new(store().await);
    let host = Arc::new(Host::default());
    let gallery = GalleryId::from("seaside");
    let files = [
        local("coast", "Coast"),
        local("dunes", "Dunes"),
        local("forest", "Forest"),
    ];
    host.local_availability.lock().unwrap().extend(
        files
            .iter()
            .map(|reference| (reference.file.id.clone(), true)),
    );
    database.append_local(&gallery, &files).await.unwrap();
    let dunes = ImageId::local("dunes");
    database
        .save(
            &gallery,
            &SavedViewState {
                selected: Some(dunes),
                position: Some(1),
                theme: Theme::Dark,
            },
        )
        .await
        .unwrap();
    let ctx = Ctx::host();
    ctx.store(GalleryEnv {
        repository: database.clone(),
        views: database.clone(),
        server: host.clone(),
        cache: host.clone(),
        local: host.clone(),
        observer: host.clone(),
        tasks: host.clone(),
    });

    let view = GalleryViewService::new(ctx, config).unwrap();
    LocalGallery {
        database,
        host,
        gallery,
        view,
        dunes_asset: files[1].asset.clone(),
    }
}

// WHY: An earlier selection can move the last clicked image outside the thumbnail window.
// WHAT: The saved identity still selects that image after the window changes.
#[test]
#[traced_test]
fn selection_uses_the_last_identity_outside_the_new_window() {
    block_on(async {
        let LocalGallery {
            host,
            gallery,
            view,
            ..
        } = local_gallery(
            GalleryConfig::default()
                .with_page_size(2)
                .with_validation_radius(1),
        )
        .await;
        let first = ImageId::local("coast");
        let last = ImageId::local("forest");
        let initial = view.open(gallery.clone()).await.unwrap();
        for id in [&first, &last] {
            assert!(initial.visible.items.iter().any(|item| &item.id == id));
        }
        let shifted = view.select_image(gallery.clone(), first).await.unwrap();
        assert!(!shifted.visible.items.iter().any(|item| item.id == last));
        let selected = view
            .select_image(gallery.clone(), last.clone())
            .await
            .unwrap();
        assert_eq!(selected.selection.unwrap().id, last);
        assert_eq!(selected.position, Some(2));
        view.close(gallery).await;
        host.jobs.lock().unwrap().clear();
    });
}

// WHY: File access can fail after near-window validation and before the host draws an image.
// WHAT: A matching report hides the missing file and restores the image at its saved position.
#[test]
#[traced_test]
fn unavailable_local_report_restores_selection_only_for_the_current_asset() {
    block_on(async {
        let LocalGallery {
            database,
            host,
            gallery,
            view,
            dunes_asset,
        } = local_gallery(GalleryConfig::default()).await;
        let dunes = ImageId::local("dunes");
        let initial = view.open(gallery.clone()).await.unwrap();
        assert_eq!(initial.selection.unwrap().id, dunes);
        host.local_availability
            .lock()
            .unwrap()
            .insert("dunes".into(), false);
        view.report_unavailable_local(
            gallery.clone(),
            dunes.clone(),
            AssetKey("old-resource".into()),
        )
        .await
        .unwrap();
        assert_eq!(
            view.state(gallery.clone())
                .await
                .unwrap()
                .selection
                .unwrap()
                .id,
            dunes
        );

        view.report_unavailable_local(gallery.clone(), dunes.clone(), dunes_asset)
            .await
            .unwrap();
        let updated = view.state(gallery.clone()).await.unwrap();
        assert_eq!(updated.selection.unwrap().id, ImageId::local("forest"));
        assert_eq!(updated.position, Some(1));
        assert_eq!(updated.theme, Theme::Dark);
        assert_eq!(
            updated
                .visible
                .items
                .into_iter()
                .map(|item| item.id)
                .collect::<Vec<_>>(),
            [ImageId::local("coast"), ImageId::local("forest")]
        );
        assert_eq!(
            database.local_reference(&gallery, &dunes).await.unwrap(),
            None
        );
        // A queued click can refer to an image removed before the next window opens.
        let after_click = view.select_image(gallery.clone(), dunes).await.unwrap();
        assert_eq!(after_click.selection.unwrap().id, ImageId::local("forest"));
        assert_eq!(after_click.position, Some(1));
        view.close(gallery).await;
        host.jobs.lock().unwrap().clear();
    });
}

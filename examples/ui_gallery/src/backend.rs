//! Reconcile Server snapshots and manage ordered private references.

use std::{
    collections::{HashMap, HashSet},
    future::Future,
    sync::{Arc, Mutex, Weak},
};

use foundation_context::{env::Timer, Clock, Ctx, Duration};
use futures_util::{
    future::{ready, select, Either},
    lock::Mutex as AsyncMutex,
    stream, StreamExt,
};

use crate::{
    ports::{GalleryEnv, ImageBody, PendingScope, ServerLoadResult, SnapshotResponse},
    AppendOutcome, AssetKey, GalleryConfig, GalleryError, GalleryId, GalleryModel, GalleryPage,
    ImageId, LocalBatch, PageRequest, RefreshOutcome, RefreshTrigger, ServerReference,
};

/// The collection application service used by each Gallery host.
#[derive(Clone)]
pub struct GalleryBackendService {
    pub(crate) ctx: Ctx,
    pub(crate) config: GalleryConfig,
    pub(crate) env: Arc<GalleryEnv>,
    clock: Arc<dyn Clock>,
    timer: Arc<dyn Timer>,
    refresh_locks: Arc<Mutex<HashMap<GalleryId, Weak<AsyncMutex<()>>>>>,
}

impl GalleryBackendService {
    /// Build the service from dependencies installed by the host.
    ///
    /// # Errors
    /// Return a typed error when the dependencies or configuration are invalid.
    pub fn new(ctx: Ctx, config: GalleryConfig) -> Result<Self, GalleryError> {
        config.validate()?;
        let env = ctx
            .get::<GalleryEnv>()
            .ok_or(GalleryError::MissingEnvironment)?;
        let clock = ctx.try_clock().ok_or(GalleryError::MissingClock)?;
        let timer = ctx.try_timer().map_err(|_| GalleryError::MissingTimer)?;
        Ok(Self {
            ctx,
            config,
            env,
            clock,
            timer,
            refresh_locks: Arc::default(),
        })
    }

    /// Read one page in Server order followed by Local order.
    ///
    /// # Errors
    /// Return a repository error or an error for an unavailable cursor.
    pub async fn page(
        &self,
        gallery: GalleryId,
        request: PageRequest,
    ) -> Result<GalleryPage, GalleryError> {
        let scope = match &request {
            PageRequest::First => PendingScope::First,
            PageRequest::Before(cursor) if cursor.gallery == gallery => {
                PendingScope::Before(cursor.id.clone())
            }
            PageRequest::After(cursor) if cursor.gallery == gallery => {
                PendingScope::After(cursor.id.clone())
            }
            _ => return Err(GalleryError::StaleCursor),
        };
        self.prepare_images(&gallery, &scope).await?;
        self.env
            .repository
            .page(&gallery, &request, self.config.page_size)
            .await
    }

    /// Append a private batch after existing Local entries.
    ///
    /// # Errors
    /// Return the repository error when the batch cannot be applied.
    pub async fn append_local(
        &self,
        gallery: GalleryId,
        batch: LocalBatch,
    ) -> Result<AppendOutcome, GalleryError> {
        let added = self.env.repository.append_local(&gallery, &batch).await?;
        Ok(AppendOutcome { added })
    }

    /// Check the Server snapshot and reconcile its image versions.
    ///
    /// # Errors
    /// Return a snapshot, source, or model storage error. An exhausted image
    /// attempt is recorded in the model and does not stop other image loads.
    pub async fn refresh_server(
        &self,
        gallery: GalleryId,
        trigger: RefreshTrigger,
    ) -> Result<RefreshOutcome, GalleryError> {
        self.refresh_and_publish(&gallery, trigger, None, || ready(Ok(())))
            .await
    }

    pub(crate) async fn refresh_and_publish<Notify, NotifyFuture>(
        &self,
        gallery: &GalleryId,
        trigger: RefreshTrigger,
        selection: Option<ImageId>,
        mut notify: Notify,
    ) -> Result<RefreshOutcome, GalleryError>
    where
        Notify: FnMut() -> NotifyFuture,
        NotifyFuture: Future<Output = Result<(), GalleryError>>,
    {
        let gate = self.refresh_gate(gallery);
        let _active = gate.lock().await;
        if trigger == RefreshTrigger::Open {
            self.env.repository.reopen_failures(gallery).await?;
        }
        let added = self.refresh_snapshot(gallery, &mut notify).await?;
        let scope = selection.map_or(PendingScope::First, PendingScope::Around);
        self.load_pending(gallery, &scope, &mut notify).await?;
        Ok(RefreshOutcome {
            changed: added.is_some(),
            added: added.unwrap_or_default(),
        })
    }

    pub(crate) async fn prepare_images(
        &self,
        gallery: &GalleryId,
        scope: &PendingScope,
    ) -> Result<(), GalleryError> {
        if self
            .env
            .repository
            .pending_images(gallery, scope, self.config.page_size)
            .await?
            .is_empty()
        {
            return Ok(());
        }
        let gate = self.refresh_gate(gallery);
        let _active = gate.lock().await;
        self.load_pending(gallery, scope, &mut || ready(Ok(())))
            .await
    }

    async fn load_pending<Notify, NotifyFuture>(
        &self,
        gallery: &GalleryId,
        scope: &PendingScope,
        notify: &mut Notify,
    ) -> Result<(), GalleryError>
    where
        Notify: FnMut() -> NotifyFuture,
        NotifyFuture: Future<Output = Result<(), GalleryError>>,
    {
        let repository = &self.env.repository;
        let mut scope = scope;
        loop {
            let pending = repository
                .pending_images(gallery, scope, self.config.page_size)
                .await?;
            let mut committed = false;
            for image in pending {
                let ready = self.load_image(gallery, &image.reference).await;
                let result = match &ready {
                    Some(asset) => ServerLoadResult::Ready(asset.clone()),
                    None => ServerLoadResult::Exhausted,
                };
                let commit = match self
                    .env
                    .repository
                    .finish_image(gallery, &image.reference, result)
                    .await
                {
                    Ok(commit) => commit,
                    Err(error) => {
                        if let Some(asset) = ready {
                            self.remove_copy(gallery, &asset).await;
                        }
                        return Err(error);
                    }
                };
                if commit.applied {
                    committed = true;
                    notify().await?;
                    if let Some(asset) = commit.retired {
                        self.remove_copy(gallery, &asset).await;
                    }
                } else if let Some(asset) = ready {
                    self.remove_copy(gallery, &asset).await;
                }
            }

            if matches!(scope, PendingScope::First) && !committed
                || !repository
                    .page(gallery, &PageRequest::First, 1)
                    .await?
                    .items
                    .is_empty()
            {
                return Ok(());
            }
            // A gallery with no ready image cannot give the user a cursor.
            scope = &PendingScope::First;
        }
    }

    fn refresh_gate(&self, gallery: &GalleryId) -> Arc<AsyncMutex<()>> {
        let mut gates = self
            .refresh_locks
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        gates.retain(|_, gate| gate.strong_count() != 0);
        if let Some(gate) = gates.get(gallery).and_then(Weak::upgrade) {
            return gate;
        }
        let gate = Arc::new(AsyncMutex::new(()));
        gates.insert(gallery.clone(), Arc::downgrade(&gate));
        gate
    }

    async fn refresh_snapshot<Notify, NotifyFuture>(
        &self,
        gallery: &GalleryId,
        notify: &mut Notify,
    ) -> Result<Option<usize>, GalleryError>
    where
        Notify: FnMut() -> NotifyFuture,
        NotifyFuture: Future<Output = Result<(), GalleryError>>,
    {
        let marker = self.env.repository.snapshot_marker(gallery).await?;
        let validator = marker.validator.as_deref();
        let changed = self
            .within_request(async {
                let response = self.env.server.snapshot(gallery, validator).await?;
                let SnapshotResponse::Changed {
                    validator,
                    mut references,
                } = response
                else {
                    if validator.is_none() {
                        return Err(GalleryError::InvalidSnapshot(
                            "No snapshot matches the validator",
                        ));
                    }
                    return Ok(None);
                };
                if validator.trim().is_empty() {
                    return Err(GalleryError::InvalidSnapshot("The validator is empty"));
                }
                let mut bytes = validator.len();
                if bytes > self.config.max_snapshot_bytes {
                    return Err(GalleryError::Limit("Server snapshot bytes"));
                }
                let mut unique = HashSet::new();
                let mut staged = Vec::new();
                while let Some(reference) = references.next().await {
                    let reference = reference?;
                    GalleryModel::validate_reference(
                        &reference,
                        &mut unique,
                        &mut bytes,
                        &self.config,
                    )?;
                    staged.push(reference);
                }
                Ok(Some((validator, staged)))
            })
            .await?;

        let Some((validator, staged)) = changed else {
            return Ok(None);
        };
        let committed = self
            .env
            .repository
            .publish_snapshot(gallery, &marker, &validator, &staged)
            .await?;
        notify().await?;
        for asset in committed.retired {
            self.remove_copy(gallery, &asset).await;
        }
        Ok(Some(committed.added))
    }

    async fn load_image(
        &self,
        gallery: &GalleryId,
        reference: &ServerReference,
    ) -> Option<AssetKey> {
        for attempt in 1..=self.config.image_attempts {
            let loaded = self
                .within_request(async {
                    let response = self.env.server.image(gallery, reference).await?;
                    let limit = self.config.max_image_bytes;
                    let body = limit_image(response, limit);
                    self.env
                        .cache
                        .publish(gallery, reference, body, limit)
                        .await
                })
                .await;
            match loaded {
                Ok(asset) => return Some(asset),
                Err(error) => tracing::warn!(%error, attempt, "Server image load failed"),
            }
            if attempt < self.config.image_attempts {
                self.wait(self.config.retry_delay).await;
            }
        }
        None
    }

    async fn remove_copy(&self, gallery: &GalleryId, asset: &AssetKey) {
        if let Err(error) = self.env.cache.remove(gallery, asset).await {
            tracing::warn!(%error, "Unable to remove a retired Server copy");
        }
    }

    pub(crate) async fn wait(&self, interval: Duration) {
        let now = self.clock.now();
        let deadline = now.checked_add(interval).unwrap_or(now);
        self.timer.sleep_until(self.ctx.clone(), deadline).await;
    }

    async fn within_request<T>(
        &self,
        operation: impl Future<Output = Result<T, GalleryError>>,
    ) -> Result<T, GalleryError> {
        match select(
            Box::pin(operation),
            Box::pin(self.wait(self.config.request_timeout)),
        )
        .await
        {
            Either::Left((result, _)) => result,
            Either::Right(_) => Err(GalleryError::Timeout),
        }
    }
}

fn limit_image(body: ImageBody, limit: u64) -> ImageBody {
    let chunks = stream::try_unfold((body.chunks, limit), |(mut chunks, remaining)| async move {
        let Some(chunk) = chunks.next().await.transpose()? else {
            return Ok(None);
        };
        let length = u64::try_from(chunk.len()).map_err(|_| GalleryError::Limit("Image bytes"))?;
        let remaining = remaining
            .checked_sub(length)
            .ok_or(GalleryError::Limit("Image bytes"))?;
        Ok(Some((chunk, (chunks, remaining))))
    });
    ImageBody {
        media_type: body.media_type,
        chunks: Box::pin(chunks),
    }
}

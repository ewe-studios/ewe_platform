//! Schedule snapshot refresh, publish status, and retry interrupted checks.

use std::sync::Arc;

use futures_util::future::{AbortHandle, AbortRegistration, Abortable};

use super::{GalleryViewService, Session, SessionState};
use crate::{
    ports::SelectionRequest, GalleryError, GalleryId, RefreshOutcome, RefreshTrigger, SyncStatus,
};

const SYNC_FAILURE: &str = "unable to sync with server, retry later";
const NEW_IMAGES: &str = "New Server images are available";

impl GalleryViewService {
    pub(super) fn schedule_checks(
        &self,
        gallery: GalleryId,
        session: Arc<Session>,
        registration: AbortRegistration,
    ) {
        let service = self.clone();
        self.backend.env.tasks.spawn(Box::pin(async move {
            let schedule = async {
                loop {
                    service
                        .backend
                        .wait(service.backend.config.refresh_interval)
                        .await;
                    if session.is_closed() {
                        return;
                    }
                    if let Err(error) = service.trigger(&gallery, RefreshTrigger::Scheduled).await {
                        tracing::warn!(%error, "Unable to start a scheduled Gallery refresh");
                        return;
                    }
                }
            };
            let _cancelled = Abortable::new(schedule, registration).await;
        }));
    }

    pub(super) async fn trigger(
        &self,
        gallery: &GalleryId,
        trigger: RefreshTrigger,
    ) -> Result<(), GalleryError> {
        let session = self.session(gallery)?;
        let mut state = session.state.lock().await;
        self.begin_refresh(gallery, &session, &mut state, trigger);
        Ok(())
    }

    pub(super) fn begin_refresh(
        &self,
        gallery: &GalleryId,
        session: &Arc<Session>,
        state: &mut SessionState,
        trigger: RefreshTrigger,
    ) {
        if state.refreshing || session.is_closed() {
            return;
        }
        if let Some(retry) = state.retry.take() {
            retry.abort();
        }
        state.refreshing = true;
        state.refresh_generation = state.refresh_generation.wrapping_add(1);
        let generation = state.refresh_generation;
        state.view.sync = SyncStatus::Syncing;
        self.publish(gallery, state);

        let service = self.clone();
        let gallery = gallery.clone();
        let session = Arc::clone(session);
        self.backend.env.tasks.spawn(Box::pin(async move {
            service
                .run_refresh(gallery, session, trigger, generation)
                .await;
        }));
    }

    async fn run_refresh(
        &self,
        gallery: GalleryId,
        session: Arc<Session>,
        mut trigger: RefreshTrigger,
        generation: u64,
    ) {
        for attempt in 1..=self.backend.config.snapshot_attempts {
            if session.is_closed() {
                return;
            }
            let selection = session.state.lock().await.saved.selected.clone();
            let result = self
                .backend
                .refresh_near(&gallery, trigger, selection)
                .await;
            let mut state = session.state.lock().await;
            if session.is_closed() {
                return;
            }
            let result = match result {
                Err(GalleryError::StaleSnapshot) => Ok(RefreshOutcome::default()),
                result => result,
            };
            let result = match result {
                Ok(outcome) => {
                    let restore = SelectionRequest::Restore(state.saved.clone());
                    self.reconcile(&gallery, &mut state, restore)
                        .await
                        .map(|()| outcome)
                }
                Err(error) => Err(error),
            };
            state.refreshing = false;
            match result {
                Ok(outcome) => {
                    state.view.sync = SyncStatus::Synced;
                    if outcome.added != 0 {
                        self.show_message(&gallery, &session, &mut state, NEW_IMAGES.into());
                    } else if state
                        .view
                        .message
                        .as_ref()
                        .is_some_and(|message| message.text == SYNC_FAILURE)
                    {
                        state.view.message = None;
                    }
                    self.publish(&gallery, &mut state);
                    return;
                }
                Err(error) => {
                    tracing::warn!(%error, attempt, "Gallery Server snapshot check failed");
                    state.view.sync = SyncStatus::Offline;
                    if attempt == 1 {
                        self.show_message(&gallery, &session, &mut state, SYNC_FAILURE.into());
                    }
                    self.publish(&gallery, &mut state);
                    if attempt == self.backend.config.snapshot_attempts {
                        return;
                    }
                }
            }
            let (cancel, registration) = AbortHandle::new_pair();
            state.retry = Some(cancel);
            drop(state);

            let delay = self.backend.wait(self.backend.config.retry_delay);
            if Abortable::new(delay, registration).await.is_err() {
                return;
            }
            let mut state = session.state.lock().await;
            if session.is_closed()
                || state.refresh_generation != generation
                || state.retry.take().is_none()
            {
                return;
            }
            state.refreshing = true;
            state.view.sync = SyncStatus::Syncing;
            self.publish(&gallery, &mut state);
            trigger = RefreshTrigger::Retry;
        }
    }
}

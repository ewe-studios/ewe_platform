//! Own presentation state and publish complete changes to the host.

mod import;
mod refresh;

use std::{
    collections::{HashMap, HashSet},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};

use foundation_context::Ctx;
use futures_util::{
    future::{AbortHandle, AbortRegistration},
    lock::Mutex as AsyncMutex,
};

use crate::{
    ports::{AnchoredPage, LocalRead, PendingScope, SelectionRequest},
    AssetKey, Direction, GalleryBackendService, GalleryConfig, GalleryError, GalleryId,
    GalleryMessage, GalleryPage, GalleryViewState, ImageId, ImageOrigin, MessageId, PageRequest,
    RefreshTrigger, SavedViewState, SyncStatus, Theme,
};

/// Application service for one device's open gallery views.
#[derive(Clone)]
pub struct GalleryViewService {
    backend: GalleryBackendService,
    sessions: Arc<Mutex<HashMap<GalleryId, Arc<Session>>>>,
}

struct Session {
    state: AsyncMutex<SessionState>,
    imports: AsyncMutex<()>,
    closed: AtomicBool,
    schedule: AbortHandle,
}

#[derive(Default)]
struct SessionState {
    saved: SavedViewState,
    view: GalleryViewState,
    previous: Option<ImageId>,
    next: Option<ImageId>,
    pending_previous: bool,
    pending_next: bool,
    validated: HashSet<ImageId>,
    schedule: Option<AbortRegistration>,
    refreshing: bool,
    refresh_generation: u64,
    retry: Option<AbortHandle>,
    message_sequence: u64,
}

impl Session {
    fn new() -> Self {
        let (schedule, registration) = AbortHandle::new_pair();
        Self {
            state: AsyncMutex::new(SessionState {
                schedule: Some(registration),
                ..SessionState::default()
            }),
            imports: AsyncMutex::new(()),
            closed: AtomicBool::new(false),
            schedule,
        }
    }

    fn is_closed(&self) -> bool {
        self.closed.load(Ordering::Acquire)
    }
}

impl SessionState {
    fn pending(&self, direction: Direction) -> bool {
        self.view.sync != SyncStatus::Offline
            && match direction {
                Direction::Previous => self.pending_previous,
                Direction::Next => self.pending_next,
            }
    }

    fn neighbour(&self, direction: Direction) -> Option<ImageId> {
        match direction {
            Direction::Previous => self.previous.clone(),
            Direction::Next => self.next.clone(),
        }
    }
}

impl GalleryViewService {
    /// Build the view and collection services from the host context.
    ///
    /// # Errors
    /// Return a typed error when a required host dependency or setting is invalid.
    pub fn new(ctx: Ctx, config: GalleryConfig) -> Result<Self, GalleryError> {
        Ok(Self {
            backend: GalleryBackendService::new(ctx, config)?,
            sessions: Arc::default(),
        })
    }

    /// Restore available content and start checking the Server snapshot.
    ///
    /// # Errors
    /// Return a storage or private file error if the saved view cannot load.
    pub async fn open(&self, gallery: GalleryId) -> Result<GalleryViewState, GalleryError> {
        let session = {
            let mut sessions = self
                .sessions
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            Arc::clone(
                sessions
                    .entry(gallery.clone())
                    .or_insert_with(|| Arc::new(Session::new())),
            )
        };
        let mut state = session.state.lock().await;
        if state.schedule.is_none() {
            return Ok(state.view.clone());
        }
        state.saved = self
            .backend
            .env
            .views
            .load(&gallery)
            .await?
            .unwrap_or_default();
        let restore = SelectionRequest::Restore(state.saved.clone());
        self.reconcile(&gallery, &mut state, restore).await?;
        if let Some(registration) = state.schedule.take() {
            self.schedule_checks(gallery.clone(), Arc::clone(&session), registration);
        }
        self.begin_refresh(&gallery, &session, &mut state, RefreshTrigger::Open);
        Ok(state.view.clone())
    }

    /// Close the view and stop its future refresh triggers.
    pub async fn close(&self, gallery: GalleryId) {
        let session = self
            .sessions
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&gallery);
        if let Some(session) = session {
            session.closed.store(true, Ordering::Release);
            session.schedule.abort();
            if let Some(retry) = session.state.lock().await.retry.take() {
                retry.abort();
            }
        }
    }

    /// Read the current committed presentation state.
    ///
    /// # Errors
    /// Return a typed error when the gallery is closed.
    pub async fn state(&self, gallery: GalleryId) -> Result<GalleryViewState, GalleryError> {
        let session = self.session(&gallery)?;
        let state = session.state.lock().await;
        Ok(state.view.clone())
    }

    /// Load a bounded thumbnail range on request from the host.
    ///
    /// # Errors
    /// Return an error when the gallery is closed or the page cannot be read.
    pub async fn page(
        &self,
        gallery: GalleryId,
        request: PageRequest,
    ) -> Result<GalleryPage, GalleryError> {
        let session = self.session(&gallery)?;
        let online = session.state.lock().await.view.sync != SyncStatus::Offline;
        let same_gallery = match &request {
            PageRequest::First => true,
            PageRequest::Before(cursor) | PageRequest::After(cursor) => cursor.gallery == gallery,
        };
        let page = if online {
            self.backend.page(gallery, request).await
        } else {
            self.backend
                .env
                .repository
                .page(&gallery, &request, self.backend.config.page_size)
                .await
        };
        match page {
            Err(GalleryError::StaleCursor) if same_gallery => {
                let state = session.state.lock().await;
                Ok(state.view.visible.clone())
            }
            result => result,
        }
    }

    /// Move to the available neighbour in the requested direction.
    ///
    /// # Errors
    /// Return an error when the gallery is closed or the selection cannot be saved.
    pub async fn move_selection(
        &self,
        gallery: GalleryId,
        direction: Direction,
    ) -> Result<GalleryViewState, GalleryError> {
        let session = self.session(&gallery)?;
        let mut state = session.state.lock().await;
        let prior = state.saved.selected.clone();
        if let Some(anchor) = prior.clone().filter(|_| state.pending(direction)) {
            let scope = match direction {
                Direction::Previous => PendingScope::Before(anchor),
                Direction::Next => PendingScope::After(anchor),
            };
            drop(state);
            self.backend.prepare_images(&gallery, &scope).await?;
            state = session.state.lock().await;
            if session.is_closed() || state.saved.selected != prior {
                return Ok(state.view.clone());
            }
            let restore = SelectionRequest::Restore(state.saved.clone());
            self.reconcile(&gallery, &mut state, restore).await?;
        }
        if let Some(id) = state.neighbour(direction) {
            self.change_selection(&gallery, &mut state, id, Some(direction))
                .await?;
        } else {
            self.publish(&gallery, &mut state);
        }
        Ok(state.view.clone())
    }

    /// Select an available image by its identity.
    ///
    /// # Errors
    /// Return an error when the gallery is closed or cannot update its selection.
    pub async fn select_image(
        &self,
        gallery: GalleryId,
        image: ImageId,
    ) -> Result<GalleryViewState, GalleryError> {
        let session = self.session(&gallery)?;
        let mut state = session.state.lock().await;
        self.change_selection(&gallery, &mut state, image, None)
            .await?;
        Ok(state.view.clone())
    }

    /// Recheck a Local file when the host cannot resolve its rendering resource.
    ///
    /// Match the asset key from the failed render to the current Local reference.
    /// Keep the current selection if the file is still available.
    ///
    /// # Errors
    /// Return an error when the gallery is closed or the file check fails.
    pub async fn report_unavailable_local(
        &self,
        gallery: GalleryId,
        image: ImageId,
        asset: AssetKey,
    ) -> Result<(), GalleryError> {
        if image.origin != ImageOrigin::Local {
            return Ok(());
        }
        let session = self.session(&gallery)?;
        let repository = &self.backend.env.repository;
        let Some(reference) = repository.local_reference(&gallery, &image).await? else {
            return Ok(());
        };
        if reference.asset != asset {
            return Ok(());
        }
        let result = self
            .backend
            .env
            .local
            .inspect(&gallery, &reference.file, Some(&reference.fingerprint))
            .await?;
        if result == LocalRead::Unchanged {
            return Ok(());
        }

        let mut state = session.state.lock().await;
        if session.is_closed() {
            return Ok(());
        }
        repository
            .finish_local(&gallery, &reference, result)
            .await?;
        let restore = SelectionRequest::Restore(state.saved.clone());
        self.reconcile(&gallery, &mut state, restore).await?;
        self.publish(&gallery, &mut state);
        Ok(())
    }

    /// Change the saved theme without moving the selection.
    ///
    /// # Errors
    /// Return an error when the gallery is closed or cannot save its theme.
    pub async fn set_theme(&self, gallery: GalleryId, theme: Theme) -> Result<(), GalleryError> {
        let session = self.session(&gallery)?;
        let mut state = session.state.lock().await;
        let saved = SavedViewState {
            theme,
            ..state.saved.clone()
        };
        self.backend.env.views.save(&gallery, &saved).await?;
        state.saved = saved;
        state.view.theme = theme;
        self.publish(&gallery, &mut state);
        Ok(())
    }

    /// Start a Server check without waiting for the network.
    ///
    /// # Errors
    /// Return a typed error when the gallery is closed.
    pub async fn refresh(&self, gallery: GalleryId) -> Result<(), GalleryError> {
        self.trigger(&gallery, RefreshTrigger::Manual).await
    }

    /// Add selected files from the host file picker.
    ///
    /// # Errors
    /// Return an error if the host or model cannot complete the import.
    pub async fn add_images(&self, gallery: GalleryId) -> Result<(), GalleryError> {
        self.import(gallery, false).await
    }

    /// Scan and add files from the selected folder without blocking browsing.
    ///
    /// # Errors
    /// Return an error if the host or model cannot complete the import.
    pub async fn add_folder(&self, gallery: GalleryId) -> Result<(), GalleryError> {
        self.import(gallery, true).await
    }

    /// Dismiss the specified message and preserve the selection.
    ///
    /// # Errors
    /// Return a typed error when the gallery is closed.
    pub async fn dismiss_message(
        &self,
        gallery: GalleryId,
        message: MessageId,
    ) -> Result<(), GalleryError> {
        let session = self.session(&gallery)?;
        self.clear_message(&gallery, &session, message).await;
        Ok(())
    }

    fn session(&self, gallery: &GalleryId) -> Result<Arc<Session>, GalleryError> {
        self.sessions
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(gallery)
            .cloned()
            .ok_or(GalleryError::NotOpen)
    }

    async fn change_selection(
        &self,
        gallery: &GalleryId,
        state: &mut SessionState,
        image: ImageId,
        direction: Option<Direction>,
    ) -> Result<(), GalleryError> {
        if state.saved.selected.as_ref() == Some(&image) {
            return Ok(());
        }
        let previous = state.view.position;
        self.reconcile(gallery, state, SelectionRequest::Find(image.clone()))
            .await?;
        state.view.transition = match (previous, state.view.position) {
            (Some(before), Some(after)) if state.saved.selected.as_ref() == Some(&image) => {
                direction.or_else(|| match after.cmp(&before) {
                    std::cmp::Ordering::Greater => Some(Direction::Next),
                    std::cmp::Ordering::Less => Some(Direction::Previous),
                    std::cmp::Ordering::Equal => None,
                })
            }
            _ => None,
        };
        self.publish(gallery, state);
        Ok(())
    }

    async fn reconcile(
        &self,
        gallery: &GalleryId,
        state: &mut SessionState,
        request: SelectionRequest,
    ) -> Result<(), GalleryError> {
        let repository = &self.backend.env.repository;
        let radius = self.backend.config.validation_radius;
        let page_radius = radius.max(self.backend.config.page_size / 2);
        let mut anchored = repository.anchor(gallery, &request, page_radius).await?;
        if anchored.selected.is_none() && matches!(request, SelectionRequest::Find(_)) {
            return Ok(());
        }

        let mut validated = HashSet::new();
        while let Some((selected, position)) = anchored.selected.as_ref() {
            let Some(index) = anchored
                .page
                .items
                .iter()
                .position(|item| item.id == selected.id)
            else {
                return Err(GalleryError::Storage(
                    "The page does not contain its selected image".into(),
                ));
            };
            let radius = radius as usize;
            let start = index.saturating_sub(radius);
            let end = index
                .saturating_add(radius)
                .saturating_add(1)
                .min(anchored.page.items.len());
            let window = anchored.page.items[start..end]
                .iter()
                .filter(|item| item.id.origin == ImageOrigin::Local);
            let mut changed = false;
            let mut nearest = HashSet::new();
            for item in window {
                nearest.insert(item.id.clone());
                if state.validated.contains(&item.id) || !validated.insert(item.id.clone()) {
                    continue;
                }
                if let Some(reference) = repository.local_reference(gallery, &item.id).await? {
                    let result = self
                        .backend
                        .env
                        .local
                        .inspect(gallery, &reference.file, Some(&reference.fingerprint))
                        .await?;
                    changed |= result != LocalRead::Unchanged;
                    repository.finish_local(gallery, &reference, result).await?;
                }
            }
            if !changed {
                state.validated = nearest;
                break;
            }
            anchored = repository
                .anchor(
                    gallery,
                    &SelectionRequest::Restore(SavedViewState {
                        selected: Some(selected.id.clone()),
                        position: Some(*position),
                        theme: state.saved.theme,
                    }),
                    page_radius,
                )
                .await?;
        }
        self.commit_selection(gallery, state, anchored).await
    }

    async fn commit_selection(
        &self,
        gallery: &GalleryId,
        state: &mut SessionState,
        anchor: AnchoredPage,
    ) -> Result<(), GalleryError> {
        if let Some((image, position)) = anchor.selected.as_ref() {
            let saved = SavedViewState {
                selected: Some(image.id.clone()),
                position: Some(*position),
                theme: state.saved.theme,
            };
            if saved != state.saved {
                self.backend.env.views.save(gallery, &saved).await?;
                state.saved = saved;
            }
        } else {
            state.validated.clear();
        }
        state.view.position = anchor.selected.as_ref().map(|(_, position)| *position);
        state.view.selection = anchor.selected.map(|(item, _)| item);
        state.view.available_count = anchor.available_count;
        state.view.visible = anchor.page;
        state.view.theme = state.saved.theme;
        state.previous = anchor.previous;
        state.next = anchor.next;
        state.pending_previous = anchor.pending_previous;
        state.pending_next = anchor.pending_next;
        Ok(())
    }

    fn publish(&self, gallery: &GalleryId, state: &mut SessionState) {
        state.view.can_go_back = state.previous.is_some() || state.pending(Direction::Previous);
        state.view.can_go_forward = state.next.is_some() || state.pending(Direction::Next);
        self.backend.env.observer.changed(gallery, &state.view);
        state.view.transition = None;
    }

    async fn update_collection(
        &self,
        gallery: &GalleryId,
        session: &Session,
    ) -> Result<(), GalleryError> {
        let mut state = session.state.lock().await;
        if session.is_closed() {
            return Ok(());
        }
        let restore = SelectionRequest::Restore(state.saved.clone());
        self.reconcile(gallery, &mut state, restore).await?;
        self.publish(gallery, &mut state);
        Ok(())
    }

    fn show_message(
        &self,
        gallery: &GalleryId,
        session: &Arc<Session>,
        state: &mut SessionState,
        text: String,
    ) {
        state.message_sequence = state.message_sequence.wrapping_add(1);
        let id = MessageId(state.message_sequence);
        state.view.message = Some(GalleryMessage { id, text });
        let service = self.clone();
        let gallery = gallery.clone();
        let session = Arc::clone(session);
        self.backend.env.tasks.spawn(Box::pin(async move {
            service
                .backend
                .wait(service.backend.config.bubble_duration)
                .await;
            service.clear_message(&gallery, &session, id).await;
        }));
    }

    async fn clear_message(&self, gallery: &GalleryId, session: &Session, id: MessageId) {
        let mut state = session.state.lock().await;
        if !session.is_closed()
            && state
                .view
                .message
                .as_ref()
                .is_some_and(|message| message.id == id)
        {
            state.view.message = None;
            self.publish(gallery, &mut state);
        }
    }
}

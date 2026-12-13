//! Run the host picker and append eligible Local images.

use futures_util::StreamExt;

use super::{GalleryViewService, Session};
use crate::{ports::LocalRead, GalleryError, GalleryId, ImageId, LocalBatch, LocalReference};

impl GalleryViewService {
    pub(super) async fn import(
        &self,
        gallery: GalleryId,
        directory: bool,
    ) -> Result<(), GalleryError> {
        let session = self.session(&gallery)?;
        let _import = session.imports.lock().await;
        let local = &self.backend.env.local;
        let candidates = if directory {
            local
                .pick_folder(&gallery, self.backend.config.folder_depth)
                .await?
        } else {
            local.pick_images(&gallery).await?
        };
        let Some(mut candidates) = candidates else {
            return Ok(());
        };
        let limit = self.backend.config.import_batch_size;
        let mut batch = Vec::new();
        while let Some(file) = candidates.next().await.transpose()? {
            if session.is_closed() {
                return Ok(());
            }
            if directory && file.name.starts_with('.') {
                continue;
            }
            let id = ImageId::local(&file.id);
            if batch
                .iter()
                .any(|entry: &LocalReference| entry.file.id == file.id)
                || self
                    .backend
                    .env
                    .repository
                    .local_reference(&gallery, &id)
                    .await?
                    .is_some()
            {
                continue;
            }
            match local.inspect(&gallery, &file, None).await? {
                LocalRead::Ready { fingerprint, asset } => {
                    batch.push(LocalReference {
                        file,
                        fingerprint,
                        asset,
                    });
                    if batch.len() == limit {
                        self.append_batch(&gallery, &session, std::mem::take(&mut batch))
                            .await?;
                    }
                }
                LocalRead::Unavailable | LocalRead::Unchanged => {
                    if !directory {
                        let mut state = session.state.lock().await;
                        self.show_message(
                            &gallery,
                            &session,
                            &mut state,
                            format!("Unable to load {}", file.name),
                        );
                        self.publish(&gallery, &mut state);
                    }
                }
            }
        }
        self.append_batch(&gallery, &session, batch).await
    }

    async fn append_batch(
        &self,
        gallery: &GalleryId,
        session: &Session,
        batch: LocalBatch,
    ) -> Result<(), GalleryError> {
        if !batch.is_empty()
            && self
                .backend
                .append_local(gallery.clone(), batch)
                .await?
                .added
                != 0
        {
            self.update_collection(gallery, session).await?;
        }
        Ok(())
    }
}

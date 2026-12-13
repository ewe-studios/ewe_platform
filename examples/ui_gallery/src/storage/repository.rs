//! Apply model changes in transactions and keep display order indexed.

use std::collections::HashSet;

use foundation_db::DataValue;
use futures_util::StreamExt;

use super::{advance_order, key, statement, text, SqlGalleryStore, SNAPSHOT_BATCH_OVERHEAD};
use crate::{
    ports::{
        AnchoredPage, GalleryRepository, LocalRead, PendingImage, PendingScope, SelectionRequest,
        ServerImageCommit, ServerLoadResult, SnapshotCommit, SnapshotMarker,
    },
    AssetKey, GalleryError, GalleryId, GalleryPage, ImageId, ImageOrigin, LocalReference,
    PageRequest, ServerReference,
};

const SERVER_UPDATE: &str = "
INSERT INTO gallery_image (gallery, origin, id, ordinal, name, version, location, epoch)
VALUES (?, 0, ?, ?, ?, ?, ?, (SELECT revision FROM gallery_order WHERE gallery = ?))
ON CONFLICT (gallery, origin, id) DO UPDATE SET
    ordinal = excluded.ordinal,
    name = excluded.name,
    version = excluded.version,
    location = excluded.location,
    epoch = excluded.epoch,
    exhausted = CASE WHEN gallery_image.version = excluded.version
                     THEN gallery_image.exhausted ELSE 0 END";

const LOCAL_APPEND: &str = "
INSERT INTO gallery_image (gallery, origin, id, ordinal, name, asset, local_data)
WITH candidates AS (
    SELECT key AS position, json_extract(value, '$[0]') AS id,
           json_extract(value, '$[1]') AS name, json_extract(value, '$[2]') AS asset,
           json_extract(value, '$[3]') AS local_data
    FROM json_each(?2)
), additions AS (
    SELECT id, name, asset, local_data, row_number() OVER (ORDER BY position) AS offset
    FROM candidates
    WHERE NOT EXISTS (
        SELECT 1 FROM gallery_image AS current
        WHERE current.gallery = ?1 AND current.origin = 1
              AND current.id = candidates.id AND current.asset IS NOT NULL
    )
), tail AS (
    SELECT coalesce(max(ordinal), -1) AS ordinal
    FROM gallery_image WHERE gallery = ?1 AND origin = 1
)
SELECT ?1, 1, id,
       CASE WHEN tail.ordinal <= 9223372036854775807 - offset THEN tail.ordinal + offset END,
       name, asset, local_data
FROM additions CROSS JOIN tail WHERE true
ON CONFLICT (gallery, origin, id) DO UPDATE SET
    ordinal = excluded.ordinal, name = excluded.name, asset = excluded.asset,
    local_data = excluded.local_data
WHERE gallery_image.asset IS NULL
RETURNING id";

#[cfg_attr(target_family = "wasm", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait::async_trait)]
impl GalleryRepository for SqlGalleryStore {
    async fn snapshot_marker(&self, gallery: &GalleryId) -> Result<SnapshotMarker, GalleryError> {
        let _lock = self.gate.lock().await;
        self.read_snapshot_marker(gallery).await
    }

    async fn publish_snapshot(
        &self,
        gallery: &GalleryId,
        marker: &SnapshotMarker,
        validator: &str,
        references: &[ServerReference],
    ) -> Result<SnapshotCommit, GalleryError> {
        let _lock = self.gate.lock().await;
        let prior = self
            .rows(
                "SELECT id, asset FROM gallery_image WHERE gallery = ? AND origin = 0",
                &[key(gallery)],
            )
            .await?;
        let future = references
            .iter()
            .map(|image| image.id.as_str())
            .collect::<HashSet<_>>();
        if future.len() != references.len() {
            return Err(GalleryError::InvalidSnapshot(
                "A Server identity occurs twice",
            ));
        }
        let mut retired = HashSet::new();
        let mut retained = HashSet::new();
        let mut prior_matches = 0;
        for row in prior {
            let id: String = row.get(0)?;
            let asset: Option<String> = row.get(1)?;
            if future.contains(id.as_str()) {
                prior_matches += 1;
                retained.extend(asset);
            } else {
                retired.extend(asset);
            }
        }

        let mut batch =
            Vec::with_capacity(references.len().saturating_add(SNAPSHOT_BATCH_OVERHEAD));
        batch.push(statement(
            "INSERT INTO gallery_order (gallery, revision) VALUES (?, 0)
             ON CONFLICT (gallery) DO NOTHING",
            vec![key(gallery)],
        ));
        // The NOT NULL constraint aborts the entire batch when the sequence changed.
        batch.push(statement(
            "UPDATE gallery_order SET validator = ?, revision = revision + 1,
                 snapshot_generation = CASE WHEN snapshot_generation = ?
                     THEN snapshot_generation + 1 ELSE NULL END
             WHERE gallery = ?",
            vec![
                text(validator),
                DataValue::Integer(marker.generation),
                key(gallery),
            ],
        ));
        for (ordinal, image) in references.iter().enumerate() {
            let ordinal =
                i64::try_from(ordinal).map_err(|_| GalleryError::Limit("Server order"))?;
            batch.push(statement(
                SERVER_UPDATE,
                vec![
                    key(gallery),
                    text(&image.id),
                    DataValue::Integer(ordinal),
                    text(&image.name),
                    text(&image.version),
                    text(&image.location),
                    key(gallery),
                ],
            ));
        }
        batch.push(statement(
            "DELETE FROM gallery_image WHERE gallery = ? AND origin = 0
               AND epoch <> (SELECT revision FROM gallery_order WHERE gallery = ?)",
            vec![key(gallery), key(gallery)],
        ));
        if let Err(error) = self.batch(&batch).await {
            if self.read_snapshot_marker(gallery).await?.generation != marker.generation {
                return Err(GalleryError::StaleSnapshot);
            }
            return Err(error);
        }
        Ok(SnapshotCommit {
            added: references.len() - prior_matches,
            retired: retired
                .difference(&retained)
                .cloned()
                .map(AssetKey)
                .collect(),
        })
    }

    async fn page(
        &self,
        gallery: &GalleryId,
        request: &PageRequest,
        limit: u32,
    ) -> Result<GalleryPage, GalleryError> {
        let _lock = self.gate.lock().await;
        self.page_from(gallery, request, limit).await
    }

    async fn anchor(
        &self,
        gallery: &GalleryId,
        request: &SelectionRequest,
        radius: u32,
    ) -> Result<AnchoredPage, GalleryError> {
        let _lock = self.gate.lock().await;
        self.page_at(gallery, request, radius).await
    }

    async fn reopen_failures(&self, gallery: &GalleryId) -> Result<(), GalleryError> {
        let _lock = self.gate.lock().await;
        self.db
            .execute(
                "UPDATE gallery_image SET exhausted = 0
                 WHERE gallery = ? AND origin = 0 AND exhausted = 1",
                &[key(gallery)],
            )
            .await?;
        Ok(())
    }

    async fn pending_images(
        &self,
        gallery: &GalleryId,
        scope: &PendingScope,
        limit: u32,
    ) -> Result<Vec<PendingImage>, GalleryError> {
        let _lock = self.gate.lock().await;
        self.pending_in_range(gallery, scope, limit).await
    }

    async fn finish_image(
        &self,
        gallery: &GalleryId,
        reference: &ServerReference,
        result: ServerLoadResult,
    ) -> Result<ServerImageCommit, GalleryError> {
        let _lock = self.gate.lock().await;
        let identity = [key(gallery), text(&reference.id), text(&reference.version)];
        let Some(row) = self
            .one(
                "SELECT asset FROM gallery_image
                 WHERE gallery = ? AND origin = 0 AND id = ? AND version = ?",
                &identity,
            )
            .await?
        else {
            return Ok(ServerImageCommit {
                applied: false,
                retired: None,
            });
        };
        let old: Option<String> = row.get(0)?;
        let next_asset = match &result {
            ServerLoadResult::Ready(asset) => Some(asset.0.as_str()),
            ServerLoadResult::Exhausted => None,
        };
        let (asset, version, exhausted) = match next_asset {
            Some(asset) => (text(asset), text(&reference.version), 0),
            None => (DataValue::Null, DataValue::Null, 1),
        };
        let mut args = vec![asset, version, DataValue::Integer(exhausted)];
        let was_available = old.is_some();
        let is_available = matches!(args[0], DataValue::Text(_));
        args.extend(identity);
        let mut update = vec![statement(
            "UPDATE gallery_image SET asset = ?, ready_version = ?, exhausted = ?
             WHERE gallery = ? AND origin = 0 AND id = ? AND version = ?",
            args,
        )];
        if was_available != is_available {
            update.push(advance_order(gallery));
        }
        let mut retired = None;
        if let Some(old_asset) = old {
            let unchanged = next_asset == Some(old_asset.as_str());
            if !unchanged {
                let still_used = self
                    .one(
                        "SELECT 1 FROM gallery_image
                     WHERE gallery = ? AND origin = 0 AND asset = ? AND id <> ? LIMIT 1",
                        &[key(gallery), text(&old_asset), text(&reference.id)],
                    )
                    .await?
                    .is_some();
                if !still_used {
                    retired = Some(AssetKey(old_asset));
                }
            }
        }
        self.batch(&update).await?;
        Ok(ServerImageCommit {
            applied: true,
            retired,
        })
    }

    async fn append_local(
        &self,
        gallery: &GalleryId,
        batch: &[LocalReference],
    ) -> Result<usize, GalleryError> {
        let _lock = self.gate.lock().await;
        let mut candidates = Vec::with_capacity(batch.len());
        let mut seen = HashSet::new();
        for image in batch {
            if !seen.insert(&image.file.id) {
                continue;
            }
            candidates.push((
                &image.file.id,
                &image.file.name,
                &image.asset.0,
                serde_json::to_string(image)?,
            ));
        }
        if candidates.is_empty() {
            return Ok(0);
        }
        let candidates = DataValue::Text(serde_json::to_string(&candidates)?);
        let mut rows = self
            .db
            .query(LOCAL_APPEND, &[key(gallery), candidates])
            .await?;
        let mut added = 0;
        while let Some(row) = rows.next().await {
            row?;
            added += 1;
        }
        Ok(added)
    }

    async fn local_reference(
        &self,
        gallery: &GalleryId,
        id: &ImageId,
    ) -> Result<Option<LocalReference>, GalleryError> {
        if id.origin != ImageOrigin::Local {
            return Ok(None);
        }
        let _lock = self.gate.lock().await;
        self.one(
            "SELECT local_data FROM gallery_image
             WHERE gallery = ? AND origin = 1 AND id = ? AND asset IS NOT NULL",
            &[key(gallery), text(&id.key)],
        )
        .await?
        .map(|row| {
            let stored: String = row.get(0)?;
            Ok(serde_json::from_str(&stored)?)
        })
        .transpose()
    }

    async fn finish_local(
        &self,
        gallery: &GalleryId,
        reference: &LocalReference,
        result: LocalRead,
    ) -> Result<(), GalleryError> {
        let update = match result {
            LocalRead::Unchanged => return Ok(()),
            LocalRead::Ready { fingerprint, asset } => Some(LocalReference {
                file: reference.file.clone(),
                fingerprint,
                asset,
            }),
            LocalRead::Unavailable => None,
        };
        let _lock = self.gate.lock().await;
        let prior = DataValue::Text(serde_json::to_string(reference)?);
        let mut args = vec![key(gallery), text(&reference.file.id), prior];
        if let Some(next) = update {
            args.insert(0, DataValue::Text(serde_json::to_string(&next)?));
            args.insert(0, text(&next.asset.0));
            self.db
                .execute(
                    "UPDATE gallery_image SET asset = ?, local_data = ?
                     WHERE gallery = ? AND origin = 1 AND id = ? AND local_data = ?",
                    &args,
                )
                .await?;
        } else {
            self.batch(&[
                statement(
                    "UPDATE gallery_image SET asset = NULL
                     WHERE gallery = ? AND origin = 1 AND id = ? AND local_data = ?",
                    args,
                ),
                advance_order(gallery),
            ])
            .await?;
        }
        Ok(())
    }
}

impl SqlGalleryStore {
    async fn read_snapshot_marker(
        &self,
        gallery: &GalleryId,
    ) -> Result<SnapshotMarker, GalleryError> {
        self.one(
            "SELECT validator, snapshot_generation FROM gallery_order WHERE gallery = ?",
            &[key(gallery)],
        )
        .await?
        .map_or_else(
            || Ok(SnapshotMarker::default()),
            |row| {
                Ok(SnapshotMarker {
                    validator: row.get(0)?,
                    generation: row.get(1)?,
                })
            },
        )
    }
}

//! SQLite model and view state storage shared by native and browser adapters.

mod pages;
mod repository;

use std::sync::Arc;

use foundation_db::{DataValue, QueryStore, SqlRow};
use futures_util::{lock::Mutex, StreamExt};

use crate::{ports::GalleryViewStateStore, GalleryError, GalleryId, SavedViewState};

type Statement = (String, Vec<DataValue>);

/// Statements that update snapshot metadata and remove old image rows.
pub(crate) const SNAPSHOT_BATCH_OVERHEAD: usize = 3;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS gallery_order (
    gallery TEXT PRIMARY KEY,
    revision INTEGER NOT NULL,
    snapshot_generation INTEGER NOT NULL DEFAULT 0,
    validator TEXT
);
CREATE TABLE IF NOT EXISTS gallery_image (
    gallery TEXT NOT NULL,
    origin INTEGER NOT NULL,
    id TEXT NOT NULL,
    ordinal INTEGER NOT NULL,
    name TEXT NOT NULL,
    version TEXT,
    location TEXT,
    asset TEXT,
    ready_version TEXT,
    exhausted INTEGER NOT NULL DEFAULT 0,
    epoch INTEGER NOT NULL DEFAULT 0,
    local_data TEXT,
    PRIMARY KEY (gallery, origin, id)
);
CREATE INDEX IF NOT EXISTS gallery_image_order ON gallery_image (gallery, origin, ordinal);
CREATE TABLE IF NOT EXISTS gallery_view (
    gallery TEXT PRIMARY KEY,
    state TEXT NOT NULL
);
CREATE TRIGGER IF NOT EXISTS gallery_local_added
AFTER INSERT ON gallery_image
WHEN NEW.origin = 1 AND NEW.asset IS NOT NULL
BEGIN
    INSERT INTO gallery_order (gallery, revision) VALUES (NEW.gallery, 1)
    ON CONFLICT (gallery) DO UPDATE SET revision = gallery_order.revision + 1;
END;
CREATE TRIGGER IF NOT EXISTS gallery_local_restored
AFTER UPDATE OF ordinal ON gallery_image
WHEN NEW.origin = 1 AND OLD.asset IS NULL AND NEW.asset IS NOT NULL
BEGIN
    INSERT INTO gallery_order (gallery, revision) VALUES (NEW.gallery, 1)
    ON CONFLICT (gallery) DO UPDATE SET revision = gallery_order.revision + 1;
END;";

/// A gallery repository and separate view state store on a transactional SQLite provider.
pub struct SqlGalleryStore {
    db: Arc<dyn QueryStore>,
    gate: Mutex<()>,
}

impl SqlGalleryStore {
    /// Create the tables on this provider and serialize the store's operations.
    ///
    /// # Errors
    /// Return an error if the provider cannot run atomic batches or create the schema.
    pub async fn new(db: Arc<dyn QueryStore>) -> Result<Self, GalleryError> {
        if !db.batch_is_transactional() {
            return Err(GalleryError::NonTransactionalStore);
        }
        db.execute_batch(SCHEMA).await?;
        Ok(Self {
            db,
            gate: Mutex::new(()),
        })
    }

    async fn one(&self, sql: &str, params: &[DataValue]) -> Result<Option<SqlRow>, GalleryError> {
        let mut rows = self.db.query(sql, params).await?;
        Ok(rows.next().await.transpose()?)
    }

    async fn rows(&self, sql: &str, params: &[DataValue]) -> Result<Vec<SqlRow>, GalleryError> {
        let mut stream = self.db.query(sql, params).await?;
        let mut rows = Vec::new();
        while let Some(row) = stream.next().await {
            rows.push(row?);
        }
        Ok(rows)
    }

    async fn batch(&self, batch: &[Statement]) -> Result<(), GalleryError> {
        self.db.execute_batch_statements(batch).await?;
        Ok(())
    }
}

fn text(value: &str) -> DataValue {
    DataValue::Text(value.to_owned())
}

fn key(gallery: &GalleryId) -> DataValue {
    text(&gallery.0)
}

fn statement(sql: &str, params: Vec<DataValue>) -> Statement {
    (sql.to_owned(), params)
}

fn advance_order(gallery: &GalleryId) -> Statement {
    statement(
        "INSERT INTO gallery_order (gallery, revision) VALUES (?, 1)
         ON CONFLICT (gallery) DO UPDATE SET revision = gallery_order.revision + 1",
        vec![key(gallery)],
    )
}

#[cfg_attr(target_family = "wasm", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait::async_trait)]
impl GalleryViewStateStore for SqlGalleryStore {
    async fn load(&self, gallery: &GalleryId) -> Result<Option<SavedViewState>, GalleryError> {
        let _lock = self.gate.lock().await;
        let row = self
            .one(
                "SELECT state FROM gallery_view WHERE gallery = ?",
                &[key(gallery)],
            )
            .await?;
        row.map(|row| {
            let state: String = row.get(0)?;
            Ok(serde_json::from_str(&state)?)
        })
        .transpose()
    }

    async fn save(&self, gallery: &GalleryId, state: &SavedViewState) -> Result<(), GalleryError> {
        let _lock = self.gate.lock().await;
        self.db
            .execute(
                "INSERT INTO gallery_view (gallery, state) VALUES (?, ?)
                 ON CONFLICT (gallery) DO UPDATE SET state = excluded.state",
                &[key(gallery), DataValue::Text(serde_json::to_string(state)?)],
            )
            .await?;
        Ok(())
    }
}

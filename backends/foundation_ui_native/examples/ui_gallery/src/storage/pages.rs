//! Available image pages and saved selection lookup.

use std::cmp::Ordering;

use foundation_db::{DataValue, SqlRow};

use super::{key, text, SqlGalleryStore};
use crate::{
    ports::{AnchoredPage, SelectionRequest},
    AssetKey, GalleryCursor, GalleryError, GalleryId, GalleryItem, GalleryPage, ImageId,
    ImageOrigin, PageRequest,
};

struct OrderedImage {
    item: GalleryItem,
    ordinal: i64,
}

impl OrderedImage {
    fn cursor(&self, gallery: &GalleryId, revision: i64) -> GalleryCursor {
        GalleryCursor {
            gallery: gallery.clone(),
            revision,
            id: self.item.id.clone(),
            ordinal: self.ordinal,
        }
    }

    fn from_row(row: &SqlRow) -> Result<Self, GalleryError> {
        Ok(Self {
            ordinal: row.get(3)?,
            item: GalleryItem {
                id: ImageId {
                    origin: ImageOrigin::from_group(row.get(0)?)?,
                    key: row.get(1)?,
                },
                name: row.get(2)?,
                asset: AssetKey(row.get(4)?),
            },
        })
    }
}

const AVAILABLE: &str = "SELECT origin, id, name, ordinal, asset
                         FROM gallery_image WHERE gallery = ? AND asset IS NOT NULL";

impl SqlGalleryStore {
    async fn revision(&self, gallery: &GalleryId) -> Result<i64, GalleryError> {
        self.one(
            "SELECT revision FROM gallery_order WHERE gallery = ?",
            &[key(gallery)],
        )
        .await?
        .map(|row| row.get(0).map_err(GalleryError::from))
        .transpose()
        .map(Option::unwrap_or_default)
    }

    async fn at_id(
        &self,
        gallery: &GalleryId,
        id: &ImageId,
    ) -> Result<Option<OrderedImage>, GalleryError> {
        self.one(
            &format!("{AVAILABLE} AND origin = ? AND id = ?"),
            &[
                key(gallery),
                DataValue::Integer(id.origin.group()),
                text(&id.key),
            ],
        )
        .await?
        .as_ref()
        .map(OrderedImage::from_row)
        .transpose()
    }

    async fn at_position(
        &self,
        gallery: &GalleryId,
        position: u64,
    ) -> Result<Option<OrderedImage>, GalleryError> {
        let Ok(offset) = i64::try_from(position) else {
            return Ok(None);
        };
        self.one(
            &format!("{AVAILABLE} ORDER BY origin, ordinal LIMIT 1 OFFSET ?"),
            &[key(gallery), DataValue::Integer(offset)],
        )
        .await?
        .as_ref()
        .map(OrderedImage::from_row)
        .transpose()
    }

    async fn segment(
        &self,
        gallery: &GalleryId,
        from: Option<&OrderedImage>,
        direction: Ordering,
        limit: i64,
    ) -> Result<Vec<OrderedImage>, GalleryError> {
        let mut params = vec![key(gallery)];
        let filter = match from {
            Some(from) => {
                let origin = DataValue::Integer(from.item.id.origin.group());
                params.extend([origin.clone(), origin, DataValue::Integer(from.ordinal)]);
                match direction {
                    Ordering::Less => "AND (origin < ? OR (origin = ? AND ordinal < ?))",
                    _ => "AND (origin > ? OR (origin = ? AND ordinal > ?))",
                }
            }
            None => "",
        };
        let order = if direction == Ordering::Less {
            "ORDER BY origin DESC, ordinal DESC"
        } else {
            "ORDER BY origin, ordinal"
        };
        params.push(DataValue::Integer(limit));
        self.rows(&format!("{AVAILABLE} {filter} {order} LIMIT ?"), &params)
            .await?
            .iter()
            .map(OrderedImage::from_row)
            .collect()
    }

    async fn position_of(
        &self,
        gallery: &GalleryId,
        row: &OrderedImage,
    ) -> Result<u64, GalleryError> {
        let origin = DataValue::Integer(row.item.id.origin.group());
        let count = self
            .one(
                "SELECT count(*) FROM gallery_image
                 WHERE gallery = ? AND asset IS NOT NULL
                   AND (origin < ? OR (origin = ? AND ordinal < ?))",
                &[
                    key(gallery),
                    origin.clone(),
                    origin,
                    DataValue::Integer(row.ordinal),
                ],
            )
            .await?
            .ok_or_else(|| GalleryError::Storage("Missing image count".into()))?
            .get::<i64>(0)?;
        u64::try_from(count).map_err(|_| GalleryError::Storage("Invalid image position".into()))
    }

    async fn active_cursor(
        &self,
        gallery: &GalleryId,
        cursor: &GalleryCursor,
    ) -> Result<OrderedImage, GalleryError> {
        if &cursor.gallery != gallery {
            return Err(GalleryError::StaleCursor);
        }
        self.at_id(gallery, &cursor.id)
            .await?
            .ok_or(GalleryError::StaleCursor)
    }

    pub(super) async fn page_from(
        &self,
        gallery: &GalleryId,
        request: &PageRequest,
        limit: u32,
    ) -> Result<GalleryPage, GalleryError> {
        let mut rows = match request {
            PageRequest::First => {
                self.segment(gallery, None, Ordering::Greater, limit.into())
                    .await?
            }
            PageRequest::Before(cursor) => {
                let anchor = self.active_cursor(gallery, cursor).await?;
                let mut rows = self
                    .segment(gallery, Some(&anchor), Ordering::Less, limit.into())
                    .await?;
                rows.reverse();
                rows
            }
            PageRequest::After(cursor) => {
                let anchor = self.active_cursor(gallery, cursor).await?;
                self.segment(gallery, Some(&anchor), Ordering::Greater, limit.into())
                    .await?
            }
        };
        self.page_for(gallery, &mut rows).await
    }

    async fn page_for(
        &self,
        gallery: &GalleryId,
        rows: &mut Vec<OrderedImage>,
    ) -> Result<GalleryPage, GalleryError> {
        let (Some(first), Some(last)) = (rows.first(), rows.last()) else {
            return Ok(GalleryPage::default());
        };
        let has_previous = !self
            .segment(gallery, Some(first), Ordering::Less, 1)
            .await?
            .is_empty()
            || self.nearby_pending(gallery, first, Ordering::Less).await?;
        let has_next = !self
            .segment(gallery, Some(last), Ordering::Greater, 1)
            .await?
            .is_empty()
            || self
                .nearby_pending(gallery, last, Ordering::Greater)
                .await?;
        let revision = self.revision(gallery).await?;
        let previous = has_previous.then(|| first.cursor(gallery, revision));
        let next = has_next.then(|| last.cursor(gallery, revision));
        Ok(GalleryPage {
            items: rows.drain(..).map(|row| row.item).collect(),
            previous,
            next,
        })
    }

    pub(super) async fn page_at(
        &self,
        gallery: &GalleryId,
        request: &SelectionRequest,
        radius: u32,
    ) -> Result<AnchoredPage, GalleryError> {
        let current = match request {
            SelectionRequest::Find(id) => self.at_id(gallery, id).await?,
            SelectionRequest::Restore(state) => {
                let mut image = None;
                if let Some(id) = &state.selected {
                    image = self.at_id(gallery, id).await?;
                }
                if image.is_none() {
                    if let Some(position) = state.position {
                        image = self.at_position(gallery, position).await?;
                    }
                }
                match image {
                    Some(item) => Some(item),
                    None => self.at_position(gallery, 0).await?,
                }
            }
        };

        let Some(current) = current else {
            return Ok(AnchoredPage {
                selected: None,
                available_count: 0,
                page: GalleryPage::default(),
                previous: None,
                next: None,
                pending_previous: false,
                pending_next: false,
            });
        };

        let position = self.position_of(gallery, &current).await?;
        let count = self
            .one(
                "SELECT count(*) FROM gallery_image WHERE gallery = ? AND asset IS NOT NULL",
                &[key(gallery)],
            )
            .await?
            .ok_or_else(|| GalleryError::Storage("Missing image count".into()))?
            .get::<i64>(0)?;
        let available_count = u64::try_from(count)
            .map_err(|_| GalleryError::Storage("Invalid image count".into()))?;
        let length = i64::from(radius).max(1);
        let mut earlier = self
            .segment(gallery, Some(&current), Ordering::Less, length)
            .await?;
        let later = self
            .segment(gallery, Some(&current), Ordering::Greater, length)
            .await?;
        let previous = earlier.first().map(|row| row.item.id.clone());
        let next = later.first().map(|row| row.item.id.clone());
        let pending_previous = self
            .nearby_pending(gallery, &current, Ordering::Less)
            .await?;
        let pending_next = self
            .nearby_pending(gallery, &current, Ordering::Greater)
            .await?;
        let selected = Some((current.item.clone(), position));
        earlier.reverse();
        earlier.push(current);
        earlier.extend(later);
        Ok(AnchoredPage {
            selected,
            available_count,
            page: self.page_for(gallery, &mut earlier).await?,
            previous,
            next,
            pending_previous,
            pending_next,
        })
    }
}

impl SqlGalleryStore {
    pub(super) async fn pending_in_range(
        &self,
        gallery: &GalleryId,
        scope: &crate::ports::PendingScope,
        limit: u32,
    ) -> Result<Vec<crate::ports::PendingImage>, GalleryError> {
        use crate::ports::{PendingImage, PendingScope};

        let mut args = vec![key(gallery)];
        let (condition, order, limit) = match scope {
            PendingScope::First => ("", "ORDER BY ordinal", limit),
            PendingScope::After(id) if id.origin == ImageOrigin::Local => return Ok(Vec::new()),
            PendingScope::Before(id) if id.origin == ImageOrigin::Local => {
                ("", "ORDER BY ordinal DESC", limit)
            }
            PendingScope::Around(id) if id.origin == ImageOrigin::Local => {
                let Some(selected) = self.at_id(gallery, id).await? else {
                    return Ok(Vec::new());
                };
                let local_position = u32::try_from(selected.ordinal).unwrap_or(u32::MAX);
                let width = (limit / 2).saturating_sub(local_position);
                ("", "ORDER BY ordinal DESC", width)
            }
            PendingScope::Around(id) | PendingScope::Before(id) | PendingScope::After(id) => {
                let ordinal = self.one(
                    "SELECT ordinal FROM gallery_image WHERE gallery = ? AND origin = 0 AND id = ?",
                    &[key(gallery), text(&id.key)],
                ).await?.map(|row| row.get::<i64>(0)).transpose()?;
                match (scope, ordinal) {
                    (PendingScope::Around(_), None) => ("", "ORDER BY ordinal", limit),
                    (_, None) => return Ok(Vec::new()),
                    (PendingScope::Before(_), Some(ordinal)) => {
                        args.push(DataValue::Integer(ordinal));
                        ("AND ordinal < ?", "ORDER BY ordinal DESC", limit)
                    }
                    (PendingScope::After(_), Some(ordinal)) => {
                        args.push(DataValue::Integer(ordinal));
                        ("AND ordinal > ?", "ORDER BY ordinal", limit)
                    }
                    (_, Some(ordinal)) => {
                        args.push(DataValue::Integer(
                            ordinal.saturating_sub(i64::from(limit / 2)),
                        ));
                        ("AND ordinal >= ?", "ORDER BY ordinal", limit)
                    }
                }
            }
        };
        args.push(DataValue::Integer(limit.into()));
        let sql = format!(
            "SELECT id, name, version, location FROM (
                SELECT id, name, version, location, ready_version FROM gallery_image
                WHERE gallery = ? AND origin = 0 AND exhausted = 0 {condition}
                {order} LIMIT ?
             ) WHERE ready_version IS NULL OR ready_version <> version"
        );
        self.rows(&sql, &args)
            .await?
            .into_iter()
            .map(|row| {
                Ok(PendingImage {
                    reference: crate::ServerReference {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        version: row.get(2)?,
                        location: row.get(3)?,
                    },
                })
            })
            .collect()
    }

    async fn nearby_pending(
        &self,
        gallery: &GalleryId,
        current: &OrderedImage,
        direction: Ordering,
    ) -> Result<bool, GalleryError> {
        let (comparison, order) = if direction == Ordering::Less {
            ("<", "ORDER BY origin DESC, ordinal DESC")
        } else {
            (">", "ORDER BY origin, ordinal")
        };
        let sql = format!(
            "SELECT asset FROM gallery_image WHERE gallery = ?
               AND (asset IS NOT NULL OR (origin = 0 AND exhausted = 0))
               AND (origin {comparison} ? OR (origin = ? AND ordinal {comparison} ?))
             {order} LIMIT 1"
        );
        let origin = DataValue::Integer(current.item.id.origin.group());
        let row = self
            .one(
                &sql,
                &[
                    key(gallery),
                    origin.clone(),
                    origin,
                    DataValue::Integer(current.ordinal),
                ],
            )
            .await?;
        row.map_or(Ok(false), |row| Ok(row.get::<Option<String>>(0)?.is_none()))
    }
}

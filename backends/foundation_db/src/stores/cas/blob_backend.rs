//! Adapter exposing any [`BlobStore`] as a [`CasBlobBackend`].

use foundation_storage::cas::{CasBlobBackend, CasError, CasFuture, CasObjectMeta};

use crate::core::errors::StorageError;
use crate::core::storage_provider::BlobStore;
use crate::stores::cas::shared::map_storage_err;

/// Default page size used when paginating [`BlobStore::list_blobs_after`].
pub const DEFAULT_LIST_PAGE_LIMIT: usize = 256;

/// [`CasBlobBackend`] adapter over any [`BlobStore`].
///
/// Because [`BlobStore`] does not expose creation timestamps or metadata-only
/// byte lengths, [`CasBlobBackend::head`] and [`CasBlobBackend::list_prefix`]
/// report `created_at_ms: None` and `byte_length: 0` without buffering blobs.
#[derive(Clone, Debug)]
pub struct BlobStoreCasBackend<B> {
    blob_store: B,
    page_limit: usize,
}

impl<B> BlobStoreCasBackend<B> {
    /// Creates a [`BlobStoreCasBackend`] using [`DEFAULT_LIST_PAGE_LIMIT`].
    #[must_use]
    pub const fn new(blob_store: B) -> Self {
        Self {
            blob_store,
            page_limit: DEFAULT_LIST_PAGE_LIMIT,
        }
    }

    /// Sets the page size used when paginating [`BlobStore::list_blobs_after`].
    #[must_use]
    pub fn with_page_limit(mut self, page_limit: usize) -> Self {
        self.page_limit = page_limit.max(1);
        self
    }

    /// Borrows the underlying [`BlobStore`].
    #[must_use]
    pub const fn blob_store(&self) -> &B {
        &self.blob_store
    }

    /// Returns the configured list pagination limit.
    #[must_use]
    pub const fn page_limit(&self) -> usize {
        self.page_limit
    }
}

impl<B: BlobStore> CasBlobBackend for BlobStoreCasBackend<B> {
    fn put<'a>(&'a self, key: &'a str, bytes: Vec<u8>) -> CasFuture<'a, ()> {
        Box::pin(async move {
            self.blob_store
                .put_blob(key, &bytes)
                .await
                .map_err(map_storage_err)
        })
    }

    fn get<'a>(&'a self, key: &'a str) -> CasFuture<'a, Vec<u8>> {
        Box::pin(async move {
            match self.blob_store.get_blob(key).await {
                Ok(Some(bytes)) => Ok(bytes),
                Ok(None) | Err(StorageError::NotFound(_)) => Err(CasError::NotFound {
                    key: key.to_string(),
                }),
                Err(err) => Err(map_storage_err(err)),
            }
        })
    }

    fn head<'a>(&'a self, key: &'a str) -> CasFuture<'a, Option<CasObjectMeta>> {
        Box::pin(async move {
            let exists = self
                .blob_store
                .blob_exists(key)
                .await
                .map_err(map_storage_err)?;
            Ok(exists.then(|| CasObjectMeta {
                key: key.to_string(),
                byte_length: 0,
                created_at_ms: None,
            }))
        })
    }

    fn head_many<'a>(&'a self, keys: &'a [String]) -> CasFuture<'a, Vec<bool>> {
        Box::pin(async move {
            let mut results = Vec::with_capacity(keys.len());
            for key in keys {
                let exists = self
                    .blob_store
                    .blob_exists(key)
                    .await
                    .map_err(map_storage_err)?;
                results.push(exists);
            }
            Ok(results)
        })
    }

    fn delete<'a>(&'a self, key: &'a str) -> CasFuture<'a, ()> {
        Box::pin(async move {
            match self.blob_store.delete_blob(key).await {
                Ok(()) | Err(StorageError::NotFound(_)) => Ok(()),
                Err(err) => Err(map_storage_err(err)),
            }
        })
    }

    fn list_prefix<'a>(&'a self, prefix: &'a str) -> CasFuture<'a, Vec<CasObjectMeta>> {
        Box::pin(async move {
            let page_limit = self.page_limit.max(1);
            let mut results = Vec::new();
            let mut start_after: Option<String> = None;

            loop {
                let mut stream = self
                    .blob_store
                    .list_blobs_after(prefix, start_after.as_deref(), Some(page_limit))
                    .await
                    .map_err(map_storage_err)?;

                let mut page_count: usize = 0;
                let mut last_key: Option<String> = None;

                while let Some(item) =
                    core::future::poll_fn(|cx| stream.as_mut().poll_next(cx)).await
                {
                    let key = item.map_err(map_storage_err)?;
                    page_count += 1;
                    last_key = Some(key.clone());
                    results.push(CasObjectMeta {
                        key,
                        byte_length: 0,
                        created_at_ms: None,
                    });
                }

                if page_count < page_limit {
                    break;
                }
                match last_key {
                    Some(next_cursor) => start_after = Some(next_cursor),
                    None => break,
                }
            }

            Ok(results)
        })
    }
}

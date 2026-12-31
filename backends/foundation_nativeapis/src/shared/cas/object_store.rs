//! Adapter exposing any [`ObjectStore`] as a [`CasBlobBackend`].

use foundation_storage::cas::{CasBlobBackend, CasError, CasFuture, CasObjectMeta};

use crate::shared::vfs::durable::{ObjectError, ObjectStore};

/// [`CasBlobBackend`] adapter backed by any [`ObjectStore`].
#[derive(Clone, Debug)]
pub struct ObjectStoreCasBackend<O> {
    store: O,
    prefix: String,
}

impl<O> ObjectStoreCasBackend<O> {
    /// Creates an [`ObjectStoreCasBackend`] without an additional key prefix.
    #[must_use]
    pub fn new(store: O) -> Self {
        Self {
            store,
            prefix: String::new(),
        }
    }

    /// Creates an [`ObjectStoreCasBackend`] with a normalized object key prefix.
    #[must_use]
    pub fn with_prefix(store: O, prefix: impl Into<String>) -> Self {
        Self {
            store,
            prefix: prefix.into().trim_matches('/').to_string(),
        }
    }

    /// Borrows the underlying [`ObjectStore`].
    #[must_use]
    pub const fn store(&self) -> &O {
        &self.store
    }

    /// Returns the normalized backend key prefix.
    #[must_use]
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    fn full_key(&self, key: &str) -> String {
        if self.prefix.is_empty() {
            key.to_string()
        } else {
            format!("{}/{key}", self.prefix)
        }
    }

    fn strip_prefix(&self, full_key: &str) -> Option<String> {
        if self.prefix.is_empty() {
            Some(full_key.to_string())
        } else {
            full_key
                .strip_prefix(&format!("{}/", self.prefix))
                .map(ToString::to_string)
        }
    }
}

fn map_last_modified_ms(ts: i64) -> Option<u64> {
    if ts <= 0 {
        None
    } else {
        u64::try_from(ts).ok()
    }
}

fn map_object_error(key: &str, err: ObjectError) -> CasError {
    match err {
        ObjectError::NotFound => CasError::NotFound {
            key: key.to_string(),
        },
        other => CasError::Backend {
            message: other.to_string(),
        },
    }
}

impl<O: ObjectStore> CasBlobBackend for ObjectStoreCasBackend<O> {
    fn put<'a>(&'a self, key: &'a str, bytes: Vec<u8>) -> CasFuture<'a, ()> {
        Box::pin(async move {
            let full_key = self.full_key(key);
            self.store
                .put(&full_key, bytes)
                .await
                .map(|_| ())
                .map_err(|err| map_object_error(key, err))
        })
    }

    fn get<'a>(&'a self, key: &'a str) -> CasFuture<'a, Vec<u8>> {
        Box::pin(async move {
            let full_key = self.full_key(key);
            self.store
                .get(&full_key)
                .await
                .map_err(|err| map_object_error(key, err))
        })
    }

    fn head<'a>(&'a self, key: &'a str) -> CasFuture<'a, Option<CasObjectMeta>> {
        Box::pin(async move {
            let full_key = self.full_key(key);
            let meta = self
                .store
                .head(&full_key)
                .await
                .map_err(|err| map_object_error(key, err))?;
            Ok(meta.map(|item| CasObjectMeta {
                key: key.to_string(),
                byte_length: item.len,
                created_at_ms: map_last_modified_ms(item.last_modified_ms),
            }))
        })
    }

    fn head_many<'a>(&'a self, keys: &'a [String]) -> CasFuture<'a, Vec<bool>> {
        Box::pin(async move {
            let mut results = Vec::with_capacity(keys.len());
            for key in keys {
                let full_key = self.full_key(key);
                let exists = self
                    .store
                    .head(&full_key)
                    .await
                    .map_err(|err| map_object_error(key, err))?
                    .is_some();
                results.push(exists);
            }
            Ok(results)
        })
    }

    fn delete<'a>(&'a self, key: &'a str) -> CasFuture<'a, ()> {
        Box::pin(async move {
            let full_key = self.full_key(key);
            match self.store.delete(&full_key).await {
                Ok(()) | Err(ObjectError::NotFound) => Ok(()),
                Err(err) => Err(map_object_error(key, err)),
            }
        })
    }

    fn list_prefix<'a>(&'a self, prefix: &'a str) -> CasFuture<'a, Vec<CasObjectMeta>> {
        Box::pin(async move {
            let full_prefix = self.full_key(prefix);
            let items = self
                .store
                .list(&full_prefix)
                .await
                .map_err(|err| map_object_error(prefix, err))?;
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                let Some(rel_key) = self.strip_prefix(&item.key) else {
                    continue;
                };
                if !rel_key.starts_with(prefix) {
                    continue;
                }
                out.push(CasObjectMeta {
                    key: rel_key,
                    byte_length: item.len,
                    created_at_ms: map_last_modified_ms(item.last_modified_ms),
                });
            }
            out.sort_by(|a, b| a.key.cmp(&b.key));
            Ok(out)
        })
    }
}

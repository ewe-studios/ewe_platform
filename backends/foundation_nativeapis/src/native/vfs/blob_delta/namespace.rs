use std::num::NonZeroU64;

use foundation_compact::ids::Id;
use serde::{Deserialize, Serialize};

use super::{backend_error, serr, BlobDelta, BlobStore, VfsMetadata, VfsResult};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum DataKey {
    Legacy(String),
    Stable(String),
}

impl DataKey {
    pub(super) fn prefix(&self) -> VfsResult<String> {
        match self {
            Self::Legacy(path) => Ok(format!("vfs/data/{}/", path.trim_start_matches('/'))),
            Self::Stable(key) => {
                let id = key.parse::<Id>().map_err(backend_error)?;
                Ok(format!("vfs/data-id/{id}/"))
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct DataLayout {
    pub(super) key: DataKey,
    pub(super) width: NonZeroU64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct Entry {
    #[serde(flatten)]
    pub(super) metadata: VfsMetadata,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) data: Option<DataLayout>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Incoming {
    id: String,
    source: String,
    before: Option<Entry>,
    after: Entry,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Outgoing {
    id: String,
    destination: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
enum Name {
    Incoming { incoming: Box<Incoming> },
    Outgoing { outgoing: Outgoing },
    Absent { absent: bool },
    Current(Entry),
}

pub(super) enum Lookup {
    Current(Entry),
    Legacy,
    Absent,
}

impl<S: BlobStore + 'static> BlobDelta<S> {
    pub(super) fn next_id(&self) -> VfsResult<String> {
        let env = self.ctx.require_env().map_err(backend_error)?;
        Ok(env.ids().next_id().to_string())
    }

    async fn read_name(&self, path: &str) -> VfsResult<Option<Name>> {
        self.store
            .get_blob(&Self::meta_key(path))
            .await
            .map_err(serr)?
            .map(|bytes| serde_json::from_slice(&bytes).map_err(backend_error))
            .transpose()
    }

    async fn write_name(&self, path: &str, name: &Name) -> VfsResult<()> {
        let bytes = serde_json::to_vec(name).map_err(backend_error)?;
        self.store
            .put_blob(&Self::meta_key(path), &bytes)
            .await
            .map_err(serr)
    }

    pub(super) async fn store_entry(&self, path: &str, entry: Entry) -> VfsResult<()> {
        self.write_name(path, &Name::Current(entry)).await
    }

    async fn commit_for(&self, path: &str, incoming: &Incoming) -> VfsResult<Option<Outgoing>> {
        match self.read_name(&incoming.source).await? {
            Some(Name::Outgoing { outgoing })
                if outgoing.id == incoming.id && outgoing.destination == path =>
            {
                Ok(Some(outgoing))
            }
            _ => Ok(None),
        }
    }

    pub(super) async fn lookup_name(&self, path: &str, hidden: bool) -> VfsResult<Lookup> {
        let path = path.trim_start_matches('/');
        let name = self.read_name(path).await?;
        let lookup = match name {
            Some(Name::Incoming { incoming }) => {
                if self.commit_for(path, &incoming).await?.is_some() {
                    return Ok(Lookup::Current(incoming.after));
                }
                incoming.before.map_or(Lookup::Absent, Lookup::Current)
            }
            Some(Name::Current(entry)) => Lookup::Current(entry),
            Some(Name::Outgoing { .. } | Name::Absent { .. }) => Lookup::Absent,
            None => Lookup::Legacy,
        };
        if !hidden && self.whiteout(path).await?.is_some() {
            return Ok(Lookup::Absent);
        }
        Ok(lookup)
    }

    pub(super) async fn clear_whiteout(&self, path: &str) -> VfsResult<()> {
        self.store
            .delete_blob(&Self::whiteout_key(path))
            .await
            .map_err(serr)
    }

    async fn finish_rename(&self, source: &str, outgoing: &Outgoing) -> VfsResult<()> {
        if let Some(Name::Incoming { incoming }) = self.read_name(&outgoing.destination).await? {
            if incoming.id == outgoing.id {
                if let Some(retired) = incoming.before.and_then(|entry| entry.data) {
                    if incoming.after.data.as_ref().map(|data| &data.key) != Some(&retired.key) {
                        self.delete_chunks_from(&retired.key.prefix()?, 0).await?;
                    }
                }

                self.clear_whiteout(&outgoing.destination).await?;
                self.store_entry(&outgoing.destination, incoming.after)
                    .await?;
            }
        }
        self.clear_whiteout(source).await?;
        self.write_name(source, &Name::Absent { absent: true })
            .await
    }

    /// Complete a committed rename or restore the original destination.
    pub(super) async fn settle_name(&self, path: &str) -> VfsResult<()> {
        let path = path.trim_start_matches('/');
        match self.read_name(path).await? {
            Some(Name::Outgoing { outgoing }) => self.finish_rename(path, &outgoing).await,
            Some(Name::Incoming { incoming }) => {
                if let Some(outgoing) = self.commit_for(path, &incoming).await? {
                    self.finish_rename(&incoming.source, &outgoing).await
                } else {
                    let before = incoming
                        .before
                        .map_or(Name::Absent { absent: true }, Name::Current);
                    self.write_name(path, &before).await
                }
            }
            _ => Ok(()),
        }
    }

    pub(super) async fn retry_rename(&self, from: &str, to: &str) -> VfsResult<bool> {
        if let Some(Name::Outgoing { outgoing }) = self.read_name(from).await? {
            if outgoing.destination == to {
                self.finish_rename(from, &outgoing).await?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(super) async fn publish_rename(
        &self,
        from: &str,
        to: &str,
        source: Entry,
        before: Option<Entry>,
    ) -> VfsResult<()> {
        let id = self.next_id()?;
        let incoming = Incoming {
            id: id.clone(),
            source: from.to_owned(),
            before,
            after: source,
        };
        self.write_name(
            to,
            &Name::Incoming {
                incoming: Box::new(incoming),
            },
        )
        .await?;
        let outgoing = Outgoing {
            id,
            destination: to.to_owned(),
        };
        // This record makes both paths resolve to their new state.
        self.write_name(
            from,
            &Name::Outgoing {
                outgoing: outgoing.clone(),
            },
        )
        .await?;
        self.finish_rename(from, &outgoing).await
    }
}

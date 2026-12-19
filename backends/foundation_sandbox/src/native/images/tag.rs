//! Local image tags with optional per-tag commands.

use std::path::Path;

use foundation_nativeapis::shared::vfs::VfsError;
use serde::{Deserialize, Serialize};

use super::{ImageStore, file_error, valid_tag};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::images::is_image_key;
use crate::shared::release_name::ReleaseGuestName;
use crate::shared::spec::ImageRef;

const TAG_SCHEMA: u8 = 1;

type TagSelection = (String, Option<Vec<String>>);

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CommandTag<Key, Command> {
    schema: u8,
    key: Key,
    command: Command,
}

impl ImageStore {
    pub(super) async fn reference_record(&self, image: &ImageRef) -> SandboxResult<TagSelection> {
        match image {
            ImageRef::Key(key) if is_image_key(key) => Ok((key.clone(), None)),
            ImageRef::Key(key) => Err(SandboxError::InvalidSpec {
                field: "image".into(),
                reason: format!("an image key is 32 lower-case hexadecimal characters: {key}"),
            }
            .into()),
            ImageRef::Tag(name) => {
                if let Some(release) = ReleaseGuestName::parse(name) {
                    self.read_tag(self.cache_path(&self.release_tag(release)), false)
                        .await
                } else {
                    validate_local_name(name)?;
                    self.read_tag(self.cache_path(&self.tags_dir().join(name)), true)
                        .await
                }
            }
        }
    }

    pub(super) async fn read_tag(&self, path: &Path, local: bool) -> SandboxResult<TagSelection> {
        // Keep the previous read allowance for plain keys, even with a smaller command limit.
        let limit = self.limits().tag_record_max_bytes;
        let read_limit = if local { limit.max(64) } else { 64 };
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let body = self
            .cache_files()?
            .read_file_prefix_async(path.to_owned(), (read_limit as u64).saturating_add(1))
            .await
            .map_err(|error| match error.current_context() {
                VfsError::NotFound { .. } => SandboxError::NotFound {
                    what: format!("image tag {name}"),
                },
                VfsError::Io { source } if source.kind() == std::io::ErrorKind::NotFound => {
                    SandboxError::NotFound {
                        what: format!("image tag {name}"),
                    }
                }
                _ => file_error("read an image tag", path, error),
            })?;
        if body.len() <= 64 {
            let key = std::str::from_utf8(&body).unwrap_or_default().trim();
            if is_image_key(key) {
                return Ok((key.to_owned(), None));
            }
        }
        if local && body.len() <= limit {
            if let Ok(record) = serde_json::from_slice::<CommandTag<String, Vec<String>>>(&body) {
                if record.schema == TAG_SCHEMA && is_image_key(&record.key) {
                    return Ok((record.key, Some(record.command)));
                }
            }
        }
        Err(SandboxError::Io {
            op: "read an image tag".into(),
            message: format!("the tag {name} does not contain a valid bounded record"),
        }
        .into())
    }

    #[cfg(feature = "images")]
    pub(super) async fn publish_import_tag(
        &self,
        key: &str,
        name: &str,
        record: Vec<u8>,
        command: Option<Vec<String>>,
    ) -> SandboxResult<Option<Vec<String>>> {
        if command.is_none() {
            // Reimporting this tag for the same disk keeps its saved default.
            // A different disk or a new tag uses the canonical disk command.
            let current = self
                .read_tag(self.cache_path(&self.tags_dir().join(name)), true)
                .await;
            match current {
                Ok((target, default)) if target == key => return Ok(default),
                Err(error) if !matches!(error.current_context(), SandboxError::NotFound { .. }) => {
                    return Err(error);
                }
                _ => {}
            }
        }
        self.publish_tag(name, record).await?;
        Ok(command)
    }

    #[cfg(feature = "images")]
    pub(super) fn import_tag_bytes(
        &self,
        key: &str,
        name: &str,
        command: Option<&[String]>,
    ) -> SandboxResult<Vec<u8>> {
        validate_local_name(name)?;
        let Some(command) = command else {
            return Ok(key.as_bytes().to_vec());
        };
        let limit = self.limits().tag_record_max_bytes;
        let oversized = || SandboxError::InvalidSpec {
            field: "tag command".into(),
            reason: format!("the image tag record must fit in {limit} bytes"),
        };
        // Bound input before allocation. The encoded size also includes JSON escapes.
        let minimum = command.iter().fold(command.len(), |bytes, argument| {
            bytes.saturating_add(argument.len())
        });
        if minimum > limit {
            return Err(oversized().into());
        }
        let bytes = serde_json::to_vec(&CommandTag {
            schema: TAG_SCHEMA,
            key,
            command,
        })
        .map_err(|error| SandboxError::Io {
            op: "encode the image tag".into(),
            message: error.to_string(),
        })?;
        if bytes.len() > limit {
            return Err(oversized().into());
        }
        Ok(bytes)
    }
}

pub(super) fn validate_local_name(name: &str) -> SandboxResult<()> {
    if valid_tag(name) {
        Ok(())
    } else {
        Err(SandboxError::InvalidSpec {
            field: "tag".into(),
            reason: format!("a tag is a plain file name: {name}"),
        }
        .into())
    }
}

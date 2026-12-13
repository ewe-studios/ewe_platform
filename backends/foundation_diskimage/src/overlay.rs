use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Seek};
use std::sync::Arc;

use flate2::read::MultiGzDecoder;
use tar::Archive;

use crate::{copy_exact, BuildError, Compression, Layer, Limits};

pub(crate) type Tree = BTreeMap<Vec<u8>, Arc<Node>>;

pub(crate) struct Node {
    pub(crate) id: u32,
    pub(crate) permissions: u16,
    pub(crate) uid: u32,
    pub(crate) gid: u32,
    pub(crate) modified: u64,
    pub(crate) kind: Kind,
}

pub(crate) enum Kind {
    Directory,
    File { start: u64, size: u64 },
    Symlink(Vec<u8>),
    Character { major: u32, minor: u32 },
    Block { major: u32, minor: u32 },
    Fifo,
}

impl Node {
    fn directory(id: u32) -> Self {
        Self {
            id,
            permissions: 0o755,
            uid: 0,
            gid: 0,
            modified: 0,
            kind: Kind::Directory,
        }
    }
}

enum Update {
    Entry(Vec<u8>, Arc<Node>),
    Link(Vec<u8>, Vec<u8>),
}

enum Mask {
    Entry(Vec<u8>),
    Children(Vec<u8>),
}

pub(crate) fn compose(
    layers: Vec<Layer>,
    payloads: &mut File,
    limits: &Limits,
    buffer: &mut [u8],
    check: &impl Fn() -> Result<(), BuildError>,
) -> Result<Tree, BuildError> {
    let mut overlay = Overlay {
        entries: BTreeMap::from([(Vec::new(), Arc::new(Node::directory(0)))]),
        entries_seen: 0,
        next_id: 1,
        limits,
    };
    for layer in layers {
        let input: Box<dyn Read> = match layer.compression {
            Compression::Tar => layer.input,
            Compression::Gzip => Box::new(MultiGzDecoder::new(layer.input)),
        };
        overlay.apply_layer(input, payloads, buffer, check)?;
    }
    Ok(overlay.entries)
}

struct Overlay<'a> {
    entries: Tree,
    entries_seen: u32,
    next_id: u32,
    limits: &'a Limits,
}

impl Overlay<'_> {
    fn next_id(&mut self) -> Result<u32, BuildError> {
        if self.next_id > self.limits.entries {
            return Err(BuildError::Limit {
                resource: "overlay nodes",
                limit: self.limits.entries.into(),
            });
        }
        let id = self.next_id;
        self.next_id = self.next_id.checked_add(1).ok_or(BuildError::Space)?;
        Ok(id)
    }

    fn apply_layer(
        &mut self,
        input: impl Read,
        payloads: &mut File,
        buffer: &mut [u8],
        check: &impl Fn() -> Result<(), BuildError>,
    ) -> Result<(), BuildError> {
        let mut archive = Archive::new(input);
        let mut updates = Vec::new();
        let mut masks = Vec::new();
        let mut extended = Extended::default();
        for entry in archive.entries()?.raw(true) {
            check()?;
            if self.entries_seen == self.limits.entries {
                return Err(BuildError::Limit {
                    resource: "archive entries",
                    limit: self.limits.entries.into(),
                });
            }
            self.entries_seen += 1;
            let mut entry = entry?;
            let kind = entry.header().entry_type();
            if kind.is_gnu_longname() || kind.is_gnu_longlink() || kind.is_pax_local_extensions() {
                extended.read(&mut entry, self.limits.path_bytes)?;
                continue;
            }
            if !kind.is_file() && entry.size() != 0 {
                return Err(unsupported("payload on a non-regular entry"));
            }
            let path = extended
                .path
                .take()
                .unwrap_or_else(|| entry.path_bytes().into_owned());
            let path = normalize(&path, self.limits.path_bytes)?;
            let (parent, name) = split(&path);
            if let Some(removed) = name.strip_prefix(b".wh.") {
                if !kind.is_file() || entry.size() != 0 {
                    return Err(unsupported("invalid deletion marker"));
                }
                let mask = match removed {
                    b".wh.opq" => Mask::Children(parent.to_vec()),
                    b"" | b"." | b".." => return Err(BuildError::Path { path }),
                    name => Mask::Entry(join(parent, name)),
                };
                masks.push(mask);
                extended = Extended::default();
                continue;
            }

            let metadata = std::mem::take(&mut extended);
            updates.push(self.read_update(path, metadata, entry, payloads, buffer, check)?);
        }
        if extended != Extended::default() {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "archive extension has no entry",
            )
            .into());
        }

        check_padding(
            archive.into_inner(),
            buffer,
            self.limits.archive_padding_bytes,
            check,
        )?;
        for mask in masks {
            check()?;
            match mask {
                Mask::Entry(path) => self.remove(&path, true),
                Mask::Children(path) => self.remove(&path, false),
            }
        }
        self.apply_updates(updates, check)
    }

    fn read_update(
        &mut self,
        path: Vec<u8>,
        metadata: Extended,
        mut entry: tar::Entry<'_, impl Read>,
        payloads: &mut File,
        buffer: &mut [u8],
        check: &impl Fn() -> Result<(), BuildError>,
    ) -> Result<Update, BuildError> {
        let kind = entry.header().entry_type();
        let mode = entry.header().mode()?;
        let uid = metadata.uid.unwrap_or(entry.header().uid()?);
        let gid = metadata.gid.unwrap_or(entry.header().gid()?);
        let modified = metadata.modified.unwrap_or(entry.header().mtime()?);
        let destination = metadata
            .link
            .or_else(|| entry.link_name_bytes().map(std::borrow::Cow::into_owned));

        if kind.is_hard_link() {
            let destination = destination.ok_or_else(|| unsupported("missing hard link target"))?;
            let destination = normalize(&destination, self.limits.path_bytes)?;
            return Ok(Update::Link(path, destination));
        }
        if path.is_empty() && !kind.is_dir() {
            return Err(BuildError::Path { path });
        }

        let node_kind = if kind.is_file() {
            let size = entry.size();
            let start = payloads.stream_position()?;
            if size > self.limits.expanded_bytes.saturating_sub(start) {
                return Err(BuildError::Limit {
                    resource: "expanded payload bytes",
                    limit: self.limits.expanded_bytes,
                });
            }
            copy_exact(&mut entry, payloads, size, buffer, check)?;
            Kind::File { start, size }
        } else if kind.is_dir() {
            Kind::Directory
        } else if kind.is_symlink() {
            let target = destination.ok_or_else(|| unsupported("missing symbolic link target"))?;
            if target.is_empty() || target.contains(&0) || target.len() > self.limits.path_bytes {
                return Err(BuildError::Path { path: target });
            }
            Kind::Symlink(target)
        } else if kind.is_character_special() || kind.is_block_special() {
            let major = entry
                .header()
                .device_major()?
                .ok_or_else(|| unsupported("missing device major number"))?;
            let minor = entry
                .header()
                .device_minor()?
                .ok_or_else(|| unsupported("missing device minor number"))?;
            if major > 0xfff || minor > 0xfffff {
                return Err(unsupported("device number is out of range"));
            }
            if kind.is_character_special() {
                Kind::Character { major, minor }
            } else {
                Kind::Block { major, minor }
            }
        } else if kind.is_fifo() {
            Kind::Fifo
        } else {
            return Err(unsupported("archive entry type"));
        };
        let node = Arc::new(Node {
            id: self.next_id()?,
            permissions: (mode & 0o7777) as u16,
            uid: u32::try_from(uid).map_err(|_| unsupported("owner is out of range"))?,
            gid: u32::try_from(gid).map_err(|_| unsupported("group is out of range"))?,
            modified,
            kind: node_kind,
        });
        Ok(Update::Entry(path, node))
    }

    fn apply_updates(
        &mut self,
        updates: Vec<Update>,
        check: &impl Fn() -> Result<(), BuildError>,
    ) -> Result<(), BuildError> {
        let mut pending = BTreeMap::<Vec<u8>, Vec<u8>>::new();
        for update in updates {
            check()?;
            match update {
                Update::Entry(path, node) => {
                    pending.remove(&path);
                    self.insert(path, node)?;
                }
                Update::Link(path, wanted) => {
                    if path.is_empty() || wanted == path {
                        return Err(BuildError::Path { path });
                    }
                    self.ensure_parents(&path)?;
                    if let Some(node) = self.hard_link_target(&wanted)? {
                        pending.remove(&path);
                        self.insert(path, node)?;
                    } else {
                        self.remove(&path, true);
                        pending.insert(path, wanted);
                    }
                }
            }
        }
        while let Some((path, wanted)) = pending.pop_first() {
            check()?;
            let mut chain = vec![path];
            let mut target = wanted;
            let node = loop {
                if let Some(node) = self.hard_link_target(&target)? {
                    break node;
                }
                let Some(wanted) = pending.remove(&target) else {
                    return Err(BuildError::Path { path: target });
                };
                chain.push(target);
                target = wanted;
            };
            for link in chain {
                self.insert(link, Arc::clone(&node))?;
            }
        }
        Ok(())
    }

    fn hard_link_target(&self, path: &[u8]) -> Result<Option<Arc<Node>>, BuildError> {
        match self.entries.get(path) {
            Some(node) if matches!(node.kind, Kind::File { .. }) => Ok(Some(Arc::clone(node))),
            Some(_) => Err(BuildError::Path {
                path: path.to_vec(),
            }),
            None => Ok(None),
        }
    }

    fn ensure_parents(&mut self, path: &[u8]) -> Result<(), BuildError> {
        for (end, _) in path.iter().enumerate().filter(|(_, byte)| **byte == b'/') {
            let parent = &path[..end];
            match self.entries.get(parent) {
                Some(node) if matches!(node.kind, Kind::Directory) => (),
                Some(_) => {
                    return Err(BuildError::Path {
                        path: path.to_vec(),
                    })
                }
                None => {
                    let id = self.next_id()?;
                    self.entries
                        .insert(parent.to_vec(), Arc::new(Node::directory(id)));
                }
            }
        }
        Ok(())
    }

    fn insert(&mut self, path: Vec<u8>, node: Arc<Node>) -> Result<(), BuildError> {
        self.ensure_parents(&path)?;
        if !matches!(node.kind, Kind::Directory) {
            self.remove(&path, false);
        }
        self.entries.insert(path, node);
        Ok(())
    }

    fn remove(&mut self, path: &[u8], include_entry: bool) {
        if include_entry {
            self.entries.remove(path);
        }
        if path.is_empty() {
            self.entries.retain(|name, _| name.is_empty());
        } else {
            let mut first = path.to_vec();
            first.push(b'/');
            let mut end = path.to_vec();
            end.push(b'0');
            let removed: Vec<_> = self
                .entries
                .range(first..end)
                .map(|(name, _)| name.clone())
                .collect();
            for name in removed {
                self.entries.remove(&name);
            }
        }
    }
}

#[derive(Default, PartialEq)]
struct Extended {
    path: Option<Vec<u8>>,
    link: Option<Vec<u8>>,
    uid: Option<u64>,
    gid: Option<u64>,
    modified: Option<u64>,
}

impl Extended {
    fn read(
        &mut self,
        entry: &mut tar::Entry<'_, impl Read>,
        limit: usize,
    ) -> Result<(), BuildError> {
        let maximum = limit.checked_mul(3).ok_or(BuildError::Space)?;
        if entry.size() > maximum as u64 {
            return Err(BuildError::Limit {
                resource: "archive extension bytes",
                limit: maximum as u64,
            });
        }
        let kind = entry.header().entry_type();
        if kind.is_pax_local_extensions() {
            let records = entry
                .pax_extensions()?
                .ok_or_else(|| unsupported("missing archive extensions"))?;
            for record in records {
                let record = record?;
                let value = record.value_bytes();
                match record.key_bytes() {
                    b"path" => self.path = Some(value.to_vec()),
                    b"linkpath" => self.link = Some(value.to_vec()),
                    b"uid" => self.uid = Some(number(value)?),
                    b"gid" => self.gid = Some(number(value)?),
                    b"mtime" => {
                        self.modified = Some(number(
                            value.split(|byte| *byte == b'.').next().unwrap_or_default(),
                        )?);
                    }
                    b"atime" | b"ctime" | b"uname" | b"gname" => (),
                    _ => return Err(unsupported("archive extension key")),
                }
            }
        } else {
            let mut data = Vec::new();
            let actual = entry.read_to_end(&mut data)?;
            if actual as u64 != entry.size() {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "truncated archive extension",
                )
                .into());
            }
            if data.last() == Some(&0) {
                data.pop();
            }
            if kind.is_gnu_longname() {
                self.path = Some(data);
            } else {
                self.link = Some(data);
            }
        }
        Ok(())
    }
}

fn check_padding(
    mut input: impl Read,
    buffer: &mut [u8],
    limit: usize,
    check: &impl Fn() -> Result<(), BuildError>,
) -> Result<(), BuildError> {
    // The archive reader consumes the first zero record. Require the second.
    let mut remaining = limit;
    loop {
        check()?;
        let requested = buffer.len().min(remaining.saturating_add(1));
        let count = input.read(&mut buffer[..requested])?;
        if count == 0 {
            if limit - remaining < 512 {
                return Err(
                    io::Error::new(io::ErrorKind::UnexpectedEof, "missing tar end record").into(),
                );
            }
            return Ok(());
        }
        remaining = remaining.checked_sub(count).ok_or(BuildError::Limit {
            resource: "archive padding bytes",
            limit: limit as u64,
        })?;
        if buffer[..count].iter().any(|byte| *byte != 0) {
            return Err(unsupported("nonzero data after the archive end record"));
        }
    }
}

fn number(bytes: &[u8]) -> Result<u64, BuildError> {
    std::str::from_utf8(bytes)
        .ok()
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| unsupported("invalid numeric archive extension"))
}

fn normalize(raw: &[u8], limit: usize) -> Result<Vec<u8>, BuildError> {
    if raw.len() > limit || raw.starts_with(b"/") || raw.contains(&0) {
        return Err(BuildError::Path { path: raw.to_vec() });
    }
    let mut path = Vec::with_capacity(raw.len());
    for part in raw.split(|byte| *byte == b'/') {
        if part == b".." || part.len() > 255 {
            return Err(BuildError::Path { path: raw.to_vec() });
        }
        if !part.is_empty() && part != b"." {
            if !path.is_empty() {
                path.push(b'/');
            }
            path.extend_from_slice(part);
        }
    }
    Ok(path)
}

pub(crate) fn split(path: &[u8]) -> (&[u8], &[u8]) {
    path.iter()
        .rposition(|byte| *byte == b'/')
        .map_or((&[], path), |pos| (&path[..pos], &path[pos + 1..]))
}

fn join(parent: &[u8], name: &[u8]) -> Vec<u8> {
    if parent.is_empty() {
        name.to_vec()
    } else {
        [parent, b"/", name].concat()
    }
}

fn unsupported(detail: &str) -> BuildError {
    BuildError::Unsupported {
        detail: detail.into(),
    }
}

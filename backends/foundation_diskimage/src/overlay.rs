use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Seek};
use std::sync::Arc;

use flate2::read::MultiGzDecoder;
use tar::{GnuExtSparseHeader, Header};

use crate::metadata::{
    read_bounded, unsupported, verify_ranges, Budget, DataRange, Extended, Sparse, Timestamp,
    TAR_BLOCK,
};
use crate::{copy_exact, BuildError, Compression, Layer, Limits};

pub(crate) type Tree = BTreeMap<Vec<u8>, Arc<Node>>;

pub(crate) struct Node {
    pub(crate) id: u32,
    pub(crate) permissions: u16,
    pub(crate) uid: u32,
    pub(crate) gid: u32,
    pub(crate) modified: Timestamp,
    pub(crate) attrs: BTreeMap<Vec<u8>, Vec<u8>>,
    pub(crate) kind: Kind,
}

pub(crate) enum Kind {
    Directory,
    File {
        start: u64,
        size: u64,
        ranges: Vec<DataRange>,
    },
    Symlink(Vec<u8>),
    Character {
        major: u32,
        minor: u32,
    },
    Block {
        major: u32,
        minor: u32,
    },
    Fifo,
}

impl Node {
    fn directory(id: u32) -> Self {
        Self {
            id,
            permissions: 0o755,
            uid: 0,
            gid: 0,
            modified: Timestamp::default(),
            attrs: BTreeMap::new(),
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
        expanded: 0,
        metadata_budget: Budget::new(limits),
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

struct PayloadStream<'a, R, C> {
    input: &'a mut R,
    file: &'a mut File,
    buffer: &'a mut [u8],
    check: &'a C,
}

struct Overlay<'a> {
    entries: Tree,
    entries_seen: u32,
    next_id: u32,
    expanded: u64,
    metadata_budget: Budget<'a>,
}

impl Overlay<'_> {
    fn next_id(&mut self) -> Result<u32, BuildError> {
        if self.next_id > self.metadata_budget.limits.entries {
            return Err(BuildError::Limit {
                resource: "overlay nodes",
                limit: self.metadata_budget.limits.entries.into(),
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
        let mut input = input;
        let mut updates = Vec::new();
        let mut masks = Vec::new();
        let mut extended = Extended::default();
        loop {
            check()?;
            let mut header = Header::new_old();
            read_bounded(&mut input, header.as_mut_bytes(), buffer.len(), check)?;
            if header.as_bytes().iter().all(|byte| *byte == 0) {
                break;
            }
            check_checksum(&header)?;
            if self.entries_seen == self.metadata_budget.limits.entries {
                return Err(BuildError::Limit {
                    resource: "archive entries",
                    limit: self.metadata_budget.limits.entries.into(),
                });
            }
            self.entries_seen += 1;
            let kind = header.entry_type();
            if kind.is_gnu_longname() || kind.is_gnu_longlink() || kind.is_pax_local_extensions() {
                extended.read(
                    &header,
                    &mut input,
                    &mut self.metadata_budget,
                    buffer,
                    check,
                )?;
                skip_entry_padding(&mut input, header.entry_size()?, buffer, check)?;
                continue;
            }
            let size = header.entry_size()?;
            if extended.size.is_some_and(|length| size != length) {
                return Err(unsupported("conflicting archive payload sizes"));
            }
            if !kind.is_file() && !kind.is_gnu_sparse() && size != 0 {
                return Err(unsupported("payload on a non-regular entry"));
            }
            let path = extended
                .path
                .take()
                .unwrap_or_else(|| header.path_bytes().into_owned());
            let path = normalize(&path, self.metadata_budget.limits.path_bytes)?;
            let (parent, name) = split(&path);
            if let Some(removed) = name.strip_prefix(b".wh.") {
                if !kind.is_file()
                    || size != 0
                    || !extended.attrs.is_empty()
                    || extended.sparse.is_present()
                {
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
            let mut stream = PayloadStream {
                input: &mut input,
                file: payloads,
                buffer,
                check,
            };
            updates.push(self.read_update(path, metadata, &header, &mut stream)?);
            skip_entry_padding(&mut input, size, buffer, check)?;
        }
        if extended != Extended::default() {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "archive extension has no entry",
            )
            .into());
        }

        check_padding(
            input,
            buffer,
            self.metadata_budget.limits.archive_padding_bytes,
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
        header: &Header,
        stream: &mut PayloadStream<'_, impl Read, impl Fn() -> Result<(), BuildError>>,
    ) -> Result<Update, BuildError> {
        let kind = header.entry_type();
        let mode = header.mode()?;
        let uid = metadata.uid.unwrap_or(header.uid()?);
        let gid = metadata.gid.unwrap_or(header.gid()?);
        let modified = match metadata.modified {
            Some(time) => time,
            None => Timestamp {
                seconds: i64::try_from(header.mtime()?)
                    .map_err(|_| unsupported("modification time is out of range"))?,
                nanos: 0,
            },
        };
        let destination = metadata
            .link
            .or_else(|| header.link_name_bytes().map(std::borrow::Cow::into_owned));

        if metadata.sparse.is_present() && !kind.is_file() {
            return Err(unsupported("sparse map on a non-regular entry"));
        }
        if metadata
            .attrs
            .contains_key(b"security.capability".as_slice())
            && !kind.is_file()
            && !kind.is_gnu_sparse()
        {
            return Err(unsupported("file capability on a non-regular entry"));
        }

        if metadata
            .attrs
            .contains_key(b"system.posix_acl_default".as_slice())
            && !kind.is_dir()
        {
            return Err(unsupported(
                "default access control list on a non-directory entry",
            ));
        }

        if kind.is_hard_link() {
            if !metadata.attrs.is_empty() {
                return Err(unsupported("extended attributes on a hard link entry"));
            }
            let destination = destination.ok_or_else(|| unsupported("missing hard link target"))?;
            let destination = normalize(&destination, self.metadata_budget.limits.path_bytes)?;
            return Ok(Update::Link(path, destination));
        }
        if path.is_empty() && !kind.is_dir() {
            return Err(BuildError::Path { path });
        }

        let node_kind = if kind.is_file() || kind.is_gnu_sparse() {
            self.read_file(header, metadata.sparse, stream)?
        } else if kind.is_dir() {
            Kind::Directory
        } else if kind.is_symlink() {
            let target = destination.ok_or_else(|| unsupported("missing symbolic link target"))?;
            if target.is_empty()
                || target.contains(&0)
                || target.len() > self.metadata_budget.limits.path_bytes
            {
                return Err(BuildError::Path { path: target });
            }
            Kind::Symlink(target)
        } else if kind.is_character_special() || kind.is_block_special() {
            let major = header
                .device_major()?
                .ok_or_else(|| unsupported("missing device major number"))?;
            let minor = header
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
            attrs: metadata.attrs,
            kind: node_kind,
        });
        Ok(Update::Entry(path, node))
    }

    fn read_file(
        &mut self,
        header: &Header,
        sparse: Sparse,
        stream: &mut PayloadStream<'_, impl Read, impl Fn() -> Result<(), BuildError>>,
    ) -> Result<Kind, BuildError> {
        let PayloadStream {
            input,
            file: payloads,
            buffer,
            check,
        } = stream;
        let kind = header.entry_type();
        let stored = header.entry_size()?;
        let start = payloads.stream_position()?;
        let (size, mut ranges, payload_size) = if kind.is_gnu_sparse() {
            let (size, ranges) = old_sparse_map(
                header,
                input,
                &mut self.metadata_budget,
                buffer.len(),
                check,
            )?;
            (size, ranges, stored)
        } else if sparse.is_present() {
            let mut entry = (&mut **input).take(stored);
            let (size, ranges, map_size) =
                sparse.read_map(&mut entry, &mut self.metadata_budget, buffer.len(), check)?;
            let payload_size = stored
                .checked_sub(map_size)
                .ok_or_else(|| unsupported("sparse map exceeds the entry size"))?;
            (size, ranges, payload_size)
        } else {
            let ranges = if stored == 0 {
                Vec::new()
            } else {
                vec![DataRange {
                    offset: 0,
                    length: stored,
                }]
            };
            (stored, ranges, stored)
        };
        verify_ranges(size, payload_size, &mut ranges)?;
        let expanded_limit = self.metadata_budget.limits.expanded_bytes;
        self.expanded = self
            .expanded
            .checked_add(size)
            .filter(|total| *total <= expanded_limit)
            .ok_or(BuildError::Limit {
                resource: "expanded payload bytes",
                limit: expanded_limit,
            })?;
        copy_exact(input, payloads, payload_size, buffer, check)?;
        Ok(Kind::File {
            start,
            size,
            ranges,
        })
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

fn check_checksum(header: &Header) -> Result<(), BuildError> {
    let bytes = header.as_bytes();
    let checksum = bytes[..148]
        .iter()
        .chain(&bytes[156..])
        .map(|byte| u32::from(*byte))
        .sum::<u32>()
        + 8 * 32;
    if checksum != header.cksum()? {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "archive header checksum mismatch",
        )
        .into());
    }
    Ok(())
}

fn skip_entry_padding(
    reader: &mut impl Read,
    size: u64,
    buffer: &mut [u8],
    check: &impl Fn() -> Result<(), BuildError>,
) -> Result<(), BuildError> {
    let block = TAR_BLOCK as u64;
    let mut bytes = usize::try_from((block - size % block) % block)?;
    while bytes != 0 {
        check()?;
        let count = bytes.min(buffer.len());
        reader.read_exact(&mut buffer[..count])?;
        bytes -= count;
    }
    Ok(())
}

fn old_sparse_map(
    header: &Header,
    input: &mut impl Read,
    budget: &mut Budget<'_>,
    buffer_size: usize,
    check: &impl Fn() -> Result<(), BuildError>,
) -> Result<(u64, Vec<DataRange>), BuildError> {
    let gnu = header
        .as_gnu()
        .ok_or_else(|| unsupported("sparse entry needs a GNU header"))?;
    let mut ranges = Vec::new();
    let mut append = |records: &[tar::GnuSparseHeader]| -> Result<(), BuildError> {
        for record in records.iter().filter(|record| !record.is_empty()) {
            ranges.push(DataRange {
                offset: record.offset()?,
                length: record.length()?,
            });
        }
        Ok(())
    };
    let limit = budget.limits.archive_metadata_entry_bytes as u64;
    let mut consumed = TAR_BLOCK as u64;
    budget.charge(consumed)?;
    append(&gnu.sparse)?;
    let mut extended = gnu.is_extended();
    while extended {
        check()?;
        consumed += TAR_BLOCK as u64;
        if consumed > limit {
            return Err(BuildError::Limit {
                resource: "archive metadata entry bytes",
                limit,
            });
        }
        budget.charge(TAR_BLOCK as u64)?;
        let mut block = GnuExtSparseHeader::new();
        read_bounded(input, block.as_mut_bytes(), buffer_size, check)?;
        append(block.sparse())?;
        extended = block.is_extended();
    }
    Ok((gnu.real_size()?, ranges))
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

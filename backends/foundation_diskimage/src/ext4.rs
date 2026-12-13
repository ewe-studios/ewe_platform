//! Emit the fourth extended filesystem (ext4) with extent-mapped files.
//! The Linux kernel ext4 format reference defines the fields and flags.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Seek, SeekFrom, Write};

use crate::metadata::{unsupported, xattr_name, DataRange, Timestamp};
use crate::overlay::{split, Kind, Node, Tree};
use crate::{copy_exact, BuildError, Capacity};

const BLOCK_SIZE: usize = 4096;
const BLOCK_BYTES: u64 = BLOCK_SIZE as u64;
const GROUP_BLOCKS: u32 = 32_768;
const INODE_SIZE: usize = 256;
const INODES_PER_BLOCK: u32 = 16;
const FIRST_INODE: u32 = 11;
const ROOT_INODE: u32 = 2;
const GROUP_DESCRIPTOR_SIZE: usize = 32;
const EXTENT_ITEM_SIZE: usize = 12;
const EXTENT_HEADER_SIZE: usize = 12;
const ROOT_EXTENTS: usize = 4;
const LEAF_EXTENTS: usize = (BLOCK_SIZE - EXTENT_HEADER_SIZE) / EXTENT_ITEM_SIZE;

type Check<'a> = &'a dyn Fn() -> Result<(), BuildError>;

pub(crate) fn write(
    tree: &Tree,
    payloads: &mut File,
    image: &mut File,
    capacity: Capacity,
    limit: u64,
    buffer: &mut [u8],
    check: &impl Fn() -> Result<(), BuildError>,
) -> Result<(u64, u64), BuildError> {
    let records = index(tree)?;
    let allocated_inodes = u32::try_from(records.len())
        .map_err(|_| BuildError::Space)?
        .checked_add(FIRST_INODE - 2)
        .ok_or(BuildError::Space)?;
    let data_blocks = records.iter().try_fold(0_u64, |total, record| {
        let metadata = u64::from(!record.node.attrs.is_empty());
        let leaves = record.extent_budget();
        total
            .checked_add(record.blocks())
            .and_then(|total| total.checked_add(metadata + leaves))
            .ok_or(BuildError::Space)
    })?;
    let mut layout = Layout::select(allocated_inodes, data_blocks, capacity, limit)?;
    let capacity_bytes = u64::from(layout.blocks) * BLOCK_BYTES;
    image.set_len(capacity_bytes)?;

    for record in &records {
        check()?;
        write_record(&mut layout, record, image, payloads, buffer, check)?;
    }
    let free_bytes = layout.free_blocks() * BLOCK_BYTES;
    if let Capacity::Automatic { reserve_bytes } = capacity {
        if free_bytes < reserve_bytes {
            return Err(BuildError::Space);
        }
    }
    let has_attributes = records.iter().any(|record| !record.node.attrs.is_empty());
    layout.finish(image, allocated_inodes, has_attributes, check)?;
    Ok((capacity_bytes, free_bytes))
}

struct Record<'a> {
    inode: u32,
    node: &'a Node,
    links: u16,
    entries: Vec<DirEntry<'a>>,
}

impl Record<'_> {
    fn blocks(&self) -> u64 {
        match &self.node.kind {
            Kind::File { ranges, .. } => block_runs(ranges)
                .map(|range| range.end - range.start)
                .sum(),
            Kind::Directory => directory_blocks(&self.entries).into(),
            Kind::Symlink(target) if target.len() >= 60 => {
                (target.len() as u64).div_ceil(BLOCK_BYTES)
            }
            _ => 0,
        }
    }

    fn extent_budget(&self) -> u64 {
        let Kind::File { ranges, .. } = &self.node.kind else {
            return 0;
        };
        let runs = block_runs(ranges).count() as u64;
        if runs <= ROOT_EXTENTS as u64 {
            return 0;
        }
        let leaves = runs.div_ceil(LEAF_EXTENTS as u64);
        leaves
            + if leaves > ROOT_EXTENTS as u64 {
                leaves.div_ceil(LEAF_EXTENTS as u64)
            } else {
                0
            }
    }
}

fn block_runs(ranges: &[DataRange]) -> impl Iterator<Item = std::ops::Range<u64>> + '_ {
    let mut ranges = ranges.iter().peekable();
    std::iter::from_fn(move || {
        let first = ranges.next()?;
        let start = first.offset / BLOCK_BYTES;
        let mut end = (first.offset + first.length).div_ceil(BLOCK_BYTES);
        while let Some(next) = ranges.peek() {
            if next.offset / BLOCK_BYTES > end {
                break;
            }
            end = (next.offset + next.length).div_ceil(BLOCK_BYTES);
            ranges.next();
        }
        Some(start..end)
    })
}

struct DirEntry<'a> {
    name: &'a [u8],
    inode: u32,
    kind: u8,
}

impl DirEntry<'_> {
    fn length(&self) -> usize {
        (8 + self.name.len()).next_multiple_of(4)
    }
}

fn index(tree: &Tree) -> Result<Vec<Record<'_>>, BuildError> {
    let mut records = Vec::new();
    let mut by_id = BTreeMap::new();
    let mut paths = BTreeMap::new();

    for (name, node) in tree {
        let index = if let Some(index) = by_id.get(&node.id) {
            *index
        } else {
            let count = u32::try_from(records.len()).map_err(|_| BuildError::Space)?;
            let inode = if name.is_empty() {
                ROOT_INODE
            } else {
                count
                    .checked_add(FIRST_INODE - 1)
                    .ok_or(BuildError::Space)?
            };
            let index = records.len();
            records.push(Record {
                inode,
                node,
                links: 0,
                entries: Vec::new(),
            });
            by_id.insert(node.id, index);
            index
        };
        paths.insert(name.as_slice(), index);
    }

    for (name, index) in &paths {
        let (parent, name) = split(name);
        let parent = paths[parent];
        let inode = records[*index].inode;
        let kind = file_type(&records[*index].node.kind).1;
        if kind == 2 {
            // Each directory has a reference from itself and its parent.
            add_links(&mut records[*index], 2)?;
            let parent_inode = records[parent].inode;
            records[*index].entries.extend([
                DirEntry {
                    name: b".",
                    inode,
                    kind: 2,
                },
                DirEntry {
                    name: b"..",
                    inode: parent_inode,
                    kind: 2,
                },
            ]);
            if !name.is_empty() {
                add_links(&mut records[parent], 1)?;
            }
        } else {
            add_links(&mut records[*index], 1)?;
        }
        if !name.is_empty() {
            records[parent].entries.push(DirEntry { name, inode, kind });
        }
    }
    Ok(records)
}

fn add_links(record: &mut Record<'_>, count: u16) -> Result<(), BuildError> {
    record.links = record
        .links
        .checked_add(count)
        .filter(|links| *links <= 65_000)
        .ok_or(BuildError::Space)?;
    Ok(())
}

fn file_type(kind: &Kind) -> (u16, u8) {
    match kind {
        Kind::File { .. } => (0o100_000, 1),
        Kind::Directory => (0o040_000, 2),
        Kind::Character { .. } => (0o020_000, 3),
        Kind::Block { .. } => (0o060_000, 4),
        Kind::Fifo => (0o010_000, 5),
        Kind::Symlink(_) => (0o120_000, 7),
    }
}

struct Layout {
    blocks: u32,
    per_group: u32,
    descriptor_blocks: u32,
    groups: Vec<Group>,
    allocation_group: usize,
}

struct Group {
    start: u32,
    end: u32,
    next: u32,
    directories: u16,
}

#[derive(Clone, Copy)]
struct Extent {
    logical: u32,
    physical: u32,
    blocks: u16,
}

impl Layout {
    fn select(
        inodes: u32,
        data: u64,
        capacity: Capacity,
        maximum: u64,
    ) -> Result<Self, BuildError> {
        match capacity {
            Capacity::Exact { bytes } => {
                if bytes > maximum {
                    return Err(BuildError::Limit {
                        resource: "capacity bytes",
                        limit: maximum,
                    });
                }
                if bytes % BLOCK_BYTES != 0 {
                    return Err(BuildError::Space);
                }
                let geometry = Self::geometry(bytes / BLOCK_BYTES, inodes)?;
                if geometry.free_blocks() < data {
                    return Err(BuildError::Space);
                }
                Ok(geometry)
            }
            Capacity::Automatic { reserve_bytes } => {
                let reserve = reserve_bytes.div_ceil(BLOCK_BYTES);
                let required = data.checked_add(reserve).ok_or(BuildError::Space)?;
                let on_disk = required
                    .checked_add(u64::from(inodes.div_ceil(INODES_PER_BLOCK)))
                    .and_then(|blocks| {
                        blocks.checked_add(required.div_ceil(u64::from(GROUP_BLOCKS)))
                    })
                    .and_then(|blocks| blocks.checked_add(5))
                    .ok_or(BuildError::Space)?;
                let step = 1024 * 1024 / BLOCK_BYTES;
                let mut blocks = on_disk.div_ceil(step).saturating_mul(step);
                let max = (maximum / BLOCK_BYTES).min(u64::from(u32::MAX));
                while blocks <= max {
                    if let Ok(geometry) = Self::geometry(blocks, inodes) {
                        // A group crossing can add one extent block.
                        if geometry.free_blocks() >= required + geometry.groups.len() as u64 {
                            return Ok(geometry);
                        }
                    }
                    blocks += step;
                }
                Err(BuildError::Limit {
                    resource: "capacity bytes",
                    limit: maximum,
                })
            }
        }
    }

    fn geometry(blocks: u64, inodes: u32) -> Result<Self, BuildError> {
        let blocks = u32::try_from(blocks).map_err(|_| BuildError::Space)?;
        if blocks == 0 {
            return Err(BuildError::Space);
        }
        let count = blocks.div_ceil(GROUP_BLOCKS);
        if count > u32::from(u16::MAX) {
            return Err(BuildError::Space);
        }
        let per_group = inodes
            .div_ceil(count)
            .checked_next_multiple_of(INODES_PER_BLOCK)
            .filter(|count| *count <= GROUP_BLOCKS)
            .ok_or(BuildError::Space)?;
        let descriptor_blocks =
            (count * u32::try_from(GROUP_DESCRIPTOR_SIZE)?).div_ceil(u32::try_from(BLOCK_SIZE)?);
        let reserved = 3 + descriptor_blocks + per_group / INODES_PER_BLOCK;

        let groups = (0..count)
            .map(|index| {
                let start = index * GROUP_BLOCKS;
                let end = start.saturating_add(GROUP_BLOCKS).min(blocks);
                if end - start < reserved {
                    return Err(BuildError::Space);
                }
                Ok(Group {
                    start,
                    end,
                    next: start + reserved,
                    directories: 0,
                })
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            blocks,
            per_group,
            descriptor_blocks,
            groups,
            allocation_group: 0,
        })
    }

    fn free_blocks(&self) -> u64 {
        self.groups
            .iter()
            .map(|group| u64::from(group.end - group.next))
            .sum()
    }

    fn allocate(&mut self, blocks: u64) -> Result<Vec<Extent>, BuildError> {
        let mut remaining = u32::try_from(blocks).map_err(|_| BuildError::Space)?;
        let mut logical = 0;
        let mut extents = Vec::new();
        while remaining != 0 {
            let group = self
                .groups
                .get_mut(self.allocation_group)
                .ok_or(BuildError::Space)?;
            if group.next == group.end {
                self.allocation_group += 1;
                continue;
            }
            let count = remaining.min(group.end - group.next);
            extents.push(Extent {
                logical,
                physical: group.next,
                blocks: u16::try_from(count)?,
            });
            remaining -= count;
            logical += count;
            group.next += count;
        }
        Ok(extents)
    }

    fn finish(
        &self,
        image: &mut File,
        inodes: u32,
        has_attributes: bool,
        check: Check<'_>,
    ) -> Result<(), BuildError> {
        let mut descriptors = vec![0; self.descriptor_blocks as usize * BLOCK_SIZE];
        for (index, group) in self.groups.iter().enumerate() {
            check()?;
            let block_bitmap = group.start + 1 + self.descriptor_blocks;
            let inode_bitmap = block_bitmap + 1;
            let occupied_inodes = inodes
                .saturating_sub(u32::try_from(index)? * self.per_group)
                .min(self.per_group);
            let offset = index * GROUP_DESCRIPTOR_SIZE;
            put32(&mut descriptors, offset, block_bitmap);
            put32(&mut descriptors, offset + 4, inode_bitmap);
            put32(&mut descriptors, offset + 8, inode_bitmap + 1);
            put16(
                &mut descriptors,
                offset + 12,
                u16::try_from(group.end - group.next)?,
            );
            put16(
                &mut descriptors,
                offset + 14,
                u16::try_from(self.per_group - occupied_inodes)?,
            );
            put16(&mut descriptors, offset + 16, group.directories);
            write_at(
                image,
                block_offset(block_bitmap),
                &bitmap(group.next - group.start, group.end - group.start),
            )?;
            write_at(
                image,
                block_offset(inode_bitmap),
                &bitmap(occupied_inodes, self.per_group),
            )?;
        }

        let mut superblock = [0; 1024];
        let all_inodes = u32::try_from(self.groups.len())? * self.per_group;
        put32(&mut superblock, 0x00, all_inodes);
        put32(&mut superblock, 0x04, self.blocks);
        put32(&mut superblock, 0x0c, u32::try_from(self.free_blocks())?);
        put32(&mut superblock, 0x10, all_inodes - inodes);
        put32(&mut superblock, 0x18, 2);
        put32(&mut superblock, 0x1c, 2);
        put32(&mut superblock, 0x20, GROUP_BLOCKS);
        put32(&mut superblock, 0x24, GROUP_BLOCKS);
        put32(&mut superblock, 0x28, self.per_group);
        put16(&mut superblock, 0x36, u16::MAX);
        put16(&mut superblock, 0x38, 0xef53);
        put16(&mut superblock, 0x3a, 1);
        put16(&mut superblock, 0x3c, 2);
        put32(&mut superblock, 0x4c, 1);
        put32(&mut superblock, 0x54, FIRST_INODE);
        put16(&mut superblock, 0x58, u16::try_from(INODE_SIZE)?);
        if has_attributes {
            put32(&mut superblock, 0x5c, 0x08);
        }
        put32(&mut superblock, 0x60, 0x42);
        put32(&mut superblock, 0x64, 0x42);
        put16(&mut superblock, 0x15c, 32);
        put16(&mut superblock, 0x15e, 32);
        for (index, group) in self.groups.iter().enumerate() {
            check()?;
            put16(&mut superblock, 0x5a, u16::try_from(index)?);
            let super_offset = if index == 0 {
                1024
            } else {
                block_offset(group.start)
            };
            write_at(image, super_offset, &superblock)?;
            write_at(image, block_offset(group.start + 1), &descriptors)?;
        }
        Ok(())
    }
}

fn bitmap(used: u32, end: u32) -> [u8; BLOCK_SIZE] {
    let mut bitmap = [u8::MAX; BLOCK_SIZE];
    for index in used..end {
        bitmap[(index / 8) as usize] &= !(1 << (index % 8));
    }
    bitmap
}

fn write_record(
    layout: &mut Layout,
    record: &Record<'_>,
    image: &mut File,
    payloads: &mut File,
    buffer: &mut [u8],
    check: &impl Fn() -> Result<(), BuildError>,
) -> Result<(), BuildError> {
    let inode_group = ((record.inode - 1) / layout.per_group) as usize;
    let inode_offset = (record.inode - 1) % layout.per_group;
    let node = record.node;
    let mut inode = [0; INODE_SIZE];
    let mut block_fork = [0; 60];
    let blocks = record.blocks();
    let extents = if let Kind::File { ranges, .. } = &node.kind {
        let mut extents = Vec::new();
        for run in block_runs(ranges) {
            check()?;
            let start = u32::try_from(run.start)?;
            let mut allocated = layout.allocate(run.end - run.start)?;
            for extent in &mut allocated {
                extent.logical = extent.logical.checked_add(start).ok_or(BuildError::Space)?;
            }
            extents.extend(allocated);
        }
        extents
    } else {
        layout.allocate(blocks)?
    };
    let mut uses_extents = false;

    let size = match &node.kind {
        Kind::File {
            start,
            size,
            ranges,
        } => {
            uses_extents = true;
            payloads.seek(SeekFrom::Start(*start))?;
            write_file_ranges(image, payloads, ranges, &extents, buffer, check)?;
            *size
        }
        Kind::Directory => {
            uses_extents = true;
            layout.groups[inode_group].directories += 1;
            write_directory(image, &extents, &record.entries, check)?;
            blocks * BLOCK_BYTES
        }
        Kind::Symlink(target) if target.len() < block_fork.len() => {
            block_fork[..target.len()].copy_from_slice(target);
            target.len() as u64
        }
        Kind::Symlink(target) => {
            uses_extents = true;
            let mut target_bytes = target.as_slice();
            for extent in &extents {
                let count = target_bytes
                    .len()
                    .min(BLOCK_SIZE * usize::from(extent.blocks));
                let (chunk, rest) = target_bytes.split_at(count);
                write_at(image, block_offset(extent.physical), chunk)?;
                target_bytes = rest;
            }
            target.len() as u64
        }
        Kind::Character { major, minor } | Kind::Block { major, minor } => {
            put32(
                &mut block_fork,
                4,
                (minor & 0xff) | (major << 8) | ((minor & !0xff) << 12),
            );
            0
        }
        Kind::Fifo => 0,
    };
    let mut total_blocks = blocks;
    if uses_extents {
        total_blocks += u64::from(write_extents(layout, image, &extents, &mut block_fork)?);
        put32(&mut inode, 0x20, 0x0008_0000);
    }

    if !node.attrs.is_empty() {
        let data = xattr_block(&node.attrs)?;
        let block = layout.allocate(1)?[0].physical;
        write_at(image, block_offset(block), &data)?;
        put32(&mut inode, 0x68, block);
        total_blocks += 1;
    }

    put16(&mut inode, 0x00, file_type(&node.kind).0 | node.permissions);
    inode[0x02..0x04].copy_from_slice(&node.uid.to_le_bytes()[..2]);
    inode[0x04..0x08].copy_from_slice(&size.to_le_bytes()[..4]);
    inode[0x18..0x1a].copy_from_slice(&node.gid.to_le_bytes()[..2]);
    put16(&mut inode, 0x1a, record.links);
    put32(
        &mut inode,
        0x1c,
        u32::try_from(total_blocks * (BLOCK_BYTES / 512)).map_err(|_| BuildError::Space)?,
    );
    inode[0x28..0x64].copy_from_slice(&block_fork);
    inode[0x6c..0x70].copy_from_slice(&size.to_le_bytes()[4..]);
    inode[0x78..0x7a].copy_from_slice(&node.uid.to_le_bytes()[2..]);
    inode[0x7a..0x7c].copy_from_slice(&node.gid.to_le_bytes()[2..]);
    put16(&mut inode, 0x80, 32);
    put_mtime(&mut inode, node.modified)?;

    let table = layout.groups[inode_group].start + 3 + layout.descriptor_blocks;
    let offset = block_offset(table) + u64::from(inode_offset) * INODE_SIZE as u64;
    write_at(image, offset, &inode)
}

fn put_mtime(inode: &mut [u8], time: Timestamp) -> Result<(), BuildError> {
    // The base time is signed. The extra field carries two epoch bits.
    let [a, b, c, d, ..] = time.seconds.to_le_bytes();
    let low = [a, b, c, d];
    let base = i64::from(i32::from_le_bytes(low));
    let epoch = time
        .seconds
        .checked_sub(base)
        .and_then(|delta| u32::try_from(delta >> 32).ok())
        .filter(|epoch| *epoch <= 3)
        .ok_or(BuildError::Unsupported {
            detail: "modification time is out of range".into(),
        })?;
    inode[0x08..0x0c].copy_from_slice(&low);
    inode[0x0c..0x10].copy_from_slice(&low);
    inode[0x10..0x14].copy_from_slice(&low);
    let extra = epoch | (time.nanos << 2);
    put32(inode, 0x84, extra);
    put32(inode, 0x88, extra);
    put32(inode, 0x8c, extra);
    Ok(())
}

fn write_extents(
    layout: &mut Layout,
    image: &mut File,
    entries: &[Extent],
    block_fork: &mut [u8],
) -> Result<u32, BuildError> {
    if entries.len() <= ROOT_EXTENTS {
        extent_leaf(block_fork, ROOT_EXTENTS, entries)?;
        return Ok(0);
    }

    let mut written = 0;
    let mut depth = 0;
    let mut level = entries.to_vec();
    while level.len() > ROOT_EXTENTS {
        let mut parents = Vec::new();
        for entries in level.chunks(LEAF_EXTENTS) {
            let pointer = layout.allocate(1)?[0].physical;
            let mut leaf = [0; BLOCK_SIZE];
            if depth == 0 {
                extent_leaf(&mut leaf, LEAF_EXTENTS, entries)?;
            } else {
                extent_index(&mut leaf, LEAF_EXTENTS, entries, depth)?;
            }
            write_at(image, block_offset(pointer), &leaf)?;
            parents.push(Extent {
                logical: entries[0].logical,
                physical: pointer,
                blocks: 0,
            });
            written += 1;
        }
        level = parents;
        depth += 1;
    }
    extent_index(block_fork, ROOT_EXTENTS, &level, depth)?;
    Ok(written)
}

fn extent_index(
    out: &mut [u8],
    slots: usize,
    entries: &[Extent],
    depth: u16,
) -> Result<(), BuildError> {
    extent_header(out, entries.len(), slots, depth)?;
    for (index, entry) in entries.iter().enumerate() {
        let offset = EXTENT_HEADER_SIZE + index * EXTENT_ITEM_SIZE;
        put32(out, offset, entry.logical);
        put32(out, offset + 4, entry.physical);
    }
    Ok(())
}

fn write_file_ranges(
    image: &mut File,
    payloads: &mut File,
    ranges: &[DataRange],
    extents: &[Extent],
    buffer: &mut [u8],
    check: Check<'_>,
) -> Result<(), BuildError> {
    let mut mapped = extents.iter().peekable();
    for range in ranges {
        let mut cursor = range.offset;
        let end = cursor + range.length;
        while cursor < end {
            let extent = mapped.peek().ok_or(BuildError::Space)?;
            let start = block_offset(extent.logical);
            let extent_end = start + u64::from(extent.blocks) * BLOCK_BYTES;
            if extent_end <= cursor {
                mapped.next();
                continue;
            }
            let offset = cursor.checked_sub(start).ok_or(BuildError::Space)?;
            image.seek(SeekFrom::Start(block_offset(extent.physical) + offset))?;
            let count = end.min(extent_end) - cursor;
            copy_exact(payloads, image, count, buffer, &check)?;
            cursor += count;
        }
    }
    Ok(())
}

fn xattr_block(attrs: &BTreeMap<Vec<u8>, Vec<u8>>) -> Result<[u8; BLOCK_SIZE], BuildError> {
    let mut out = [0; BLOCK_SIZE];
    put32(&mut out, 0, 0xea02_0000);
    put32(&mut out, 4, 1);
    put32(&mut out, 8, 1);
    let mut entries = attrs
        .iter()
        .map(|(name, value)| {
            let (index, name) = xattr_name(name)?;
            Ok((index, name, value.as_slice()))
        })
        .collect::<Result<Vec<_>, BuildError>>()?;
    entries.sort_unstable_by(|a, b| (a.0, a.1.len(), a.1).cmp(&(b.0, b.1.len(), b.1)));
    let mut head = 32;
    let mut tail: usize = BLOCK_SIZE;
    let mut block_hash = 0_u32;
    let mut hashable = true;
    for (index, name, value) in entries {
        let entry_size = (16 + name.len()).next_multiple_of(4);
        let value_size = value.len().next_multiple_of(4);
        tail = tail
            .checked_sub(value_size)
            .filter(|tail| head + entry_size + 4 <= *tail)
            .ok_or_else(|| unsupported("extended attributes exceed one ext4 block"))?;
        out[head] = u8::try_from(name.len())?;
        out[head + 1] = index;
        put16(&mut out, head + 2, u16::try_from(tail)?);
        put32(&mut out, head + 8, u32::try_from(value.len())?);
        out[head + 16..head + 16 + name.len()].copy_from_slice(name);
        out[tail..tail + value.len()].copy_from_slice(value);

        let mut hash = 0_u32;
        for byte in name {
            hash = hash.rotate_left(5) ^ u32::from(*byte);
        }
        for word in out[tail..tail + value_size].as_chunks::<4>().0 {
            hash = hash.rotate_left(16) ^ u32::from_le_bytes(*word);
        }
        put32(&mut out, head + 12, hash);
        block_hash = block_hash.rotate_left(16) ^ hash;
        hashable &= hash != 0;
        head += entry_size;
    }
    if hashable {
        put32(&mut out, 12, block_hash);
    }
    Ok(out)
}

fn extent_header(out: &mut [u8], count: usize, slots: usize, depth: u16) -> Result<(), BuildError> {
    put16(out, 0, 0xf30a);
    put16(out, 2, u16::try_from(count)?);
    put16(out, 4, u16::try_from(slots)?);
    put16(out, 6, depth);
    Ok(())
}

fn extent_leaf(out: &mut [u8], slots: usize, entries: &[Extent]) -> Result<(), BuildError> {
    extent_header(out, entries.len(), slots, 0)?;
    for (index, extent) in entries.iter().enumerate() {
        let offset = EXTENT_HEADER_SIZE + index * EXTENT_ITEM_SIZE;
        put32(out, offset, extent.logical);
        put16(out, offset + 4, extent.blocks);
        put32(out, offset + 8, extent.physical);
    }
    Ok(())
}

fn directory_blocks(entries: &[DirEntry<'_>]) -> u32 {
    let mut blocks = 1;
    let mut used = 0;
    for entry in entries {
        let len = entry.length();
        if used + len > BLOCK_SIZE {
            blocks += 1;
            used = 0;
        }
        used += len;
    }
    blocks
}

fn write_directory(
    image: &mut File,
    extents: &[Extent],
    entries: &[DirEntry<'_>],
    check: &impl Fn() -> Result<(), BuildError>,
) -> Result<(), BuildError> {
    let mut blocks = extents
        .iter()
        .flat_map(|extent| extent.physical..extent.physical + u32::from(extent.blocks));
    let mut block = [0; BLOCK_SIZE];
    let mut offset = 0;
    let mut last = 0;
    for entry in entries {
        let length = entry.length();
        if offset + length > BLOCK_SIZE {
            check()?;
            put16(&mut block, last + 4, u16::try_from(BLOCK_SIZE - last)?);
            write_at(
                image,
                block_offset(blocks.next().ok_or(BuildError::Space)?),
                &block,
            )?;
            block.fill(0);
            offset = 0;
        }
        put32(&mut block, offset, entry.inode);
        put16(&mut block, offset + 4, u16::try_from(length)?);
        block[offset + 6] = u8::try_from(entry.name.len())?;
        block[offset + 7] = entry.kind;
        block[offset + 8..offset + 8 + entry.name.len()].copy_from_slice(entry.name);
        last = offset;
        offset += length;
    }
    put16(&mut block, last + 4, u16::try_from(BLOCK_SIZE - last)?);
    write_at(
        image,
        block_offset(blocks.next().ok_or(BuildError::Space)?),
        &block,
    )
}

fn block_offset(block: u32) -> u64 {
    u64::from(block) * BLOCK_BYTES
}

fn write_at(file: &mut File, offset: u64, data: &[u8]) -> Result<(), BuildError> {
    file.seek(SeekFrom::Start(offset))?;
    file.write_all(data)?;
    Ok(())
}

fn put16(bytes: &mut [u8], offset: usize, value: u16) {
    bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn put32(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

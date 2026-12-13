use std::collections::{btree_map::Entry, BTreeMap};
use std::io::{BufReader, Read};

use crate::{BuildError, Limits};

pub(crate) const TAR_BLOCK: usize = 512;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Timestamp {
    pub(crate) seconds: i64,
    pub(crate) nanos: u32,
}

impl Timestamp {
    fn parse(value: &[u8]) -> Result<Self, BuildError> {
        let negative = value.starts_with(b"-");
        let value = value.strip_prefix(b"-").unwrap_or(value);
        let split = value.iter().position(|byte| *byte == b'.');
        let (whole, fraction) =
            split.map_or((value, None), |i| (&value[..i], Some(&value[i + 1..])));
        let seconds = i64::try_from(number(whole)?)
            .map_err(|_| unsupported("modification time is out of range"))?;
        let nanos = if let Some(fraction) = fraction {
            let digits = u32::try_from(fraction.len())?;
            if !(1..=9).contains(&digits) {
                return Err(unsupported("invalid modification time precision"));
            }
            u32::try_from(number(fraction)?)? * 10_u32.pow(9 - digits)
        } else {
            0
        };
        match (negative, nanos) {
            (false, _) => Ok(Self { seconds, nanos }),
            (true, 0) => Ok(Self {
                seconds: -seconds,
                nanos,
            }),
            (true, _) => Ok(Self {
                seconds: -seconds - 1,
                nanos: 1_000_000_000 - nanos,
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DataRange {
    pub(crate) offset: u64,
    pub(crate) length: u64,
}

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Extended {
    pub(crate) path: Option<Vec<u8>>,
    pub(crate) link: Option<Vec<u8>>,
    pub(crate) uid: Option<u64>,
    pub(crate) gid: Option<u64>,
    pub(crate) modified: Option<Timestamp>,
    pub(crate) size: Option<u64>,
    pub(crate) attrs: BTreeMap<Vec<u8>, Vec<u8>>,
    pub(crate) sparse: Sparse,
}

pub(crate) struct Budget<'a> {
    pub(crate) limits: &'a Limits,
    remaining: u64,
}

impl<'a> Budget<'a> {
    pub(crate) fn new(limits: &'a Limits) -> Self {
        Self {
            limits,
            remaining: limits.archive_metadata_bytes,
        }
    }

    pub(crate) fn charge(&mut self, bytes: u64) -> Result<(), BuildError> {
        let entry = self.limits.archive_metadata_entry_bytes as u64;
        if bytes > entry {
            return Err(BuildError::Limit {
                resource: "archive metadata entry bytes",
                limit: entry,
            });
        }
        self.remaining = self.remaining.checked_sub(bytes).ok_or(BuildError::Limit {
            resource: "archive metadata bytes",
            limit: self.limits.archive_metadata_bytes,
        })?;
        Ok(())
    }
}

impl Extended {
    pub(crate) fn read(
        &mut self,
        header: &tar::Header,
        reader: &mut impl Read,
        budget: &mut Budget<'_>,
        buffer: &mut [u8],
        check: &impl Fn() -> Result<(), BuildError>,
    ) -> Result<(), BuildError> {
        let size = header.entry_size()?;
        budget.charge(size)?;
        let kind = header.entry_type();
        if kind.is_pax_local_extensions() {
            let reader = BufReader::with_capacity(buffer.len(), reader.take(size));
            return self.read_pax(reader, size, buffer.len(), check);
        }

        let mut bytes = vec![0; usize::try_from(size)?];
        read_bounded(reader, &mut bytes, buffer.len(), check)?;
        if bytes.last() == Some(&0) {
            bytes.pop();
        }
        if kind.is_gnu_longname() {
            assign(&mut self.path, bytes)
        } else {
            assign(&mut self.link, bytes)
        }
    }

    fn read_pax(
        &mut self,
        mut reader: impl Read,
        mut remaining: u64,
        buffer_size: usize,
        check: &impl Fn() -> Result<(), BuildError>,
    ) -> Result<(), BuildError> {
        let mut record = Vec::new();
        while remaining != 0 {
            check()?;
            let (length, prefix) = pax_length(&mut reader)?;
            let record_size = length
                .checked_sub(prefix)
                .filter(|size| *size != 0)
                .filter(|_| length <= remaining)
                .ok_or_else(|| unsupported("invalid archive extension length"))?;
            record.resize(usize::try_from(record_size)?, 0);
            read_bounded(&mut reader, &mut record, buffer_size, check)?;
            let value = record
                .strip_suffix(b"\n")
                .ok_or_else(|| unsupported("invalid archive extension ending"))?;
            let eq = value
                .iter()
                .position(|byte| *byte == b'=')
                .filter(|eq| *eq > 0)
                .ok_or_else(|| unsupported("invalid archive extension record"))?;
            self.read_record(&value[..eq], &value[eq + 1..])?;
            remaining -= length;
        }
        Ok(())
    }

    fn read_record(&mut self, key: &[u8], value: &[u8]) -> Result<(), BuildError> {
        match key {
            b"path" | b"GNU.sparse.name" => assign(&mut self.path, value.to_vec()),
            b"linkpath" => assign(&mut self.link, value.to_vec()),
            b"uid" => assign(&mut self.uid, number(value)?),
            b"gid" => assign(&mut self.gid, number(value)?),
            b"size" => assign(&mut self.size, number(value)?),
            b"mtime" => assign(&mut self.modified, Timestamp::parse(value)?),
            b"atime" | b"ctime" | b"uname" | b"gname" => Ok(()),
            _ if key.starts_with(b"GNU.sparse.") => self.sparse.read_record(&key[11..], value),
            _ if key.starts_with(b"SCHILY.xattr.") => self.attribute(&key[13..], value),
            _ => Err(unsupported("archive extension key")),
        }
    }

    fn attribute(&mut self, name: &[u8], value: &[u8]) -> Result<(), BuildError> {
        xattr_name(name)?;
        if name == b"security.capability" {
            validate_capability(value)?;
        }
        let value = if matches!(
            name,
            b"system.posix_acl_access" | b"system.posix_acl_default"
        ) {
            ext4_acl(value)?
        } else {
            value.to_vec()
        };
        match self.attrs.entry(name.to_vec()) {
            Entry::Vacant(entry) => {
                entry.insert(value);
            }
            Entry::Occupied(entry) if entry.get() == &value => (),
            Entry::Occupied(_) => return Err(unsupported("conflicting extended attribute values")),
        }
        Ok(())
    }
}

fn pax_length(reader: &mut impl Read) -> Result<(u64, u64), BuildError> {
    let mut digits = [0; 20];
    let mut byte = [0];
    for index in 0..=digits.len() {
        reader.read_exact(&mut byte)?;
        if byte[0] == b' ' {
            return Ok((number(&digits[..index])?, index as u64 + 1));
        }
        if !byte[0].is_ascii_digit() {
            break;
        }
        *digits
            .get_mut(index)
            .ok_or_else(|| unsupported("archive extension length is too long"))? = byte[0];
    }
    Err(unsupported("invalid archive extension length"))
}

pub(crate) fn xattr_name(name: &[u8]) -> Result<(u8, &[u8]), BuildError> {
    if name.len() > 255 || name.contains(&0) {
        return Err(unsupported("invalid extended attribute name"));
    }
    match name {
        b"system.posix_acl_access" => return Ok((2, b"")),
        b"system.posix_acl_default" => return Ok((3, b"")),
        _ => (),
    }
    let namespaces: &[(&[u8], u8)] = &[
        (b"user.", 1),
        (b"trusted.", 4),
        (b"security.", 6),
        (b"system.", 7),
    ];
    namespaces
        .iter()
        .find_map(|(prefix, index)| {
            name.strip_prefix(*prefix)
                .filter(|name| !name.is_empty())
                .map(|name| (*index, name))
        })
        .ok_or_else(|| unsupported("extended attribute namespace"))
}

fn ext4_acl(value: &[u8]) -> Result<Vec<u8>, BuildError> {
    // The Linux attribute uses a fixed width. Ext4 omits IDs from base entries.
    let invalid = || unsupported("invalid Linux access control list");
    let records = value
        .strip_prefix(&2_u32.to_le_bytes())
        .ok_or_else(invalid)?;
    if records.len() % 8 != 0 {
        return Err(invalid());
    }
    let mut result = 1_u32.to_le_bytes().to_vec();
    let mut previous_tag = 0;
    let mut previous_id = 0;
    let mut base_entries = 0;
    let mut named_entries = false;
    for entry in records.as_chunks::<8>().0 {
        let tag = u16::from_le_bytes([entry[0], entry[1]]);
        let perms = u16::from_le_bytes([entry[2], entry[3]]);
        let id = u32::from_le_bytes(entry[4..].try_into().map_err(|_| invalid())?);
        if perms > 7 || tag < previous_tag {
            return Err(invalid());
        }
        match tag {
            1 | 4 | 16 | 32 if id == u32::MAX && tag != previous_tag => {
                base_entries |= tag;
                result.extend_from_slice(&entry[..4]);
            }
            2 | 8 if id != u32::MAX && (tag != previous_tag || id > previous_id) => {
                named_entries = true;
                result.extend_from_slice(entry);
            }
            _ => return Err(invalid()),
        }
        previous_tag = tag;
        previous_id = id;
    }
    if base_entries & (1 | 4 | 32) != (1 | 4 | 32) || (named_entries && base_entries & 16 == 0) {
        return Err(invalid());
    }
    Ok(result)
}

fn validate_capability(value: &[u8]) -> Result<(), BuildError> {
    let invalid = || unsupported("invalid Linux file capability encoding");
    let header = u32::from_le_bytes(
        value
            .get(..4)
            .ok_or_else(invalid)?
            .try_into()
            .map_err(|_| invalid())?,
    );
    let size = match header & !1 {
        0x0100_0000 => 12,
        0x0200_0000 => 20,
        0x0300_0000 => 24,
        _ => return Err(invalid()),
    };
    if value.len() != size {
        return Err(invalid());
    }
    Ok(())
}

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Sparse {
    size: Option<u64>,
    major: Option<u64>,
    minor: Option<u64>,
    count: Option<u64>,
    map: Option<Vec<DataRange>>,
    paired: Vec<DataRange>,
    offset: Option<u64>,
}

impl Sparse {
    fn read_record(&mut self, key: &[u8], value: &[u8]) -> Result<(), BuildError> {
        match key {
            b"size" | b"realsize" => assign(&mut self.size, number(value)?),
            b"major" => assign(&mut self.major, number(value)?),
            b"minor" => assign(&mut self.minor, number(value)?),
            b"numblocks" => assign(&mut self.count, number(value)?),
            b"offset" if self.offset.is_none() => {
                self.offset = Some(number(value)?);
                Ok(())
            }
            b"numbytes" => {
                let offset = self
                    .offset
                    .take()
                    .ok_or_else(|| unsupported("missing sparse offset"))?;
                self.paired.push(DataRange {
                    offset,
                    length: number(value)?,
                });
                Ok(())
            }
            b"map" if self.map.is_none() => {
                let mut fields = value.split(|byte| *byte == b',');
                let mut ranges = Vec::new();
                while let Some(offset) = fields.next() {
                    let length = fields
                        .next()
                        .ok_or_else(|| unsupported("incomplete sparse map"))?;
                    ranges.push(DataRange {
                        offset: number(offset)?,
                        length: number(length)?,
                    });
                }
                self.map = Some(ranges);
                Ok(())
            }
            _ => Err(unsupported("sparse archive extension key or duplicate")),
        }
    }

    pub(crate) fn is_present(&self) -> bool {
        self != &Self::default()
    }

    pub(crate) fn read_map(
        self,
        reader: &mut impl Read,
        budget: &mut Budget<'_>,
        buffer_size: usize,
        check: &impl Fn() -> Result<(), BuildError>,
    ) -> Result<(u64, Vec<DataRange>, u64), BuildError> {
        let size = self
            .size
            .ok_or_else(|| unsupported("missing sparse logical size"))?;
        match (self.major, self.minor) {
            (Some(1), Some(0))
                if self.map.is_none()
                    && self.paired.is_empty()
                    && self.offset.is_none()
                    && self.count.is_none() =>
            {
                let (ranges, bytes) = read_inline_map(reader, budget, buffer_size, check)?;
                Ok((size, ranges, bytes))
            }
            (None, None) | (Some(0), Some(0 | 1)) if self.offset.is_none() => {
                let ranges = match self.map {
                    None => self.paired,
                    Some(map) if self.paired.is_empty() => map,
                    Some(_) => return Err(unsupported("conflicting sparse maps")),
                };
                if self.count.is_none_or(|count| count != ranges.len() as u64) {
                    return Err(unsupported("sparse range count mismatch"));
                }
                Ok((size, ranges, 0))
            }
            _ => Err(unsupported("unsupported sparse archive format")),
        }
    }
}

fn read_inline_map(
    reader: &mut impl Read,
    budget: &mut Budget<'_>,
    buffer_size: usize,
    check: &impl Fn() -> Result<(), BuildError>,
) -> Result<(Vec<DataRange>, u64), BuildError> {
    let mut map = InlineMap {
        input: reader,
        block: [0; TAR_BLOCK],
        position: TAR_BLOCK,
        consumed: 0,
        buffer_size,
    };
    let count = map.number(budget, check)?;
    let mut ranges = Vec::new();
    for _ in 0..count {
        ranges.push(DataRange {
            offset: map.number(budget, check)?,
            length: map.number(budget, check)?,
        });
    }
    if map.block[map.position..].iter().any(|byte| *byte != 0) {
        return Err(unsupported("nonzero padding after sparse map"));
    }
    Ok((ranges, map.consumed))
}

struct InlineMap<'a, R> {
    input: &'a mut R,
    block: [u8; TAR_BLOCK],
    position: usize,
    consumed: u64,
    buffer_size: usize,
}

impl<R: Read> InlineMap<'_, R> {
    fn number(
        &mut self,
        budget: &mut Budget<'_>,
        check: &impl Fn() -> Result<(), BuildError>,
    ) -> Result<u64, BuildError> {
        let mut value = [0; 20];
        let mut len = 0;
        loop {
            if self.position == TAR_BLOCK {
                check()?;
                self.consumed += TAR_BLOCK as u64;
                if self.consumed > budget.limits.archive_metadata_entry_bytes as u64 {
                    return Err(BuildError::Limit {
                        resource: "archive metadata entry bytes",
                        limit: budget.limits.archive_metadata_entry_bytes as u64,
                    });
                }
                budget.charge(TAR_BLOCK as u64)?;
                read_bounded(self.input, &mut self.block, self.buffer_size, check)?;
                self.position = 0;
            }
            let byte = self.block[self.position];
            self.position += 1;
            if byte == b'\n' {
                return number(&value[..len]);
            }
            *value
                .get_mut(len)
                .ok_or_else(|| unsupported("sparse number is too long"))? = byte;
            len += 1;
        }
    }
}

pub(crate) fn read_bounded(
    reader: &mut impl Read,
    bytes: &mut [u8],
    limit: usize,
    check: &impl Fn() -> Result<(), BuildError>,
) -> Result<(), BuildError> {
    for chunk in bytes.chunks_mut(limit) {
        check()?;
        reader.read_exact(chunk)?;
    }
    Ok(())
}

pub(crate) fn verify_ranges(
    size: u64,
    stored: u64,
    ranges: &mut Vec<DataRange>,
) -> Result<(), BuildError> {
    let mut end = 0;
    let mut total = 0_u64;
    for range in ranges.iter() {
        let next = range
            .offset
            .checked_add(range.length)
            .filter(|next| *next <= size);
        if range.offset < end || next.is_none() || (range.length == 0 && range.offset != size) {
            return Err(unsupported("invalid or overlapping sparse ranges"));
        }
        end = next.ok_or_else(|| unsupported("invalid sparse range"))?;
        total = total
            .checked_add(range.length)
            .ok_or_else(|| unsupported("sparse payload size overflow"))?;
    }
    if total != stored {
        return Err(unsupported("sparse payload size mismatch"));
    }
    ranges.retain(|range| range.length > 0);
    Ok(())
}

fn assign<T: PartialEq>(target: &mut Option<T>, value: T) -> Result<(), BuildError> {
    if target.as_ref().is_some_and(|old| *old != value) {
        return Err(unsupported("conflicting archive extensions"));
    }
    *target = Some(value);
    Ok(())
}

fn number(bytes: &[u8]) -> Result<u64, BuildError> {
    if bytes.is_empty() || !bytes.iter().all(u8::is_ascii_digit) {
        return Err(unsupported("invalid numeric archive extension"));
    }
    std::str::from_utf8(bytes)
        .ok()
        .and_then(|text| text.parse().ok())
        .ok_or_else(|| unsupported("archive number is out of range"))
}

pub(crate) fn unsupported(detail: &str) -> BuildError {
    BuildError::Unsupported {
        detail: detail.into(),
    }
}

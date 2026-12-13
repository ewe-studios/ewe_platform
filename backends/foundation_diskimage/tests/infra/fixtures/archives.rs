use std::io::{self, Read};

use tar::{Builder, EntryType, Header};

pub const OWNER: u32 = 73_921;
pub const GROUP: u32 = 128_301;

pub struct Archive {
    tar: Builder<Vec<u8>>,
}

impl Archive {
    pub fn new() -> Self {
        Self {
            tar: Builder::new(Vec::new()),
        }
    }

    pub fn pax(&mut self, entries: &[(&str, &[u8])]) -> &mut Self {
        let entries = entries.iter().map(|&(key, value)| (key, value));
        self.tar.append_pax_extensions(entries).unwrap();
        self
    }

    pub fn old_sparse(&mut self, size: u64, ranges: &[(u64, &[u8])]) -> &mut Self {
        let mut header = Header::new_gnu();
        header.set_entry_type(EntryType::GNUSparse);
        header.set_path("sparse").unwrap();
        header.set_mode(0o644);
        header.set_uid(OWNER.into());
        header.set_gid(GROUP.into());
        header.set_size(ranges.iter().map(|(_, data)| data.len() as u64).sum());
        let gnu = header.as_gnu_mut().unwrap();
        gnu.set_real_size(size);
        for (slot, (offset, bytes)) in gnu.sparse.iter_mut().zip(ranges) {
            slot.set_offset(*offset);
            slot.set_length(bytes.len() as u64);
        }
        header.set_cksum();
        self.tar
            .append(
                &header,
                ranges
                    .iter()
                    .flat_map(|(_, bytes)| bytes.iter().copied())
                    .collect::<Vec<_>>()
                    .as_slice(),
            )
            .unwrap();
        self
    }

    pub fn file(&mut self, name: &[u8], bytes: &[u8]) -> &mut Self {
        self.regular(name, bytes.len() as u64, bytes)
    }

    pub fn regular(&mut self, name: &[u8], size: u64, contents: impl Read) -> &mut Self {
        self.append(name, EntryType::Regular, size, contents, None)
    }

    pub fn symlink(&mut self, name: &[u8], target: &[u8]) -> &mut Self {
        self.append(name, EntryType::Symlink, 0, io::empty(), Some(target))
    }

    pub fn link(&mut self, name: &[u8], target: &[u8]) -> &mut Self {
        self.append(name, EntryType::Link, 0, io::empty(), Some(target))
    }

    pub fn device(&mut self, name: &[u8]) -> &mut Self {
        self.append(name, EntryType::Char, 0, io::empty(), None)
    }

    fn append(
        &mut self,
        name: &[u8],
        kind: EntryType,
        size: u64,
        contents: impl Read,
        target: Option<&[u8]>,
    ) -> &mut Self {
        let mut header = Header::new_ustar();
        let fields = header.as_ustar_mut().unwrap();
        fields.name[..name.len()].copy_from_slice(name);
        if let Some(target) = target {
            fields.linkname[..target.len()].copy_from_slice(target);
        }
        header.set_entry_type(kind);
        header.set_mode(0o2751);
        header.set_uid(OWNER.into());
        header.set_gid(GROUP.into());
        header.set_mtime(1_650_000_000);
        header.set_size(size);
        if kind == EntryType::Char {
            header.set_device_major(0xabc).unwrap();
            header.set_device_minor(0x12345).unwrap();
        }
        header.set_cksum();
        self.tar.append(&header, contents).unwrap();
        self
    }

    pub fn finish(self) -> Vec<u8> {
        self.tar.into_inner().unwrap()
    }
}

pub struct ShortReads {
    pub bytes: io::Cursor<Vec<u8>>,
    pub largest_request: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

impl Read for ShortReads {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        self.largest_request
            .fetch_max(out.len(), std::sync::atomic::Ordering::Relaxed);
        let count = out.len().min(223);
        self.bytes.read(&mut out[..count])
    }
}

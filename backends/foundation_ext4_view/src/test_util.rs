// Copyright 2025 Google LLC
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// https://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or https://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

// In addition to being used as a regular module in lib.rs, this module
// is used in `tests` via the `include!` macro.

use super::Ext4;
use crate::checksum::Checksum;
use crate::dir_entry::DirEntryName;
use crate::dir_entry_hash::HashAlg;
use crate::features::{CompatibleFeatures, IncompatibleFeatures};
use crate::inode::{InodeFlags, InodeMode};
use std::sync::OnceLock;

const JOURNAL_MAGIC: u32 = 0xc03b_3998;
const FILE_TYPE_REG: u8 = 1;
const FILE_TYPE_DIR: u8 = 2;
const FILE_TYPE_SYMLINK: u8 = 7;

type LeafEntry = (u32, u8, Vec<u8>);
type LeafBlock = (u32, Vec<LeafEntry>);

struct HtreeSpec<'a> {
    block_size: usize,
    dir_inode: u32,
    parent_inode: u32,
    target_inode: u32,
    prefix: &'a str,
    count: usize,
    hash_seed: &'a [u32; 4],
}

/// Load test disk bytes by fixture name.
///
/// Synthesizes the standard ext4 test images in memory when the compressed
/// fixture files are not present in `test_data/`.
pub(crate) fn load_compressed_data(name: &str) -> Vec<u8> {
    match name {
        "test_disk1.bin.zst" => {
            static DISK1: OnceLock<Vec<u8>> = OnceLock::new();
            DISK1.get_or_init(build_test_disk1).clone()
        }
        "test_disk_4k_block_journal.bin.zst" => {
            static JOURNAL_DISK: OnceLock<Vec<u8>> = OnceLock::new();
            JOURNAL_DISK
                .get_or_init(build_test_disk_4k_block_journal)
                .clone()
        }
        _ => {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("test_data")
                .join(name);
            let output = std::process::Command::new("zstd")
                .args(["--decompress", "--stdout"])
                .arg(&path)
                .output()
                .unwrap();
            assert!(output.status.success());
            output.stdout
        }
    }
}

/// Decompress or synthesize a test disk image, then load it into an `Ext4`.
pub(crate) fn load_compressed_filesystem(name: &str) -> Ext4 {
    let bytes = load_compressed_data(name);
    Ext4::load(Box::new(bytes)).unwrap()
}

pub(crate) fn load_test_disk1() -> Ext4 {
    load_compressed_filesystem("test_disk1.bin.zst")
}

fn to_u64(val: usize) -> u64 {
    u64::try_from(val).unwrap()
}

fn write_u16le(buf: &mut [u8], offset: usize, val: u16) {
    buf[offset..offset + 2].copy_from_slice(&val.to_le_bytes());
}

fn write_u32le(buf: &mut [u8], offset: usize, val: u32) {
    buf[offset..offset + 4].copy_from_slice(&val.to_le_bytes());
}

fn write_u32be(buf: &mut [u8], offset: usize, val: u32) {
    buf[offset..offset + 4].copy_from_slice(&val.to_be_bytes());
}

fn make_extent_inline(entries: &[(u32, u16, u64)]) -> [u8; 60] {
    let mut inline = [0u8; 60];
    write_u16le(&mut inline, 0, 0xf30a);
    write_u16le(&mut inline, 2, u16::try_from(entries.len()).unwrap());
    write_u16le(&mut inline, 4, 4);
    write_u16le(&mut inline, 6, 0);
    for (i, &(file_block, num_blocks, start_block)) in entries.iter().enumerate() {
        let off = 12 + i * 12;
        write_u32le(&mut inline, off, file_block);
        write_u16le(&mut inline, off + 4, num_blocks);
        write_u16le(
            &mut inline,
            off + 6,
            u16::try_from(start_block >> 32).unwrap(),
        );
        write_u32le(
            &mut inline,
            off + 8,
            u32::try_from(start_block & 0xffff_ffff).unwrap(),
        );
    }
    inline
}

fn write_inode(
    img: &mut [u8],
    inode_table_byte: usize,
    inode_num: u32,
    mode: u16,
    size: u64,
    flags: u32,
    inline_data: &[u8; 60],
) {
    let off = inode_table_byte + usize::try_from(inode_num - 1).unwrap() * 128;
    let slot = &mut img[off..off + 128];
    write_u16le(slot, 0x00, mode);
    write_u32le(slot, 0x04, u32::try_from(size & 0xffff_ffff).unwrap());
    write_u32le(slot, 0x20, flags);
    slot[0x28..0x64].copy_from_slice(inline_data);
    write_u32le(slot, 0x6c, u32::try_from(size >> 32).unwrap());
}

fn write_dir_block(block: &mut [u8], entries: &[(u32, u8, &[u8])]) {
    let block_len = block.len();
    let mut off = 0usize;
    for (i, &(inode, file_type, name)) in entries.iter().enumerate() {
        let min_len = (8 + name.len()).div_ceil(4) * 4;
        let rec_len = if i + 1 == entries.len() {
            block_len - off
        } else {
            min_len
        };
        write_u32le(block, off, inode);
        write_u16le(block, off + 4, u16::try_from(rec_len).unwrap());
        block[off + 6] = u8::try_from(name.len()).unwrap();
        block[off + 7] = file_type;
        block[off + 8..off + 8 + name.len()].copy_from_slice(name);
        off += rec_len;
    }
}

fn write_htree_dir(img: &mut [u8], next_block: &mut usize, spec: &HtreeSpec<'_>) -> (u64, u16) {
    let block_size = spec.block_size;
    let mut items: Vec<(u32, String)> = (0..spec.count)
        .map(|i| {
            let name = format!("{}{i:04}", spec.prefix);
            let h = HashAlg::HalfMd4.hash(
                DirEntryName::try_from(name.as_str()).unwrap(),
                spec.hash_seed,
            );
            (h, name)
        })
        .collect();
    items.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    // Group sorted entries into leaf blocks without splitting equal hashes.
    let mut leaves: Vec<LeafBlock> = Vec::new();
    let mut idx = 0usize;
    while idx < items.len() {
        let start_hash = items[idx].0;
        let mut end = (idx + 56).min(items.len());
        while end < items.len() && end - idx < 64 && items[end].0 == items[end - 1].0 {
            end += 1;
        }
        let entries = items[idx..end]
            .iter()
            .map(|(_, name)| (spec.target_inode, FILE_TYPE_REG, name.as_bytes().to_vec()))
            .collect();
        leaves.push((start_hash, entries));
        idx = end;
    }

    let max_root_entries = (block_size - 0x20) / 8;
    let max_inner_entries = (block_size - 0x8) / 8;
    let depth = usize::from(leaves.len() > max_root_entries);
    let inner_count = if depth == 0 {
        0
    } else {
        leaves.len().div_ceil(max_inner_entries)
    };

    let start_fs_block = *next_block;
    let total_blocks = 1 + inner_count + leaves.len();
    *next_block += total_blocks;

    // Write root block (relative block 0).
    let root_off = start_fs_block * block_size;
    let root = &mut img[root_off..root_off + block_size];
    write_u32le(root, 0, spec.dir_inode);
    write_u16le(root, 4, 12);
    root[6] = 1;
    root[7] = FILE_TYPE_DIR;
    root[8] = b'.';
    write_u32le(root, 12, spec.parent_inode);
    write_u16le(root, 16, u16::try_from(block_size - 12).unwrap());
    root[18] = 2;
    root[19] = FILE_TYPE_DIR;
    root[20..22].copy_from_slice(b"..");
    root[0x1c] = 1; // HalfMd4
    root[0x1d] = 8;
    root[0x1e] = u8::try_from(depth).unwrap();

    if depth == 0 {
        write_u16le(root, 0x20, u16::try_from(max_root_entries).unwrap());
        write_u16le(root, 0x22, u16::try_from(leaves.len()).unwrap());
        write_u32le(root, 0x24, 1);
        for (i, (hash, _)) in leaves.iter().enumerate().skip(1) {
            let off = 0x20 + i * 8;
            write_u32le(root, off, *hash);
            write_u32le(root, off + 4, u32::try_from(1 + i).unwrap());
        }
    } else {
        write_u16le(root, 0x20, u16::try_from(max_root_entries).unwrap());
        write_u16le(root, 0x22, u16::try_from(inner_count).unwrap());
        write_u32le(root, 0x24, 1);
        for g in 1..inner_count {
            let first_leaf = g * max_inner_entries;
            let off = 0x20 + g * 8;
            write_u32le(root, off, leaves[first_leaf].0);
            write_u32le(root, off + 4, u32::try_from(1 + g).unwrap());
        }

        // Write intermediate internal blocks (relative blocks 1..=inner_count).
        for g in 0..inner_count {
            let leaf_start = g * max_inner_entries;
            let leaf_end = (leaf_start + max_inner_entries).min(leaves.len());
            let inner_off = (start_fs_block + 1 + g) * block_size;
            let inner = &mut img[inner_off..inner_off + block_size];
            // Fake directory entry so ReadDir skips this internal htree block.
            write_u32le(inner, 0, 0);
            write_u16le(inner, 4, u16::try_from(block_size).unwrap());
            write_u16le(inner, 0x8, u16::try_from(max_inner_entries).unwrap());
            write_u16le(inner, 0xa, u16::try_from(leaf_end - leaf_start).unwrap());
            write_u32le(
                inner,
                0xc,
                u32::try_from(1 + inner_count + leaf_start).unwrap(),
            );
            for (j, leaf_idx) in (leaf_start..leaf_end).enumerate().skip(1) {
                let off = 0x8 + j * 8;
                write_u32le(inner, off, leaves[leaf_idx].0);
                write_u32le(
                    inner,
                    off + 4,
                    u32::try_from(1 + inner_count + leaf_idx).unwrap(),
                );
            }
        }
    }

    // Write leaf blocks.
    for (i, (_, entries)) in leaves.iter().enumerate() {
        let leaf_off = (start_fs_block + 1 + inner_count + i) * block_size;
        let leaf_refs: Vec<(u32, u8, &[u8])> = entries
            .iter()
            .map(|(ino, ft, name)| (*ino, *ft, name.as_slice()))
            .collect();
        write_dir_block(&mut img[leaf_off..leaf_off + block_size], &leaf_refs);
    }

    (to_u64(start_fs_block), u16::try_from(total_blocks).unwrap())
}

fn build_test_disk1() -> Vec<u8> {
    const BLOCK_SIZE: usize = 1024;
    const NUM_BLOCKS: usize = 4096;
    const INODES_PER_GROUP: u32 = 16384;
    const INODE_TABLE_FIRST_BLOCK: u32 = 3;
    const HASH_SEED: [u32; 4] = [1, 2, 3, 4];

    let mut img = vec![0u8; NUM_BLOCKS * BLOCK_SIZE];

    // Superblock at byte offset 1024 (block 1).
    let sb = &mut img[1024..2048];
    write_u32le(sb, 0x00, INODES_PER_GROUP);
    write_u32le(sb, 0x04, u32::try_from(NUM_BLOCKS).unwrap());
    write_u32le(sb, 0x14, 1); // s_first_data_block
    write_u32le(sb, 0x18, 0); // s_log_block_size -> 1024
    write_u32le(sb, 0x20, 32768); // s_blocks_per_group
    write_u32le(sb, 0x28, INODES_PER_GROUP);
    write_u16le(sb, 0x38, 0xef53);
    write_u16le(sb, 0x58, 128); // s_inode_size
    let incompat = IncompatibleFeatures::FILE_TYPE_IN_DIR_ENTRY
        | IncompatibleFeatures::EXTENTS
        | IncompatibleFeatures::IS_64BIT;
    write_u32le(sb, 0x60, incompat.bits());
    sb[0x68..0x78].copy_from_slice(&[0x11; 16]);
    for (i, seed) in HASH_SEED.iter().enumerate() {
        write_u32le(sb, 0xec + i * 4, *seed);
    }
    write_u16le(sb, 0xfe, 64); // s_desc_size

    // Block group descriptor 0 at block 2 (byte offset 2048).
    write_u32le(&mut img[2048..2112], 0x08, INODE_TABLE_FIRST_BLOCK);

    let inode_table_byte = usize::try_from(INODE_TABLE_FIRST_BLOCK).unwrap() * BLOCK_SIZE;
    // Inode table spans blocks 3..2051.
    let mut next_block: usize = 2051;

    let dir_mode = (InodeMode::S_IFDIR | InodeMode::S_IRUSR | InodeMode::S_IXUSR).bits();
    let reg_mode = (InodeMode::S_IFREG | InodeMode::S_IRUSR).bits();
    let lnk_mode =
        (InodeMode::S_IFLNK | InodeMode::S_IRUSR | InodeMode::S_IWUSR | InodeMode::S_IXUSR).bits();
    let ext_flag = InodeFlags::EXTENTS.bits();
    let htree_flags = (InodeFlags::EXTENTS | InodeFlags::DIRECTORY_HTREE).bits();

    // Allocate fixed data blocks.
    let b_root = next_block;
    next_block += 1;
    let b_empty_dir = next_block;
    next_block += 1;
    let b_small_file = next_block;
    next_block += 1;
    let b_dir1 = next_block;
    next_block += 1;
    let b_dir2 = next_block;
    next_block += 1;
    let b_holes = next_block;
    next_block += 4;

    // Root directory (inode 2).
    write_dir_block(
        &mut img[b_root * BLOCK_SIZE..(b_root + 1) * BLOCK_SIZE],
        &[
            (2, FILE_TYPE_DIR, b"."),
            (2, FILE_TYPE_DIR, b".."),
            (12, FILE_TYPE_REG, b"empty_file"),
            (13, FILE_TYPE_DIR, b"empty_dir"),
            (14, FILE_TYPE_REG, b"small_file"),
            (15, FILE_TYPE_SYMLINK, b"sym_simple"),
            (16, FILE_TYPE_DIR, b"dir1"),
            (18, FILE_TYPE_SYMLINK, b"sym_long"),
            (19, FILE_TYPE_SYMLINK, b"sym_loop_a"),
            (20, FILE_TYPE_SYMLINK, b"sym_loop_b"),
            (21, FILE_TYPE_REG, b"holes"),
            (22, FILE_TYPE_DIR, b"medium_dir"),
            (23, FILE_TYPE_DIR, b"big_dir"),
        ],
    );
    write_inode(
        &mut img,
        inode_table_byte,
        2,
        dir_mode,
        to_u64(BLOCK_SIZE),
        ext_flag,
        &make_extent_inline(&[(0, 1, to_u64(b_root))]),
    );

    // /empty_file (inode 12).
    write_inode(
        &mut img,
        inode_table_byte,
        12,
        reg_mode,
        0,
        ext_flag,
        &make_extent_inline(&[]),
    );

    // /empty_dir (inode 13).
    write_dir_block(
        &mut img[b_empty_dir * BLOCK_SIZE..(b_empty_dir + 1) * BLOCK_SIZE],
        &[(13, FILE_TYPE_DIR, b"."), (2, FILE_TYPE_DIR, b"..")],
    );
    write_inode(
        &mut img,
        inode_table_byte,
        13,
        dir_mode,
        to_u64(BLOCK_SIZE),
        ext_flag,
        &make_extent_inline(&[(0, 1, to_u64(b_empty_dir))]),
    );

    // /small_file (inode 14).
    let small_contents = b"hello, world!";
    img[b_small_file * BLOCK_SIZE..b_small_file * BLOCK_SIZE + small_contents.len()]
        .copy_from_slice(small_contents);
    write_inode(
        &mut img,
        inode_table_byte,
        14,
        reg_mode,
        to_u64(small_contents.len()),
        ext_flag,
        &make_extent_inline(&[(0, 1, to_u64(b_small_file))]),
    );

    // /sym_simple -> /empty_file (inode 15).
    let mut inline_sym = [0u8; 60];
    inline_sym[..11].copy_from_slice(b"/empty_file");
    write_inode(&mut img, inode_table_byte, 15, lnk_mode, 11, 0, &inline_sym);

    // /dir1 (inode 16) and /dir1/dir2 (inode 17).
    write_dir_block(
        &mut img[b_dir1 * BLOCK_SIZE..(b_dir1 + 1) * BLOCK_SIZE],
        &[
            (16, FILE_TYPE_DIR, b"."),
            (2, FILE_TYPE_DIR, b".."),
            (17, FILE_TYPE_DIR, b"dir2"),
        ],
    );
    write_inode(
        &mut img,
        inode_table_byte,
        16,
        dir_mode,
        to_u64(BLOCK_SIZE),
        ext_flag,
        &make_extent_inline(&[(0, 1, to_u64(b_dir1))]),
    );

    write_dir_block(
        &mut img[b_dir2 * BLOCK_SIZE..(b_dir2 + 1) * BLOCK_SIZE],
        &[
            (17, FILE_TYPE_DIR, b"."),
            (16, FILE_TYPE_DIR, b".."),
            (24, FILE_TYPE_SYMLINK, b"sym_abs"),
            (25, FILE_TYPE_SYMLINK, b"sym_rel"),
            (26, FILE_TYPE_SYMLINK, b"sym_abs_dir"),
            (27, FILE_TYPE_SYMLINK, b"sym_rel_dir"),
        ],
    );
    write_inode(
        &mut img,
        inode_table_byte,
        17,
        dir_mode,
        to_u64(BLOCK_SIZE),
        ext_flag,
        &make_extent_inline(&[(0, 1, to_u64(b_dir2))]),
    );

    // Symlinks in /dir1/dir2 (inodes 24..27).
    for (ino, target) in [
        (24u32, b"/small_file".as_slice()),
        (25, b"../../small_file"),
        (26, b"/dir1"),
        (27, b".."),
    ] {
        let mut inline = [0u8; 60];
        inline[..target.len()].copy_from_slice(target);
        write_inode(
            &mut img,
            inode_table_byte,
            ino,
            lnk_mode,
            to_u64(target.len()),
            0,
            &inline,
        );
    }

    // /sym_long (inode 18): target of 59 bytes so joining 2030 * "a/" exceeds 4096.
    let mut sym_long = [b'a'; 60];
    sym_long[0] = b'/';
    write_inode(&mut img, inode_table_byte, 18, lnk_mode, 59, 0, &sym_long);

    // /sym_loop_a (inode 19) <-> /sym_loop_b (inode 20).
    let mut sym_a = [0u8; 60];
    sym_a[..11].copy_from_slice(b"/sym_loop_b");
    write_inode(&mut img, inode_table_byte, 19, lnk_mode, 11, 0, &sym_a);
    let mut sym_b = [0u8; 60];
    sym_b[..11].copy_from_slice(b"/sym_loop_a");
    write_inode(&mut img, inode_table_byte, 20, lnk_mode, 11, 0, &sym_b);

    // /holes (inode 21): 10 blocks with holes at 0..2, 4..6, 8..10.
    write_inode(
        &mut img,
        inode_table_byte,
        21,
        reg_mode,
        10 * to_u64(BLOCK_SIZE),
        ext_flag,
        &make_extent_inline(&[(2, 2, to_u64(b_holes)), (6, 2, to_u64(b_holes + 2))]),
    );

    // /medium_dir (inode 22): 1000 entries + "." and ".." = 1002 entries.
    let (med_start, med_blocks) = write_htree_dir(
        &mut img,
        &mut next_block,
        &HtreeSpec {
            block_size: BLOCK_SIZE,
            dir_inode: 22,
            parent_inode: 2,
            target_inode: 12,
            prefix: "m",
            count: 1000,
            hash_seed: &HASH_SEED,
        },
    );
    write_inode(
        &mut img,
        inode_table_byte,
        22,
        dir_mode,
        u64::from(med_blocks) * to_u64(BLOCK_SIZE),
        htree_flags,
        &make_extent_inline(&[(0, med_blocks, med_start)]),
    );

    // /big_dir (inode 23): 10000 entries + "." and ".." = 10002 entries.
    let (big_start, big_blocks) = write_htree_dir(
        &mut img,
        &mut next_block,
        &HtreeSpec {
            block_size: BLOCK_SIZE,
            dir_inode: 23,
            parent_inode: 2,
            target_inode: 12,
            prefix: "b",
            count: 10000,
            hash_seed: &HASH_SEED,
        },
    );
    write_inode(
        &mut img,
        inode_table_byte,
        23,
        dir_mode,
        u64::from(big_blocks) * to_u64(BLOCK_SIZE),
        htree_flags,
        &make_extent_inline(&[(0, big_blocks, big_start)]),
    );

    img
}

fn build_test_disk_4k_block_journal() -> Vec<u8> {
    const BLOCK_SIZE: usize = 4096;
    const NUM_BLOCKS: usize = 350;
    const JOURNAL_UUID: [u8; 16] = [
        0xd2, 0x28, 0xa8, 0x78, 0xb9, 0xa7, 0x49, 0xe4, 0x9e, 0x3d, 0xbb, 0xee, 0xd5, 0x60, 0x1c,
        0xd3,
    ];
    const JOURNAL_SEQUENCE: u32 = 3;
    const JOURNAL_START: u32 = 289;
    const JOURNAL_BLOCKS: u16 = 295;

    let mut img = vec![0u8; NUM_BLOCKS * BLOCK_SIZE];

    // Superblock at byte offset 1024..2048 inside block 0.
    let sb = &mut img[1024..2048];
    write_u32le(sb, 0x00, 64);
    write_u32le(sb, 0x04, u32::try_from(NUM_BLOCKS).unwrap());
    write_u32le(sb, 0x14, 0); // s_first_data_block
    write_u32le(sb, 0x18, 2); // s_log_block_size -> 4096
    write_u32le(sb, 0x20, 8192);
    write_u32le(sb, 0x28, 64);
    write_u16le(sb, 0x38, 0xef53);
    write_u16le(sb, 0x58, 128);
    write_u32le(sb, 0x5c, CompatibleFeatures::HAS_JOURNAL.bits());
    let incompat = IncompatibleFeatures::FILE_TYPE_IN_DIR_ENTRY
        | IncompatibleFeatures::RECOVERY
        | IncompatibleFeatures::EXTENTS
        | IncompatibleFeatures::IS_64BIT;
    write_u32le(sb, 0x60, incompat.bits());
    write_u32le(sb, 0xe0, 8); // s_journal_inum
    write_u16le(sb, 0xfe, 64);

    // Block group descriptor 0 at block 1 (byte offset 4096).
    write_u32le(&mut img[BLOCK_SIZE..BLOCK_SIZE + 64], 0x08, 2);

    let inode_table_byte = 2 * BLOCK_SIZE;
    let dir_mode = (InodeMode::S_IFDIR | InodeMode::S_IRUSR | InodeMode::S_IXUSR).bits();
    let reg_mode = (InodeMode::S_IFREG | InodeMode::S_IRUSR).bits();
    let ext_flag = InodeFlags::EXTENTS.bits();

    // On-disk root dir at block 10 (without dir500).
    write_dir_block(
        &mut img[10 * BLOCK_SIZE..11 * BLOCK_SIZE],
        &[(2, FILE_TYPE_DIR, b"."), (2, FILE_TYPE_DIR, b"..")],
    );
    write_inode(
        &mut img,
        inode_table_byte,
        2,
        dir_mode,
        to_u64(BLOCK_SIZE),
        ext_flag,
        &make_extent_inline(&[(0, 1, 10)]),
    );

    // /dir500 (inode 12) at block 11.
    write_dir_block(
        &mut img[11 * BLOCK_SIZE..12 * BLOCK_SIZE],
        &[(12, FILE_TYPE_DIR, b"."), (2, FILE_TYPE_DIR, b"..")],
    );
    write_inode(
        &mut img,
        inode_table_byte,
        12,
        dir_mode,
        to_u64(BLOCK_SIZE),
        ext_flag,
        &make_extent_inline(&[(0, 1, 11)]),
    );

    // Journal (inode 8) spanning blocks 20..315.
    let journal_fs_start = 20u64;
    write_inode(
        &mut img,
        inode_table_byte,
        8,
        reg_mode,
        u64::from(JOURNAL_BLOCKS) * to_u64(BLOCK_SIZE),
        ext_flag,
        &make_extent_inline(&[(0, JOURNAL_BLOCKS, journal_fs_start)]),
    );

    // Journal superblock at journal block 0 (fs block 20).
    let jsb_off = 20 * BLOCK_SIZE;
    let jsb = &mut img[jsb_off..jsb_off + 1024];
    write_u32be(jsb, 0x00, JOURNAL_MAGIC);
    write_u32be(jsb, 0x04, 4); // SUPERBLOCK_V2
    write_u32be(jsb, 0x0c, u32::try_from(BLOCK_SIZE).unwrap());
    write_u32be(jsb, 0x18, JOURNAL_SEQUENCE);
    write_u32be(jsb, 0x1c, JOURNAL_START);
    write_u32be(jsb, 0x28, 0x02 | 0x10); // IS_64BIT | CHECKSUM_V3
    jsb[0x30..0x40].copy_from_slice(&JOURNAL_UUID);
    jsb[0x50] = 4; // CRC32C
    let mut cs = Checksum::new();
    cs.update(&jsb[..0xfc]);
    cs.update_u32_le(0);
    cs.update(&jsb[0x100..1024]);
    write_u32be(jsb, 0xfc, cs.finalize());

    // Journal data block at journal block 290 (fs block 310): root dir WITH dir500.
    let data_fs_off = (20 + usize::try_from(JOURNAL_START).unwrap() + 1) * BLOCK_SIZE;
    write_dir_block(
        &mut img[data_fs_off..data_fs_off + BLOCK_SIZE],
        &[
            (2, FILE_TYPE_DIR, b"."),
            (2, FILE_TYPE_DIR, b".."),
            (12, FILE_TYPE_DIR, b"dir500"),
        ],
    );
    let mut data_cs = Checksum::new();
    data_cs.update(&JOURNAL_UUID);
    data_cs.update_u32_be(JOURNAL_SEQUENCE);
    data_cs.update(&img[data_fs_off..data_fs_off + BLOCK_SIZE]);
    let data_checksum = data_cs.finalize();

    // Journal descriptor block at journal block 289 (fs block 309).
    let desc_fs_off = (20 + usize::try_from(JOURNAL_START).unwrap()) * BLOCK_SIZE;
    let desc = &mut img[desc_fs_off..desc_fs_off + BLOCK_SIZE];
    write_u32be(desc, 0x00, JOURNAL_MAGIC);
    write_u32be(desc, 0x04, 1); // DESCRIPTOR
    write_u32be(desc, 0x08, JOURNAL_SEQUENCE);
    write_u32be(desc, 12, 10); // target fs block 10 (root dir)
    write_u32be(desc, 16, 0x2 | 0x8); // UUID_OMITTED | LAST_TAG
    write_u32be(desc, 20, 0);
    write_u32be(desc, 24, data_checksum);
    let mut desc_cs = Checksum::new();
    desc_cs.update(&JOURNAL_UUID);
    desc_cs.update(&desc[..BLOCK_SIZE - 4]);
    desc_cs.update_u32_be(0);
    write_u32be(desc, BLOCK_SIZE - 4, desc_cs.finalize());

    // Journal commit block at journal block 291 (fs block 311).
    let commit_fs_off = (20 + usize::try_from(JOURNAL_START).unwrap() + 2) * BLOCK_SIZE;
    let commit = &mut img[commit_fs_off..commit_fs_off + BLOCK_SIZE];
    write_u32be(commit, 0x00, JOURNAL_MAGIC);
    write_u32be(commit, 0x04, 2); // COMMIT
    write_u32be(commit, 0x08, JOURNAL_SEQUENCE);
    let mut commit_cs = Checksum::new();
    commit_cs.update(&JOURNAL_UUID);
    commit_cs.update(&commit[..16]);
    commit_cs.update(&[0; 4]);
    commit_cs.update(&commit[20..]);
    write_u32be(commit, 16, commit_cs.finalize());

    img
}

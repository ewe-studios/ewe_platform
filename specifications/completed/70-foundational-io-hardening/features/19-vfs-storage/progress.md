# Feature 19 progress

_Written in ASD-STE100 Simplified Technical English._

**Abbreviations in this file.** virtual file system (VFS); continuous integration (CI).

## Landed

- **Linux CI gate fix: the `fuse_mount` example.** `examples/fuse_mount/main.rs` now
  imports `foundation_nativeapis::VfsFileSystem` and `FuseMountOptions`, and passes
  `FuseMountOptions::default()` to `FuseMount::new`. The example compiles in the
  `vfs-fuse` CI run.
- **Linux CI gate fix: the `copy_vfs` test.** `tests/copy_vfs/mod.rs` no longer mixes
  `#[traced_test]` with `#[valtron_test]` in one binary. The sync test keeps `#[test]`
  only. Both tests pass in the all-VFS CI run.
- **Linux CI gate fix: the `fjall_vfs` test.** `tests/fjall_vfs/mod.rs` no longer mixes
  `#[traced_test]` with `#[valtron_test]` in one binary. All 29 sync tests keep
  `#[test]` only. The six async tests keep `#[valtron_test]`.

### Blob delta memory baseline

The Dark Tower Linux probe measures three file sizes on master revision `89f1b1a30`.
A fixed four-kibibyte range still loads file data in proportion to the full size.
At 143 mebibytes, the read adds 147,148 kibibytes of peak resident memory.
The write adds 293,692 kibibytes. The rename adds 293,748 kibibytes.
The synthetic memory provider uses fixed 64-kibibyte chunks. All 15 existing tests pass.
[#2141](https://github.com/ewe-studios/ewe_platform/issues/2141)

### Bounded blob delta operations

The repair builds from master revision `60469ec6c`.
It reads and writes file ranges by block. Rename keeps the data keys and publishes a name record.
The old block layout stays readable. Regression tests cover interrupted writes, rename retry, and obsolete block cleanup.
The final build passes 41 tests on native Linux and Windows.
Native Linux passes 98 downstream virtual file system tests. Clippy reports zero warnings.
Apple Silicon macOS passes 23 blob delta, nine D1 adapter, and nine R2 adapter tests at master revision `00b57f359`.
The merged source and regression tests match the verified Linux and Windows candidate.
The Dark Tower memory trial compares the same 16, 64, and 143 mebibyte files on master and the repair.
The 143 mebibyte control adds 147,436 kibibytes for read, 293,788 for write, and 293,724 for rename.
The repair adds 128 kibibytes for each of those operations. All nine repair samples add at most 184 kibibytes.
[#2141](https://github.com/ewe-studios/ewe_platform/issues/2141)

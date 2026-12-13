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

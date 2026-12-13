# Feature 19 learnings

_Written in ASD-STE100 Simplified Technical English._

**Abbreviations in this file.** virtual file system (VFS); continuous integration (CI);
Filesystem in Userspace (FUSE).

## Linux CI gate fixes

### The `fuse_mount` example did not compile

**Root cause.** `examples/fuse_mount/main.rs` called `write_file` and `mkdir_all` on
`MemoryFs` without the `VfsFileSystem` trait in scope. Rust finds these methods only
when the trait is imported. The same file called `FuseMount::new` with one argument.
The constructor takes two arguments: the filesystem and a `FuseMountOptions`.

**Fix.** Import `foundation_nativeapis::VfsFileSystem`. Import `FuseMountOptions` with
`FuseMount`. Pass `FuseMountOptions::default()` as the second argument.

### The `copy_vfs` test panicked on a second tracing subscriber

**Root cause.** `tests/copy_vfs/mod.rs` held one `#[test] #[traced_test]` test and one
`#[valtron_test]` test in one binary. `#[valtron_test]` installs the process tracing
subscriber with `try_init`, which ignores a second install. `#[traced_test]` calls
`set_global_default` and panics when a subscriber is already set. When the valtron test
ran first, the traced test panicked with `SetGlobalDefaultError`.

**Fix.** Remove `#[traced_test]` from the sync test and remove the
`use tracing_test::traced_test;` import. The valtron subscriber covers the process. The
sync test checks chunk sizes only; it emits no tracing events.

### The `fjall_vfs` test had the same tracing double-init

**Root cause.** `tests/fjall_vfs/mod.rs` mixed `#[traced_test]` on 29 sync tests with
`#[valtron_test]` on six async tests in one binary. This is the same double-init as
`copy_vfs`. The test run order changes, so the panic was latent and did not fail the CI
reliably.

**Fix.** Remove `#[traced_test]` from the 29 sync tests and remove the
`use tracing_test::traced_test;` import. The sync tests do not assert on tracing output,
so the valtron subscriber is enough for the process.

### Separate block size from memory use

The blob delta stores fixed-size blocks. Its range operation still collects all blocks before it selects the requested bytes.
Partial writes copy the assembled file. Rename copies its blocks to a new path before it removes the old path.
A bounded overlay caller therefore retains this independent memory cost when it uses the blob delta.
[Blob delta issue](https://github.com/ewe-studios/ewe_platform/issues/2141)

### Publish file names independently of data

New files store their blocks under a stable identifier. The metadata records the block size.
An older file can retain its existing data keys after a rename.
Newly written metadata records require the updated reader.
The destination keeps its previous value until the source commit record becomes visible.
A retry can finish cleanup after that commit. Deletion starts at the end of the old block range.
The block range stays contiguous if deletion stops. This lets a retry find the remaining blocks with bounded memory.
The shared asynchronous lock serializes namespace operations through copies of one delta handle.

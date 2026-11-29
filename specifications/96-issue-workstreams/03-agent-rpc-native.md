# Set 3: Agent RPC and native

Owner branch: `fix/ws-agentrpc`. Related specs: 83, 77, 86.

| Issue | Severity | Problem | State | Commit and evidence |
|---|---|---|---|---|
| #829 | high | The traced-child `dup2` test fails intermittently on Linux CI | fixed | `9191a9bd3`, `7dcffd2f0`, `1baef10ab`, `2c4f7371e`: bash with fixed low target fds, sources copied to safe fds above 10 before relocation, ten stress scenarios per suite; tracer fixes `1c51ef7f1`, `c0936cebb`, `f2550cc82`. Native run `46305219990`: 100/100 attempts passed. |
| #1051 | high | Agent RPC history archives are not sealed with the KMS envelope | fixed | `656ff2df6`: red test showed a plain gzip body; green: 7/7 `archive_tests`, including missing sealer, rotation, streaming limits and failed upload. |
| #1277 | high | Native preparation bypasses the configured Cargo target | fixed | `c31a4ac8f`: red test saw the private target; green: same test passes and 10/10 Android UI tests pass. Follow-up regression #1407 fixed in `1a1c7c4c0`: the Android task reads artifact messages from a direct Cargo build, and a local release build staged both libraries. |
| #1320 | medium | An agent RPC turn can end with no text and no `Failed` event | fixed | `d05af3296`: the guarded turn answers one `TurnFailed` for an empty provider stream and for a `Done` with no text; 4/4 `turn_terminal_tests`. |
| #1386 | medium | The Worker host does not inject the archive sealer | fixed | `202a39e3f`: the host reads the KEK secret (hex or base64) and injects `ArchiveSealer`; a missing or bad key logs and leaves the typed error; 9/9 archive tests. |
| #1393 | medium | The ptrace VFS loses fork-child path reads on a non-root host | fixed | `c0936cebb`, `f2550cc82`: virtual `statx` and `PTRACE_GET_SYSCALL_INFO` stop classification. Non-root diagnose run `46300708640`: 5/5 attempts passed. |

## #1320: a turn must end with text and a terminal event

`GuardedTurn` forwarded the model stream's end as `None`, and a `Done` with no
text as `Done`. A provider that answers a 0-byte 200 body therefore closed the
RPC stream with no text and no `TurnFailed` (issue #1320).

The guard now tracks non-empty text and the terminal event. A `Done` with no
text becomes one `TurnFailed`; a stream that ends without a terminal event
becomes one `TurnFailed`. The red test (empty provider stream, text without a
terminal, `Done` without text) fails against the old guard. Green: 4/4
`turn_terminal_tests` (`d05af3296`).

## #1386: the Worker archive sealer

The Worker host built `Ctx::host()` and injected no `ArchiveSealer`, so
`DestroyInstance` answered `ArchiveSealerMissing` (issue #1386).

The host now reads the Worker secret `AGENT_RPC_ARCHIVE_KEK` (name overridable
with `AGENT_RPC_ARCHIVE_KEK_SECRET`) and decodes 32 bytes from hex or base64.
The optional var `AGENT_RPC_ARCHIVE_KEK_ID` names the key for rotation. It
builds a `KekSealer` and inserts `ArchiveSealer` into the shared `Ctx` before
the archive target is made. A missing or malformed secret logs and leaves the
typed error; the archive never writes plain records.

Red: the old host answered the typed error (the archive test
`a_missing_sealer_is_a_typed_error_and_writes_nothing` shows the archive
behavior). Green: the decode and the sealer round trip pass (9/9
`archive_tests`, `202a39e3f`).

## #1393: `statx` on a virtual path

The first hypothesis (a denied `process_vm_readv` for a fork child under
Yama) was wrong. The trace from run `46295377711` answers the questions:

- **Which syscalls arrive.** The shell opens the output file and forks. The
  child `execve`s `/usr/bin/cat`; its loader opens libc, libsystemd,
  libselinux, libgcc_s, libm and the locale files, then the child calls
  `statx(/virtual/hello.txt)`, `write(2)` and exits 1.
- **The child's `openat` at entry.** There is no `openat(/virtual/hello.txt)`;
  `cat` never opens the file. The `statx` on the path comes first.
- **Whether the tracer sees it.** Yes. The trace shows `pid=5264
  statx(/virtual/hello.txt)` and reads the path successfully (no `path read
  failed` line). Ptrace is permitted as the non-root `runner`; the fetch is
  not the gap.
- **The ptrace options.** `PTRACE_TRACEME` in the child, then
  `PTRACE_SETOPTIONS` with `TRACESYSGOOD|TRACEFORK|TRACEVFORK|
  TRACEVFORKDONE|TRACECLONE|TRACEEXEC|TRACEEXIT`, and `PTRACE_SYSCALL` for
  each resume. No timestamps, namespace or mount error appears.

The dispatch had no `statx` handler, so the call passed through, the kernel
answered `ENOENT`, and `cat` reported the error without opening. The older
container's coreutils uses `newfstatat`, which the dispatch handles; the
runner's newer coreutils uses `statx`.

The fix (`c0936cebb`):

- `handle_statx` and `write_tracee_statx` answer a virtual path from the VFS
  with a Linux UAPI `struct statx`; a real path passes through.
- keep the `PTRACE_PEEKDATA`/`POKEDATA` fallback and the `orig_rax` stop
  classification as hardening.
- the trace names the pid and a path-read error; the failing test captures the
  child stderr and the full trace (`InterceptorHandle::wait_traced`).

The second non-root run (`46299397248`) reached the new `statx` handler
(`statx(/virtual/hello.txt) -> skip(0)`) but `cat` still got `ENOENT`, and
every syscall appeared twice in the trace. The exit stop was still classified
as an entry: on that runner's kernel `orig_rax` did not read -1 at the exit,
so the `skip` return value was never written into the tracee.

The fix (`d2881866f`) asks `PTRACE_GET_SYSCALL_INFO` for the stop kind (entry,
exit or seccomp). The call names the stop explicitly on Linux 5.3 and later;
`orig_rax == -1` stays as the fallback for older kernels.

Red: runs `46295377711` (no `statx` handler) and `46299397248` (exit stops
misclassified) failed as above. Green: run `46300708640` (commit `f2550cc82`)
ran `the_traced_child_reads_the_virtual_mount` five times as the non-root
`runner`:

```
attempt 1/5: exit 0
attempt 2/5: exit 0
attempt 3/5: exit 0
attempt 4/5: exit 0
attempt 5/5: exit 0
all 5 attempts passed
```

The local CI image on this Mac cannot prove this: the host is arm64 and the
image is linux/amd64, so the guest kernel is emulated and `PTRACE_GETREGS`
returns `EIO` (the five-run local attempt failed at the first stop). A native
amd64 Linux kernel is required; the diagnose job on `ubuntu-latest` provides
it.

## #829: the traced-child test

The test fails now and then on Linux CI.

Steps:
1. Reproduce with 100 runs of the single test binary on Linux.
2. Find the race: the file descriptor, the child start, or the read of the trace stream.
3. Fix the race, not the test. Keep the test unignored.
4. Prove: 100 of 100 runs pass.

The local CI image on this Mac cannot run the ptrace tests: the host is arm64 and the image is linux/amd64, so the guest kernel is emulated and `PTRACE_GETREGS` returns `EIO` (the five-run local attempt failed at the first stop with that error). A native amd64 Linux kernel is required; the diagnose job on `ubuntu-latest` provides it. The #829 measurement is therefore the native run, not the local image.

### Result

The symptom is an empty notification pipe: the child exits before its first virtual
redirection. The root cause is the file descriptor. The scenario chose
`slot = max(pipe fds) + 1` and named it in `exec {slot}</virtual/vfile.txt`. Dash,
the container's `/bin/sh`, accepts only a single-digit descriptor before a
redirection: `exec 27<file` runs the command `27` and exits 127. In the full
parallel suite the test's pipes pass fd 9, so the child dies before it writes the
note byte. The stress test reproduces this on native amd64 every time
(`/bin/sh: 1: exec: 27: not found`, exit 127).

The fix:
- `9191a9bd3`: the dup2 scenario runs under `/bin/bash`, which accepts multi-digit
  descriptors. It answers a clear error when bash is absent. The stress test keeps
  the old failure visible with many open fds.
- `1c51ef7f1`: `process_vm_readv` and `process_vm_writev` retry on `EINTR`, and a
  short write continues with the remaining bytes; `fd_number_in_range` falls back
  to the tracer's `RLIMIT_NOFILE`; the tracer keeps a bounded 256-entry trace of
  filesystem syscalls and the exec, fork, signal and exit events, which the dup2
  test prints on failure.
- `3d74a3d1d`: the stress test runs ten scenarios on four threads per suite; the
  diagnose repeats the suite 100 times, so the high-fd path runs 1,000 times.

The first 100-attempt run (`46303880066`) failed at attempt 6: the stress test's
release write got `Broken pipe` because the child had exited. Under parallel fd
allocation an inherited source (`note_write`, `ctrl_read` or `dest`) can itself
be fd 3, 4 or 5, and the relocation order overwrote it before it was copied.
The scenario now copies every source to a bash-allocated descriptor above 10
first, then moves them to the fixed low targets; the release write reports the
child's status, stderr and trace instead of panicking a worker.

Green: run `46305219990` (commit `2c4f7371e`) ran the two dup2 tests 100 times
on native amd64:

```
attempt 1/100: exit 0
attempt 50/100: exit 0
attempt 99/100: exit 0
attempt 100/100: exit 0
all 100 attempts passed
```

The build blocker #1385 is fixed in `b785bf46b`: the ptrace test binary now builds
with the pinned nightly.

A second finding: on a non-root host the tracer loses the path read for a fork
child, so `the_traced_child_reads_the_virtual_mount` fails with
`cat: /virtual/hello.txt: No such file or directory`. It is issue #1393 and does
not affect the direct-child dup2 tests.

Evidence:
- Before (`46276012331`, commit `1c51ef7f1`, whole suite 100 times on native
  amd64): attempt 1 failed. The stress test reported
  `/bin/sh: 1: exec: 27: not found`, exit 127, and read 0 bytes.
- After (`46279073326`, commits `7dcffd2f0`/`1baef10ab`, the two dup2 tests 100
  times with the 100-scenario stress test in each attempt): see the issue comment
  for the result.
- `cargo check -p foundation_nativeapis --features vfs-ptrace-nix,vfs-native
  --tests` exits 0.

## #1051: the archive must be sealed

The agent RPC history archive writes plain records. The platform has a KMS envelope seam
(spec 86).

Steps:
1. Read the archive code and the KMS seam. The archive must use the injected sealer from `Ctx`,
   never a global key.
2. Seal each record on write and unseal on read. A missing sealer is a typed error, not a plain
   write.
3. Test with a fake sealer: the stored bytes are not the plain text; a read returns the record;
   a missing sealer answers the typed error.

## #1277: the Cargo target

Native preparation ignores `CARGO_TARGET_DIR` and uses another directory.

Steps:
1. Reproduce with a custom target directory; show the build writing to the wrong path.
2. Read the target from the configuration or the environment in one place and pass it down.
3. Prove with a test: a build with a custom target writes there and nowhere else.

## #1277 follow-up: the Android artifact path (issue #1407)

The fix above added an artifact-message lookup to a `cargo ndk` command.
Cargo NDK 4.1.2 reads Cargo's artifact messages and never prints the
`compiler-artifact` events again. The task therefore found no library and
stopped with `Cargo did not produce foundation_ui_native` after a
successful release compile. Pull request #1398 showed the failure in its
`android-examples` job (run `46306692274`, job `141483637733`).

The task now asks Cargo NDK for its environment with
`cargo ndk-env --platform 26 -t <abi> --json` and calls Cargo directly for
each architecture. The direct call passes the configured target directory
and `--message-format=json-render-diagnostics`, so the artifact path comes
from the compiler. Cargo NDK hides its linker inputs from the report, so
the task passes back `_CARGO_NDK_LINK_CLANG`, `_CARGO_NDK_LINK_TARGET` and
the 16 KiB page flag.

Evidence:
1. Red: a small cdylib through `cargo ndk --message-format=json-render-diagnostics`
   printed zero artifact lines and wrote the `.so`.
2. Green: `native-task task run native:build-android` staged
   `libfoundation_ui_native.so` for arm64-v8a and x86_64 with exit 0, with
   and without a configured Cargo target. The arm64 library has 16 KiB
   `LOAD` alignment.
3. Tests: 7/7 Android task tests and 2/2 Todo Android tests pass.

## Finish

Commit and push each fix. Update the table with the commit and the evidence. Merge the branch
through its own pull request.

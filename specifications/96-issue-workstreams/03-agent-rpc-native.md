# Set 3: Agent RPC and native

Owner branch: `fix/ws-agentrpc`. Related specs: 83, 77, 86.

| Issue | Severity | Problem | State | Commit and evidence |
|---|---|---|---|---|
| #829 | high | The traced-child `dup2` test fails intermittently on Linux CI | fixed | `1c51ef7f1`: interrupted tracee memory access is retried, the `RLIMIT_NOFILE` read falls back, and a bounded syscall trace names the last event. The scenario runs 100 times on four threads. Native amd64 diagnose run `46272545177` (before) failed at attempt 1 of 100; run `46276012331` is the fixed measurement. |
| #1051 | high | Agent RPC history archives are not sealed with the KMS envelope | fixed | `656ff2df6`: red test showed a plain gzip body; green: 7/7 `archive_tests`, including missing sealer, rotation, streaming limits and failed upload. |
| #1277 | high | Native preparation bypasses the configured Cargo target | fixed | `c31a4ac8f`: red test saw the private target; green: same test passes and 10/10 Android UI tests pass. |

## #829: the traced-child test

The test fails now and then on Linux CI.

Steps:
1. Reproduce with 100 runs of the single test binary on Linux.
2. Find the race: the file descriptor, the child start, or the read of the trace stream.
3. Fix the race, not the test. Keep the test unignored.
4. Prove: 100 of 100 runs pass.

### Result

The symptom is an empty notification pipe: the child exits before its first virtual
redirection. A lost trace ends the trace and leaves the child running untraced. The
virtual open then fails and the shell exits. The emulated amd64 container reproduces
this class on every run: the kernel returns `EIO` from `PTRACE_GETREGS`, the tracer
stops, and the test reads 0 bytes.

The fix (`1c51ef7f1`):
- `process_vm_readv` and `process_vm_writev` retry on `EINTR`, and a short write
  continues with the remaining bytes. A signal can no longer turn a virtual path
  into a real one, or corrupt a `stat` result.
- `fd_number_in_range` uses the tracer's `RLIMIT_NOFILE` when the tracee's
  `/proc/<pid>/limits` read fails, so a transient failure does not return `EBADF`
  for a valid `dup2`.
- The tracer keeps a bounded 256-entry trace of filesystem syscalls and the exec,
  fork, signal and exit events. The test prints the trace, the child status and the
  child stderr on failure.
- `the_traced_child_dup2_is_stable_under_parallel_load` runs the scenario 100 times
  on four threads.

The build blocker #1385 is fixed in `b785bf46b`: the ptrace test binary now builds
with the pinned nightly.

Evidence:
- Before (`46272545177`, commit `6ca980b9d`, whole suite 100 times on native amd64):
  attempt 1 failed. `the_traced_child_reads_the_virtual_mount` exited 1 with
  `cat: /virtual/hello.txt: No such file or directory`. The tracer reported no
  error: the virtual `openat` was passed through to the kernel after the path read
  was lost, so the child ran without the mount.
- After (`46276012331`, commit `1c51ef7f1`, the same 100 runs): see the issue
  comment for the result.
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

## Finish

Commit and push each fix. Update the table with the commit and the evidence. Merge the branch
through its own pull request.

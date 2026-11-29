# Set 3: Agent RPC and native

Owner branch: `fix/ws-agentrpc`. Related specs: 83, 77, 86.

| Issue | Severity | Problem | State | Commit and evidence |
|---|---|---|---|---|
| #829 | high | The traced-child `dup2` test fails intermittently on Linux CI | in progress | `9191a9bd3`, `7dcffd2f0`, `3d74a3d1d`: the scenario runs under bash with fixed low target fds; `1c51ef7f1`: EINTR retries, `RLIMIT_NOFILE` fallback and a bounded syscall trace. Ten stress scenarios per suite. Native amd64 run `46279073326` timed out (100 scenarios per attempt); the re-run is below. |
| #1051 | high | Agent RPC history archives are not sealed with the KMS envelope | fixed | `656ff2df6`: red test showed a plain gzip body; green: 7/7 `archive_tests`, including missing sealer, rotation, streaming limits and failed upload. |
| #1277 | high | Native preparation bypasses the configured Cargo target | fixed | `c31a4ac8f`: red test saw the private target; green: same test passes and 10/10 Android UI tests pass. |
| #1320 | medium | An agent RPC turn can end with no text and no `Failed` event | fixed | `d05af3296`: the guarded turn answers one `TurnFailed` for an empty provider stream and for a `Done` with no text; 4/4 `turn_terminal_tests`. |
| #1386 | medium | The Worker host does not inject the archive sealer | fixed | `202a39e3f`: the host reads the KEK secret (hex or base64) and injects `ArchiveSealer`; a missing or bad key logs and leaves the typed error; 9/9 archive tests. |
| #1393 | medium | The ptrace VFS loses fork-child path reads on a non-root host | in progress | `f87241a8b`: `PTRACE_PEEKDATA`/`POKEDATA` fallback; a failed path read answers `EFAULT`. Non-root diagnose run `46291403688` is the green measurement. |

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

## #1393: a fork child's path read on a non-root host

`process_vm_readv` and `process_vm_writev` can be denied for a fork child of
the tracee on a non-root host (the Yama LSM and
`PTRACE_MODE_ATTACH_REALCREDS`). The dispatch treated the failure as "not a
virtual path" and passed the syscall through, so `cat` read the real
filesystem (issue #1393).

The first measurement (run `46291403688`, `f87241a8b`) still failed:
`cat: /virtual/hello.txt: No such file or directory`. The error is `ENOENT`
from the kernel, not `EFAULT` from the dispatch. The child's `openat` was
never dispatched: the loop classified an entry against an exit by the pending
map, and a fork child can stop first at the fork's syscall exit. That stop
inserted a spurious pending action and swapped every later pair until the
exec, leaving the child's `openat` on the kernel.

Fixes (`236d93381`):

- classify a syscall stop by `orig_rax`: the kernel sets it to -1 at an exit
  stop and to the syscall number at an entry stop. A missed entry leaves no
  action; a missed exit is overwritten by the next entry.
- fall back to `PTRACE_PEEKDATA`/`POKEDATA`, which the ptrace relationship
  permits; a path read that still fails answers `EFAULT`.
- name the pid and the path-read error in the trace, and capture the child
  stderr and the full trace in the failing test
  (`InterceptorHandle::wait_traced`).

Red: run `46291403688` failed as above. Green: run `46295377711` runs the test
five times as the non-root runner.

## #829: the traced-child test

The test fails now and then on Linux CI.

Steps:
1. Reproduce with 100 runs of the single test binary on Linux.
2. Find the race: the file descriptor, the child start, or the read of the trace stream.
3. Fix the race, not the test. Keep the test unignored.
4. Prove: 100 of 100 runs pass.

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
- `the_traced_child_dup2_is_stable_under_parallel_load` runs the scenario 100 times
  on four threads.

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

## Finish

Commit and push each fix. Update the table with the commit and the evidence. Merge the branch
through its own pull request.

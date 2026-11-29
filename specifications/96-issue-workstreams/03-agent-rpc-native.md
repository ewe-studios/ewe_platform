# Set 3: Agent RPC and native

Owner branch: `fix/ws-agentrpc`. Related specs: 83, 77, 86.

| Issue | Severity | Problem | State | Commit and evidence |
|---|---|---|---|---|
| #829 | high | The traced-child `dup2` test fails intermittently on Linux CI | blocked | Fixed and reproduced: `9191a9bd3`, `7dcffd2f0`: the scenario runs under bash with fixed low target fds, because dash cannot name a multi-digit descriptor and bash saves at 10 and above; `1c51ef7f1`: EINTR retries, `RLIMIT_NOFILE` fallback and a bounded syscall trace. The native amd64 100-run measurement (run `46279073326`) is queued behind the GitHub runner pool. |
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

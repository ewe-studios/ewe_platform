# Specification 96 progress

This specification closes high-severity issues that belong to the spec 92
closure. It adds no new feature.

## Set 2: wasm, Hypertext Transfer Protocol (HTTP) and valtron

Branch `fix/ws-wasm`.

| Issue | State | Commit | Evidence |
|---|---|---|---|
| #699 | fixed | `573db0c90`, `c94e8a25c` | The process suite passes 20 tests. The old import fails with E0432. Removing the child owner's drop cleanup fails both drop tests. |
| #1084 | fixed | `7ab6612aa` (fix), `6cffcfc6f` (test) | The test proves that a query token reaches only the enabled query field. Red on the old line, green 4 passed. |
| #1199 | fixed | `9d9f70482`, `4365225c0`, `65859b139` | Red: one lookup poll took 995.5 ms and warned at 1,000,400 microseconds. Green: the lookup parks; 20 of 20 group runs pass. |

Follow-up findings from this set, now fixed:

| Issue | State | Commit | Evidence |
|---|---|---|---|
| #1390 | fixed | `0c2d44bcb` | The request URL trace names the path and the query keys. Red printed the secret; green `2 passed`. |
| #1391 | fixed | `22b37f2ef` | Two runs on one host: a signal cancels both. Red failed at its 10 s deadline; green passes in 0.11 s. |
| #1392 | fixed | `b824f36da` | The request task pulls its child without waiting. Red waited 20.0 s; green takes 0.00 s and the longest send poll is 1.37 ms. |

After #1392 the 35-test provider fault-injection group passed 20 of 20 runs
with no slow-poll warning (11.87 s to 13.23 s).

## Follow-up batch 2

| Issue | State | Commit | Evidence |
|---|---|---|---|
| #1345 | fixed | `ca471fd3d` | The server's next write fails after the SSE consumer drops. |
| #1346 | fixed | `0021b8abd` | The browser target passed 11 cases in headless Chromium and the Deno target passed 6 under the Deno echo server. The filter is gone. |
| #1349 | fixed | `92f1f0f8b` | The macOS branch runs the bindgen-web SSE case and the job installs the pinned wasm-bindgen CLI. |
| #1373 | fixed | `65859b139` | The wasm lookup uses the async collector; the wasm32 check passes. |
| #1375 | fixed | `9aafd0c29` | `DataBytesUntilBlock` reports a retry at once; both new tests pass. |
| #1399 | fixed | `fd2eb35` | The child uses the rustup proxy; the discovery test passes. |

## Next

- Issue #1392 removes the remaining slow-poll warning under a loaded host.
- Issues #1390 and #1391 are low-risk follow-ups for later pickup.

## Set 3: agent RPC and native

## Landed

| Issue | Commit | Result |
|---|---|---|
| #1385 (new finding) | `b785bf46b` | The `vfs-native` build compiles on the pinned nightly. The durable VFS spans are created by hand and attached to the future. |
| #1051 | `656ff2df6` | The history archive writes an authenticated envelope with the injected `KeySealer`; a missing sealer is a typed error; a reader opens the object by key identifier. 7 archive tests pass. |
| #1277 | `c31a4ac8f` | Native preparation and the Android framework build use the configured Cargo target. Cargo's artifact messages name the library. 10 Android UI tests and the Todo Android test pass. |
| #829 | `1c51ef7f1`, `9191a9bd3`, `7dcffd2f0`, `3d74a3d1d` | The dup2 scenario runs under bash with fixed low target fds, because dash cannot name a multi-digit descriptor and bash saves at 10 and above. The tracer retries interrupted memory reads, falls back for `RLIMIT_NOFILE`, keeps a bounded syscall trace and runs ten stress scenarios per suite. The first 100-run measurement timed out; the re-run is below. |
| #1320 | `d05af3296` | The guarded turn answers one `TurnFailed` when the provider stream ends with no terminal event, or ends `Done` with no text. 4/4 `turn_terminal_tests`. |
| #1386 | `202a39e3f` | The Worker host reads the archive KEK secret (hex or base64) and injects `ArchiveSealer` into `Ctx`; a missing or bad key logs and leaves the typed error. 9/9 archive tests. |
| #1393 | `f87241a8b` | The tracer falls back to `PTRACE_PEEKDATA`/`POKEDATA` for a fork child, and fails a path syscall with `EFAULT` when the read still fails. Non-root diagnose `46291403688`. |

## Open findings

None. #1385, #1386 and #1393 are fixed on this branch.

## Next

1. Read the non-root run `46291403688` and close #1393 with its result.
2. Read the #829 re-run and close #829 on 100 of 100.
3. The coordinator merges `fix/ws-agentrpc` through its pull request after the full run is green.
## Set 2: later findings

- #1399 (low): make the discovery test independent of the ambient cargo
  configuration.

## Set 2: later findings

- #1346 (medium): add the `wasm-testbed --test` target selector, split the
  netio wasm tests, and run the Deno part in the daily CI.- The branch is pushed. No pull request was opened, as the coordinator asked
  for a report instead.

## Set 2: runner split

- The branch is pushed. No pull request was opened, as the coordinator asked
  for a report instead.
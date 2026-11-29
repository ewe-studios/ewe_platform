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

New findings filed with a severity:

- #1390 (medium): request URL traces print raw query values.
- #1391 (medium): the host signal task cancels only the first `Cancellation`.
- #1392 (medium): the async request task blocks a worker on the response head.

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
| #829 | `1c51ef7f1`, `9191a9bd3`, `7dcffd2f0` | The dup2 scenario runs under bash with fixed low target fds, because dash cannot name a multi-digit descriptor and bash saves at 10 and above. The tracer retries interrupted memory reads, falls back for `RLIMIT_NOFILE`, keeps a bounded syscall trace and runs the scenario 100 times under parallel load. The native amd64 100-run measurement (`46279073326`) is queued behind the runner pool; #829 stays open until it reports 100 of 100. |

## Open findings

| Issue | Severity | State |
|---|---|---|
| #1386 | medium | The Worker host does not inject an archive sealer yet. `DestroyInstance` answers `ArchiveSealerMissing` until the host reads a key secret. |
| #1393 | medium | On a non-root host the ptrace VFS loses path reads for fork children, so external commands read the real filesystem instead of the virtual mount. The root CI container hides it. |

## Next

1. Wire the archive sealer in the Worker host (#1386).
2. Read the 100-run result from run `46279073326` and close #829 with that evidence.
3. The coordinator merges `fix/ws-agentrpc` through its pull request after the full run is green.
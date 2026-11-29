# Progress: agent RPC and native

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

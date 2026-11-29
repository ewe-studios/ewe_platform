# Progress: agent RPC and native

## Landed

| Issue | Commit | Result |
|---|---|---|
| #1385 (new finding) | `b785bf46b` | The `vfs-native` build compiles on the pinned nightly. The durable VFS spans are created by hand and attached to the future. |
| #1051 | `656ff2df6` | The history archive writes an authenticated envelope with the injected `KeySealer`; a missing sealer is a typed error; a reader opens the object by key identifier. 7 archive tests pass. |
| #1277 | `c31a4ac8f`, `1a1c7c4c0` | Native preparation and the Android framework build use the configured Cargo target. The framework build reads artifact messages from a direct Cargo build, because Cargo NDK does not print them (regression #1407). A local release build staged both libraries; 7/7 Android task tests and 2/2 Todo Android tests pass. |
| #829 | `9191a9bd3`, `7dcffd2f0`, `1baef10ab`, `2c4f7371e`, `1c51ef7f1`, `c0936cebb`, `f2550cc82` | Bash with fixed low target fds, sources copied to safe fds above 10 before relocation, ten stress scenarios per suite, and the tracer fixes. Native run `46305219990`: 100/100 attempts passed. |
| #1320 | `d05af3296` | The guarded turn answers one `TurnFailed` when the provider stream ends with no terminal event, or ends `Done` with no text. 4/4 `turn_terminal_tests`. |
| #1386 | `202a39e3f` | The Worker host reads the archive KEK secret (hex or base64) and injects `ArchiveSealer` into `Ctx`; a missing or bad key logs and leaves the typed error. 9/9 archive tests. |
| #1393 | `c0936cebb`, `f2550cc82` | Virtual `statx` and `PTRACE_GET_SYSCALL_INFO` stop classification, with the `PTRACE_PEEKDATA` fallback. Non-root diagnose run `46300708640`: 5/5 passed. |

## Open findings

None. #1385, #1386, #1393 and #1407 are fixed on this branch.

## Next

1. The coordinator merges `fix/ws-agentrpc` through its pull request after the full run is green.

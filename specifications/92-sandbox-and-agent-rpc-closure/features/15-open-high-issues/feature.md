---
feature: "The open high-severity issues"
status: "pending"
priority: "high"
model: "sonnet"
phase: "2"
depends_on: ["11-green-the-landing"]
crates: ["foundation_sandbox", "foundation_core", "foundation_http", "foundation_ci"]
---

# Feature 15: Clear the open high-severity issues

_Written in ASD-STE100 Simplified Technical English (STE)._

**Abbreviations.** Deterministic simulation testing (DST); micro virtual machine (VM).

## 1. Goal

Close every open high-severity issue in the repository, except the authentication lane. Each row
names the defect, the fix direction and the test that proves it.

Authentication issues are out of this feature: #1468 and #1469 belong to another lane, as do the
`foundation_auth` changes.

## 2. The issues

### The microVM and sandbox host

| Issue | Symptom | Fix direction | Oracle |
|---|---|---|---|
| #1432 | A guest exits with no listen address before `/proc` is mounted | Fix the guest init order; the slave waits for `/proc` | A fresh guest answers `Info` |
| #1433 | `agent-fc-net` maps the overflow identifier, so the user namespace fails with `EPERM` | Map the current uid and gid instead of the overflow value | The helper enters the namespace as the runner user |
| #1439 | A PID 1 slave kills every child it spawns through the parent-death guard | Do not arm the guard for PID 1 children | A child outlives the spawn call |
| #1443 | The guest root bind-mounts sysfs by a source that does not exist | Use the real sysfs path or mount a fresh one | The guest mounts its root |
| #1445 | The slave resolves a program symlink outside the guest root | Resolve inside the root; refuse an escape | A symlink to `..` is refused with a typed error |
| #1446 | The network interface request sends `mtu`, which Firecracker 1.15 rejects | Send only the fields the pinned version accepts | A network-enabled guest starts |
| #1455 | `serve_with_acceptor` leaves each accepted connection blocking, so idle keep-alive reads hold pool workers | Set each accepted connection non-blocking; park idle reads | 100 idle keep-alive connections do not hold a worker |
| #1457 | A second `Run` on a network-enabled microVM times out at the transport connect | Fix the second-connect path; reuse or re-dial the relay | Two commands in a row pass |

### Streams, UI and the clock lint

| Issue | Symptom | Fix direction | Oracle |
|---|---|---|---|
| #1279 | The slow event stream fixture fails the Linux clock lint | Read the injected clock in the fixture | The clock check passes |
| #1304 | The Linux `ui_todo` browser build uses a mismatched wasm-bindgen schema | Pin one wasm-bindgen for the build and the binding | The browser build runs |
| #1270 | The Todo Linux package stops at strict action test lints | Fix the lints; no allow across the crate | The package test passes |

### Platform and dependencies

| Issue | Symptom | Fix direction | Oracle |
|---|---|---|---|
| #1254 | Core code uses `getrandom` and `rand` instead of `foundation_compact` | Read entropy from `Ctx`; remove the global calls | A scan finds no global entropy source |
| #708 | The publication resume test lost signed-candidate coverage | Restore the assertion | The resume test covers a signed candidate |
| #622 | `bindgen` 0.73.2 fails to compile with `syn` 3 | Move to the version set that compiles together | The workspace builds with one `syn` |
| #447 | A stale `rust-version` holds back security fixes, so Dependabot fails | Set the version the workspace builds on | Dependabot runs green |

### Already fixed on the landing

| Issue | State |
|---|---|
| #1473 | Fixed on PR #1436 with a loom test; closes on merge |
| #1475 | Fixed on PR #1436 with a park-wake test; closes on merge |

## 3. Work

| Task | Work |
|---|---|
| T1 | Fix the eight microVM and host issues, each with a red test first. |
| T2 | Fix the stream, UI and clock issues. |
| T3 | Fix the platform and dependency issues. |
| T4 | Close each issue in the change that fixes it, with the red and green output. |

## 4. Rules

- Each fix writes its failing test first, shows the red output, then the fix.
- Tests live in `tests/`, never inline. Limits are configuration fields with defaults.
- One issue per commit where possible, so a revert is small.

## 5. Verify

```bash
foundation-ci run foundation_sandbox
foundation-ci run foundation_http
foundation-ci run foundation_core
foundation-ci run foundation_ci
```

## 6. Done when

- Every row above is closed, except the two already fixed on the landing.
- Each closure names its red and green output.

---
feature: "The open high-severity issues"
status: "16 of 17 original issues close; workspace dependency and sandbox/agent serving gates open"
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

Close the 17 original issues. Each row names the defect, the fix direction and the test that proves it.

The original goal covered every repository high-severity issue outside the authentication lane.
On 21 December 2026, the owner confirms the acceptance scope.
Close all original issues, including #447. Close additional high-severity issues that directly affect sandbox or agent serving.
This includes defects in the shared dependencies that these services use.
The owner confirms that `foundation_ui` is unrelated to this spec.
Unrelated user interface (UI) issues and other lanes have separate acceptance conditions.
Authentication issues #1468 and #1469 and the unrelated `foundation_auth` changes stay with their lane.
Feature 11 retains the full master audit.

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

## Landing evidence

The default branch contains the fixes linked below. GitHub records the matching issues as closed.

| Issue | Landed fix |
|---|---|
| #1432 | `362bea6d0` |
| #1433 | `6436b6fbc` |
| #1439 | `a5b1d389a` |
| #1443 | `1a0298f51` |
| #1445 | `6b51b7f10` |
| #1446 | `5e76edb3b` |
| #1455 | `f6f230217` |
| #1457 | `18c083956` |
| #1279 | `5ffc31983` |
| #1254 | `438b3f4c6` |
| #1270, #1304, #622, #708 | [Consolidated landing](https://github.com/ewe-studios/ewe_platform/pull/1510) |
| #1473, #1475 | [Sandbox end-to-end landing](https://github.com/ewe-studios/ewe_platform/pull/1436) |

### Remaining dependency verification

The workspace and `foundation_testing` resolve with Rust 1.98. A dry run leaves the lock file unchanged.
The merged dependency update raises OpenSSL, Quinn, Wasmtime, ZIP, and FUSE past the versions named in the original report.
[Dependency landing](https://github.com/ewe-studios/ewe_platform/pull/1040).

The default branch lock file records these constraints on 2026-12-12:

| Locked dependency | Constraint |
|---|---|
| `rustls` 0.23.48 | `deno_tls` 0.248.0 requires exactly 0.23.48. The latest release is 0.23.49. |
| Hickory 0.25.2 | `deno_fetch` 0.285.0 and `deno_net` 0.253.0 require the 0.25 series. The latest release is 0.26.4. |
| `rustls` 0.22.4 and `rustls-webpki` 0.102.8 | `libsql` 0.10.0 uses `hyper-rustls` 0.25, which requires Rustls 0.22. |
| `libsql-sqlite3-parser` 0.13.0 | `libsql` 0.10.0 requires the 0.13 series. |

The Deno platform crates are at their latest release. They still pin Rustls 0.23.48 and Hickory 0.25.
Only the Deno cutover in issue #139 removes both constraints.
The latest libSQL release still requires `hyper-rustls` 0.25 and the parser 0.13.

The glib advisory is cleared. Tauri 2.13.0 uses gtk 0.19 and glib 0.22.11.
The root lock and the three nested example locks now select glib 0.22.11.
The wasmtime, ZIP and FUSE targets are met at 36.0.23, 9.4.1 and 0.16.0.
[Cargo registry](https://crates.io/crates/deno_tls) · [libSQL registry](https://crates.io/crates/libsql)

The remaining upstream constraints keep this row open.
[Default branch lock file](https://github.com/ewe-studios/ewe_platform/blob/00820afb8de25652fccce138390d6bd1df134f5f/Cargo.lock) · [Open dependency issue](https://github.com/ewe-studios/ewe_platform/issues/447).

### Related open issues

The landed entropy guard covers `foundation_core`, `foundation_http`, `foundation_ci`, and `foundation_event_stream`.
The wider audit remains open under [#453](https://github.com/ewe-studios/ewe_platform/issues/453).

The unrestricted sandbox feature check ended with signal 9.
The later Linux audit at `691101829` passed eight named strict lint profiles
and its runtime tests. The same package policy is present at `503082102`.
The passing receipt covers the consolidated branch. The default branch
still needs its own audit after merge.
[Former runner failure](https://github.com/ewe-studios/ewe_platform/actions/runs/47773457649/job/146476306342) · [Passing named profile audit](https://github.com/ewe-studios/ewe_platform/actions/runs/48439464237/job/148797724371) · [Follow-up #1561](https://github.com/ewe-studios/ewe_platform/issues/1561).

### Current sandbox verification records

The following issues directly affect the sandbox. The recorded local checks pass.
On 21 December 2026, the owner accepts the local evidence for #2641 and #2456. Both issues close.
The remaining local release reviews stay open. Public release remains separate under #2301.

| Issue | Recorded result | Remaining check |
|---|---|---|
| [#2641](https://github.com/ewe-studios/ewe_platform/issues/2641) | The WebAssembly check failed because the network stack expected the wrong clock type. Commit `14ae9eb36` uses the injected clock type. Ten native tests and all five sandbox WebAssembly profiles pass on the Mac. [Local proof](../../progress.md#network-clock-repair-for-2641) | Closed. Owner accepts the local proof. |
| [#2456](https://github.com/ewe-studios/ewe_platform/issues/2456) | The [hosted audit](https://github.com/ewe-studios/ewe_platform/actions/runs/49461136394/job/152272531161) failed `unnecessary_wraps` for `private_firmware`. Commit `1b5ba1e85` gates the fallible helper. Strict Clippy passes for the libkrun-only and control and libkrun runtime profiles. [Local proof](../../../../.workbenches/sandbox-agent-closure/progress.md#pr-2438-lint-repair-on-15-december-2026) | Closed. Owner accepts the local proof. |
| [#2586](https://github.com/ewe-studios/ewe_platform/issues/2586) | The Workers candidate contains the corrected creation request for Cloudflare deployment. The grouped private archive check passes. [Package proof](../../progress.md#cloudflare-package-compatibility-on-21-december-2026) | Review compatible normalized archives and stable Cargo verification. Verify reservation and name-conflict tests. |
| [#2792](https://github.com/ewe-studios/ewe_platform/issues/2792) | The NetIO candidate contains the redirect control for authenticated provider requests. The grouped private archive check passes. [Package proof](../../progress.md#cloudflare-package-compatibility-on-21-december-2026) | Review compatible NetIO and Deployment archives with stable Cargo. No public publication or version change is required by this issue. Public release is tracked in [#2301](https://github.com/ewe-studios/ewe_platform/issues/2301). |
| [#2810](https://github.com/ewe-studios/ewe_platform/issues/2810) | The new NetIO 0.0.22 archive passes. Its public checksum matches the verified temporary registry archive. [Publication receipt](../../progress.md#public-netio-0022-on-21-december-2026) Workers 0.3.0 fails with 232 type mismatches against the public API common 0.0.3 request type. [Package proof](../../progress.md#targeted-seven-package-release-on-21-december-2026) | Verify the compatible seven-package archive graph and the required dependency versions. Include additional affected packages when the verified graph requires them. Keep public publication under #2301. |

### Later sandbox packaging follow-ups

The tests below verify the fixes on the consolidated branch.
A later macOS package regression has its own case. [Mac package defect](https://github.com/ewe-studios/ewe_platform/issues/1807)

| Issue | Fix | Failing job or run | Passing check |
|---|---|---|---|
| [#1716](https://github.com/ewe-studios/ewe_platform/issues/1716) | `7d450fcfa` runs each doctor selector on the extracted operator. It checks the selected drivers and permits an unavailable runtime. | [Four platform package failures](https://github.com/ewe-studios/ewe_platform/actions/runs/48277499313) | The package step passes on [AMD64 Linux](https://github.com/ewe-studios/ewe_platform/actions/runs/48435304479/job/148774535297), [Arm64 Linux](https://github.com/ewe-studios/ewe_platform/actions/runs/48435304479/job/148774535287), [macOS](https://github.com/ewe-studios/ewe_platform/actions/runs/48435304479/job/148774535351), and [Windows](https://github.com/ewe-studios/ewe_platform/actions/runs/48435304479/job/148774535254) at `24ad1f1b7`. |
| [#1729](https://github.com/ewe-studios/ewe_platform/issues/1729) | `71ecbd786` checks the relative archive member name and reports failures before the archived operator help check. | [Windows package failure](https://github.com/ewe-studios/ewe_platform/actions/runs/48284497297/job/148243960578) | The complete [Windows package job](https://github.com/ewe-studios/ewe_platform/actions/runs/48435304479/job/148774535254) passes at `24ad1f1b7`. |
| [#1738](https://github.com/ewe-studios/ewe_platform/issues/1738) | `2897a94ee` compares the entries under the record store and allows the store parent to appear. | [Installed boot failure](https://github.com/ewe-studios/ewe_platform/actions/runs/48305847898/job/148336337305) | [Installed boot](https://github.com/ewe-studios/ewe_platform/actions/runs/48435304479/job/148799231497) passes at `24ad1f1b7`. It checks default guest output and cleanup, then the named guest and kernel. The derived image uses `ADD`, runs its program, and leaves the same state. |
| [#1745](https://github.com/ewe-studios/ewe_platform/issues/1745) | `87579c0f1` declares the `foundation_logging` dependency version. | [Cargo package failure](https://github.com/ewe-studios/ewe_platform/actions/runs/48314037180/job/148352529548) | The [Publish dry-run job](https://github.com/ewe-studios/ewe_platform/actions/runs/48456559027/job/148856433408) passes at `dc7df8fc`. It runs `package-workspace` for each publishable crate. No publication is required. |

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

- All 17 original issue rows are closed, including the two fixed on the landing.
- The workspace dependency issue #447 meets its existing acceptance condition.
- Additional high-severity issues that directly affect sandbox or agent serving are closed.
  This includes defects in the shared dependencies that these services use.
- Each closure names its red and green output.

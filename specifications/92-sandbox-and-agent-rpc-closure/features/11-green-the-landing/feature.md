---
feature: "Green the combined landing check set"
status: "in progress; the strict lint pull request closes #1933 and #1953"
priority: "high"
model: "sonnet"
phase: "1"
depends_on: ["00-live-proof"]
crates: ["foundation_agent_rpc", "foundation_core", "foundation_ci"]
---

# Feature 11: The combined landing is green on every check

_Written in ASD-STE100 Simplified Technical English (STE)._

**Abbreviations.** Continuous integration (CI); pull request (PR).

## 1. Goal

PR #1436 combines the sandbox end-to-end (e2e) repair and the three review fixes. Its check set
must be green, or a red check must name a real environment limit with an issue and a written
reason.

The first defect is fixed: the new shutdown handshake test used `wakes` and `waker`, which fails
the `similar_names` lint in `foundation_agent_rpc/tests/native_shutdown_tests.rs:232`. Commit
`18e2b8b3b` renames the second binding to `turn_waker`.

## 2. Behaviour the tests must prove

| # | Scenario | Given | When | Then |
|---|---|---|---|---|
| B1 | The full matrix passes | the head of PR #1436 | every check runs | no required check fails |
| B2 | An environment limit is named | a job that cannot pass on the runner | the job runs | the job is allow-failure, and its reason names the issue |
| B3 | A local check matches CI | the crates the PR touches | `foundation-ci run <package>` runs | the same steps pass locally |

## 3. Work

| Task | Work |
|---|---|
| T1 | Fix the `similar_names` lint. Done in `18e2b8b3b`. |
| T2 | Read the full check matrix of PR #1436. List each red job, its cause and its owner crate. |
| T3 | Fix each cause with a red/green test where behaviour applies; a lint fix needs clippy evidence. |
| T4 | Write the reason and the issue for each job that cannot pass on the hosted runner. Do not hide a red job with `continue-on-error` alone. |

## 4. Tests, drivers and oracles

| Test | Kind | Driver | Oracle |
|---|---|---|---|
| B1 | CI run | the GitHub check matrix | expected outcome: no required check fails |
| B2 | CI policy | the workflow and `ci/packages.toml` | conservation: every allow-failure names an issue |
| B3 | local run | `foundation-ci run <package>` | identity: the local steps equal the CI steps |

## 5. Verify

```bash
foundation-ci run foundation_agent_rpc
foundation-ci run foundation_core
```

Then the PR's check matrix.

## 6. Done when

- Every required check passes on the merged head.
- Every remaining red job is allow-failure with an issue and a reason.
- #1473, #1474 and #1475 close when the PR merges.

## Strict Linux package checks on 15 December 2026

Dark Tower runs the repository toolchain on Linux AMD64 with warnings denied.
The commands use the locked dependency graph, all package targets, and the continuous integration (CI) dependency lint scope.

| Issue | Revision | Profile and result |
| --- | --- | --- |
| [#1588](https://github.com/ewe-studios/ewe_platform/issues/1588) | Master `ff0e58a2b` | Installer with `--no-default-features --features default,docker-tests` passes. Both process helpers use `is_ok_and`. |
| [#1581](https://github.com/ewe-studios/ewe_platform/issues/1581) | Master `ff0e58a2b` | No-default and no-default `slave,cli` pass. Shared sandbox profiles still expose diagnostics in recovery, snapshots, and the image import helper. |
| [#1581](https://github.com/ewe-studios/ewe_platform/issues/1581) | Topic based on `295b5806f` | Seven named sandbox profiles pass after the lint repairs. |

The seven profiles are no-default, no-default `slave,cli`, no-default `firecracker`,
`cloudflare,testing`, `slave,cli,testing`, `images,docker,testing,slave`,
and `images,docker,testing,slave,cli`.

Sixteen focused tests pass on the same topic. They cover accepted creation, snapshot restore,
recovery socket ownership, and the image command line.

Keep #1581 open until the repairs reach master and the strict profiles pass there.
The [exact master Plan](https://github.com/ewe-studios/ewe_platform/actions/runs/49325907976/job/151781532334)
stops earlier at the component explorer web lockfile. That hosted run provides no package lint result.

## Apple Silicon strict profiles on 15 December 2026

The exact master source is `ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868`.
Its `--no-deps` CLI profile passes. Its `--no-deps` installer profile reports eight sandbox lints.
The new topic fixes these lints and both full profiles pass on Apple Silicon.

| Profile | Result on the topic |
|---|---|
| `installer,guest-services,deploy-cloudflare-cli` | `clippy --all-targets -D warnings` passes. |
| `cli,deploy-cloudflare-cli,native-lan,artifacts` | `clippy --all-targets -D warnings` passes. |
| Private libkrun dependency smoke test | 1 test passes with loader variables cleared. |

Both commands use nightly 2026-09-20, the locked dependency graph and offline mode.
The local run uses the shared `uat` target on Apple Silicon.
The smoke test builds dynamic test libraries; no static libkrun archive was available.
Keep #2132 open until the topic reaches master and the master profiles pass.

## Master acceptance after pull request 2361

Both Apple Silicon package profiles pass on master `b22af4aa4`.
Issue [#2132](https://github.com/ewe-studios/ewe_platform/issues/2132) is complete.
[The progress record](../../progress.md#feature-11-strict-checks-after-pull-request-2361) lists the flags and results.

## Master acceptance after pull request 2438

All seven named Linux AMD64 profiles pass on master `1b5ba1e85`.
Issue [#1581](https://github.com/ewe-studios/ewe_platform/issues/1581) is complete.
[The progress record](../../progress.md#feature-11-strict-linux-checks-after-pull-request-2438) lists each profile and its result.

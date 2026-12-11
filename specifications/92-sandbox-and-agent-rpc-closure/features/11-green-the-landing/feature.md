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

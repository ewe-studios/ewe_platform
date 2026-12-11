---
feature: "Test and runner hygiene"
status: "matrix fixed in #1981; #1919 verified; #1980 medium remains"
priority: "medium"
model: "sonnet"
phase: "2"
depends_on: ["11-green-the-landing"]
crates: ["foundation_core", "foundation_ci", "foundation_sandbox"]
---

# Feature 12: Three test and runner defects

_Written in ASD-STE100 Simplified Technical English (STE)._

**Abbreviations.** Durable Object (DO); pull request (PR); Worker.

## 1. Goal

Close three small defects that hide tests or leak memory. Each has an issue.

| Issue | Defect |
|---|---|
| #1409 | The pinned local `wrangler dev` serves one container DO per isolate, so a suite in one Worker cannot pass after the first container |
| #1463 | A doc-test that starts its own Cargo build waits on the lock its `rustdoc` wrapper holds |
| #1478 | A cancelled append keeps its outcome in `ProducerState::outcomes` forever |

## 2. Behaviour the tests must prove

| # | Scenario | Given | When | Then |
|---|---|---|---|---|
| B1 | Every container test runs | the Cloudflare e2e suite | each test runs on its own Worker | every test passes, with no skip for #1409 |
| B2 | A nested build does not deadlock | a doc-test that runs `cargo build` in the same target | the wrapper holds the build-directory lock | the wrapper names the conflict and ends before `rustdoc-lock-timeout-seconds` |
| B3 | A cancelled outcome is dropped | a cancelled append whose restored batch completes | the batch finishes | `outcomes` holds no entry for that ticket |

## 3. Work

| Task | Work |
|---|---|
| T1 | #1409: start one Worker per container test (or one per small group), measured against the job timeout. Keep the one-Worker suite for the tests that pass there. |
| T2 | #1463: detect a nested build in the wrapper and answer a typed error at once, not after 600 s. |
| T3 | #1478: remove the outcome when the restored batch completes or the ticket detaches; bound the map. |

## 4. Tests, drivers and oracles

| Test | Kind | Driver | Oracle |
|---|---|---|---|
| B1 | CI run | the Cloudflare job | expected outcome: every container test passes |
| B2 | fault | a doc-test that runs a nested Cargo build | expected outcome: a typed error before the timeout |
| B3 | stateful model | the producer proptest with a drop action | conservation: every ticket leaves `outcomes`, none lost |

## 5. Verify

```bash
foundation-ci run foundation_sandbox --step test
foundation-ci run foundation_ci
foundation-ci run foundation_core
```

## 6. Done when

- #1409, #1463 and #1478 are closed with evidence.
- The Cloudflare job runs every container test, or names the exact runtime limit.

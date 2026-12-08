---
id: releasability
trigger: after-story
order: 09
scope: the test suite and the continuous integration (CI) commands
severity: high
---

# Check 09: The suite does not hide a gap

## Purpose

Fail when the test suite hides a failing test.

A skipped test makes the suite report green while it hides a known gap. That is
worse than a red build. A known gap uses a strict expected-failure marker. The
marker runs every build. It turns red when the code is fixed.

This check finds:

- an ignored or skipped test, including a non-strict `xfail`, `@unittest.skip`,
  and `describe.skip`, `context.skip`, or `suite.skip`;
- a commented-out test;
- a discarded result in a test;
- `continue-on-error` on a CI job;
- a test exclusion filter in a CI command.

## Falsifies

The claim that a green suite means every agreed check ran.

## Prerequisites

- The repository has tests.
- `python3` is available.

## Commands

```bash
python3 .workbenches/ewe_desktop_ui/checks/09-releasability/check.py <repo>
```

## Expected observation

- exit code `0`
- `releasability: 0 problems`

## Failure meaning

- `an ignored Rust test`: remove `#[ignore]`. If the test is a known gap, use a
  strict expected-failure marker. The marker runs every build.
- `a skipped test`: remove the skip. Use an expected-failure marker for a known
  gap.
- `a non-strict expected failure`: use `xfail(strict=True)` or remove the marker.
- `a skipped unittest test` or `a skipped test`: remove the skip.
- `a CI test exclusion`: remove the filter. Run the test.
- `continue-on-error`: remove it. A failing test fails the job.
- `a commented-out test`: delete the comment or restore the test.
- `a discarded result in a test`: assert the result or handle the error. Do not
  use `let _ =` around a step.

Do not remove a test to make this check pass.

## Evidence for the fresh agent

Return the command, the exit code, the full output, and each file with a
problem.

---
id: stack-typescript
trigger: after-feature
order: 10
scope: every web package the feature changes
severity: high
---

# Check 10: The web package typechecks, lints, tests, and builds

## Purpose

Fail when the changed web package does not pass its own scripts.
The check runs the same scripts that the package declares.

## Falsifies

The claim that the changed package is clean under the project's web rules.

## Prerequisites

- `node` and the package manager are installed.
- `package.json` declares the scripts this check runs.

## Commands

```bash
PACKAGE_MANAGER=pnpm .workbenches/<name>/checks/10-stack-typescript/run.sh <package-directory>
```

## Expected observation

- every declared script exits `0`
- a missing script prints `SKIP: no <script> script`

## Failure meaning

- A type error: fix the type. Do not add `any` or `@ts-ignore` without the owner's agreement.
- A lint error: fix the rule violation.
- A test failure: send the failing test name and output to the worker.
- A build failure: report the first error and the file.

## Evidence for the fresh agent

Return the command, the exit code, and the last line of each script.
For a failure, return the first error and the full output.

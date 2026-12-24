---
id: 01-feature-map
trigger: workbench
order: 1
scope: foundation_core feature map
severity: high
---

# Check 01: Feature inventory

## Purpose

Check that the feature map matches the Cargo manifest and the CI package policy.

## Prerequisites

Python 3.11 or later. Run from the repository root.

## Command

```bash
python3 .workbenches/durable-promises-and-tasks/tasks/01-map-the-feature-matrix/check.py
```

## Expected observation

Exit 0 and print `PASS: foundation_core feature map matches the manifest and package policy.`

## Failure meaning

The feature declaration or the package settings differ from the map. Inspect the difference with the runner source.

## Evidence

Return the command, output and exit code. Review the recorded platform commands against the configuration and runner source.

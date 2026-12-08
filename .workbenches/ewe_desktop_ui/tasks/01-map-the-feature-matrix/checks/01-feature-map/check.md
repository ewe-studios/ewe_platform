---
id: 01-feature-map
trigger: workbench
order: 1
---

# Check 01 — Desktop matrix sources match Cargo metadata

## Purpose

Fail when Cargo reports different desktop workspace packages, declared features, or target dependencies from the manifests.
Fail when the command crate does not request the native tasks feature.

## Prerequisites

Use the assigned checkout, its configured Rust toolchain, and Python 3.11 or later.

## Command

Run from the repository root.

```bash
python3 .workbenches/ewe_desktop_ui/tasks/01-map-the-feature-matrix/checks/01-feature-map/check.py
```

## Expected observation

Exit code 0. The script prints `The desktop matrix sources match Cargo metadata.`

## Failure meaning

The metadata command failed, a manifest disagrees with Cargo, or the command crate lacks the native task dependency feature.

## Evidence

Report the command, exit code, and output. Include the specific mismatch or Cargo error for a failure.

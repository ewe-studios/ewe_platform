---
id: docs
trigger: workbench
order: 02
scope: every Markdown file in the workbench
severity: medium
---

# Check 02: The workbench documents resolve

## Purpose

Fail when a relative link points to a missing file, or a code fence is unbalanced.
A broken record cannot guide a fresh agent.
Use [Check 03](../03-scenario-parity/check.md) for executable acceptance evidence.

## Falsifies

The claim that every workbench document is readable as written.

## Prerequisites

- The workbench directory exists.

## Commands

```bash
python3 .workbenches/ewe_desktop_ui/checks/02-docs/check.py .workbenches/ewe_desktop_ui
```

## Expected observation

- exit code `0`
- `checked <n> files; 0 problems`

## Failure meaning

- `missing link target`: the link path is wrong or the file moved.
- `unbalanced code fence`: a code block has no closing fence.

## Evidence for the fresh agent

Return the command, the exit code, the full output, and the count of files.

---
id: git
trigger: workbench
order: 04
scope: the unit commit
severity: medium
---

# Check 04: The commit has no artificial-intelligence attribution

## Purpose

Fail when a commit message contains an artificial-intelligence (AI) attribution.
The owner's rule is that no commit or pull request names an AI tool.

## Falsifies

The claim that the unit commit follows the owner's attribution rule.

## Prerequisites

- The unit has a commit.
- `git` is available.

## Commands

```bash
.workbenches/ewe_desktop_ui/checks/04-git/check.sh <commit>
```

With no argument, the script checks `HEAD`.

## Expected observation

- exit code `0`
- `clean: <short hash> <subject>`

## Failure meaning

- `attribution found: <line>`: remove the line and amend the commit.
- `no commit`: commit the verified unit first.

The script rejects these strings, in any case:

- `co-authored-by: claude`
- `co-authored-by: codex`
- `generated with claude`
- `generated with codex`
- `claude-session:`
- `codex-session:`

## Evidence for the fresh agent

Return the command, the exit code, the full output, and the commit subject.

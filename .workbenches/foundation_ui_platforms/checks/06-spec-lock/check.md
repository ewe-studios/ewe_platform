---
id: spec-lock
trigger: after-feature
order: 06
scope: the agreed feature document and its executable specification
severity: high
---

# Check 06: The specification is frozen

## Purpose

Fail when an agreed feature document, scenario, example, or executable
specification changes after the owner accepts it.

The specification defines what done means. Implementation changes the system
until the specification passes. Implementation never changes the specification.

Only the owner can revise a story, an example, or a scenario. The owner must
identify the new behaviour or the correction and ask for the revision. An agent
never revises the specification on its own.

The lock records, for each agreed file, the commit that holds it, the git blob
object, and the SHA-256 of its content.

## Falsifies

The claim that the implemented system meets the agreed specification without a
change to the specification.

## Prerequisites

- The owner agreed to the feature document and its executable specification.
- The owner's approval is a user message in the session transcript.
- The agreed files are committed.
- The worktree is clean for those files.
- `git` and `python3` are available.

## Current scope

The [original lock](https://github.com/ewe-studios/ewe_platform/blob/06dc95a0f3d112dab0e826914fb9d334de40cb9f/.workbenches/foundation_ui_platforms/spec-lock.json) records 354 feature documents from 15 December 2026.
On 19 December 2026 the owner directs completion without a further approval step.
The coordinator converts that user message to the checker format. The temporary input contains only that message.
This instruction authorizes completion. It does not record a personal review of each case or a successful application test.

The [golden set check](../golden-set/check.md) lists 592 paths.
These include 118 stories, 354 numbered feature documents, 118 image lists and two asset inventories.
The feature documents contain the acceptance scenarios. The [visual check](../visual-reference/check.md) verifies the images against the inventories.
Preserve the locked commit in the branch history. A squash merge removes the ancestor that this check requires.

## Commands

Lock the agreed files once, after the owner agrees:

```bash
python3 .workbenches/foundation_ui_platforms/checks/06-spec-lock/check.py lock <repo> \
  .workbenches/foundation_ui_platforms/spec-lock.json \
  --session-id <session-id> \
  --approval-quote "<the owner's words that approve the specification>" \
  .workbenches/foundation_ui_platforms/stories/<xx-story>/features/<xx-feature>.md \
  tests/<feature>_spec.rs \
  tests/protocol_drivers/<feature>.rs
```

Check the lock at every gate and before every commit that changes the system:

```bash
python3 .workbenches/foundation_ui_platforms/checks/06-spec-lock/check.py check <repo> \
  .workbenches/foundation_ui_platforms/spec-lock.json
```

Use `--commit <sha>` with `lock` when the agreed files are not at `HEAD`.

## Expected observation

- exit code `0`
- `locked <n> files; 0 problems`

## Failure meaning

- `the working file differs from the locked content`: restore the agreed file.
  Implement the change in the system instead.
- `<n> later commit(s) touch it`: a commit after the lock changed the spec.
  Find the commit. If the owner asked for the change, relock after the owner
  agrees to the new content. If the owner did not ask, revert the change.
- `the locked blob changed in git history` or `the locked content hash does not
  match the locked commit`: the lock no longer matches the recorded commit.
  Restore the commit or investigate the history change.
- `the locked commit is not an ancestor of HEAD`: the history moved. Relock from
  the commit that the owner approved.
- `missing in the working tree` or `not tracked by git`: restore the file.
- `the approval quote is not a user message`: the owner did not ask for this
  revision. Stop. Do not relock.
- `lock requires --session-id and --approval-quote from the owner`: add the
  owner's approval quote and the session identifier.
- `uncommitted change`: commit the agreed file before you lock it.

A failure is never a reason to edit the locked file. Report to the owner that
the implementation cannot meet the agreed specification and that changing the
acceptance test would be the only way to make it pass. State that changing the
acceptance test to make the implementation pass is a violation. The owner
decides whether to correct the specification. Do not change the test to make
the implementation pass.

## Evidence for the fresh agent

Return the command, the exit code, the full output, and the locked file paths.

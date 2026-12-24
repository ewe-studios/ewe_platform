---
status: completed
completed: 2026-12-24
---

# Capture the running interface

## Goal

[Inspect the running interface](../../GOAL.md).

## Outcome

As an application author, I read measured facts from the open application and check the result after an edit.
I can reproduce a finding from the earlier snapshot.

## Example

I correct a skipped heading in an open browser page.
The new check passes.
The recorded first snapshot still produces the original finding.

I open the Hello application in a native window.
I read its named text and bounds and can see which area the capture shows.
When the observer supplies no heading levels, the inspection reports an unknown result.

## Feature

[Observe the open view](features/01-observe-the-open-view.md).

[Measurement and replay plan](plans/01-observe-the-open-view.md)

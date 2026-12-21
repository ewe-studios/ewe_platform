---
id: 83-message-scroller-coverage
trigger: during-writing
---

# Check MessageScroller records

## Purpose

Check the [story](../../STORY.md), its links, three features, matching plans and Kit sources.

## Prerequisites

Use Python 3 and Git on the Mac. Start in the workbench directory.
Use the Kit checkout and revision in the [task](../../../../tasks/01-component-stories/task.md).

## Command

```sh
python3 -B checks/story-coverage/check.py --story 83-message-scroller
```

## Expected observation and exit code

Expect one checked story, `Problems: 0` and exit code `0`.

## Failure meaning

Exit code `1` indicates a record, link or source problem. Exit code `2` indicates invalid arguments.

## Evidence

Save the command, revision, output and exit code. This check covers written records only.

Match the 23 [gallery cases](../../features/03-story.md#scenarios) to the local and server registrations in order.
Check the [visual comparison](../04-acceptance/visuals.md) for all seven sections.

---
id: 84-notification-coverage
trigger: during-writing
---

# Check Notification records

## Purpose

Check the [story](../../STORY.md), its links, three features, matching plans and Kit sources.

## Prerequisites

Use Python 3 and Git on the Mac. Start in the workbench directory.
Use the Kit checkout and revision in the [task](../../../../tasks/01-component-stories/task.md).

## Command

```sh
python3 -B checks/story-coverage/check.py --story 84-notification
```

## Expected observation and exit code

Expect one checked story, `Problems: 0` and exit code `0`.

## Failure meaning

Exit code `1` indicates a record, link or source problem. Exit code `2` indicates invalid arguments.

## Evidence

Save the command, revision, output and exit code. This check covers written records only.

Verify that the [gallery cases](../../features/03-story.md#scenarios) cover all eleven [measured sections](../04-acceptance/visuals.md) and both menus.

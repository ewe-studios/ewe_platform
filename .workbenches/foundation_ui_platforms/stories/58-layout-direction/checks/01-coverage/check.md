# LayoutDirection coverage

Trigger: during-writing.

## Purpose

Check that this story has the required records and links.

## Prerequisites

Run from the workbench directory with Python 3.

## Command

```sh
python3 -B checks/story-coverage/check.py --story 58-layout-direction
```

## Expected observation

The check reports this story with exit code 0.

## Failure meaning

A nonzero exit code identifies a missing or invalid record.

## Evidence

- [Story](../../STORY.md)
- [Source evidence](../../research/01-source.md)

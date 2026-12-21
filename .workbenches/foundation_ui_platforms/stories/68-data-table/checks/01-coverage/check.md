# DataTable coverage

Trigger: during-writing.

## Purpose

Check that this story has the required records and links.

## Prerequisites

Run from the workbench directory with Python 3.

## Command

```sh
python3 -B checks/story-coverage/check.py --story 68-data-table
```

## Expected observation

The check reports this story with exit code 0.

## Failure meaning

A nonzero exit code identifies a missing or invalid record.

Compare all [27 cases](../../features/03-story.md#scenarios) with the two delivery modes separately.
The record check cannot establish visible behavior.

## Evidence

- [Story](../../STORY.md)
- [Source evidence](../../research/01-source.md)

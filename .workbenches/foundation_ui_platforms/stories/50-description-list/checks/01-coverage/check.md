# Coverage check for DescriptionList

## Purpose

Check that the numbered DescriptionList story contains its features, proposed plans, and source evidence.

## Trigger

during-writing

## Prerequisites

Use Python 3 and run from the foundation_ui_platforms workbench directory.

## Command

```sh
python3 -B checks/story-coverage/check.py --story 50-description-list
```

## Expected observation

The checker accepts the numbered story and exits with code 0.

## Failure meaning

A nonzero exit code identifies a missing or invalid coverage record. Read the checker output and repair the named record.

## Evidence

- [Story](../../STORY.md)
- [Source evidence](../../research/01-source.md)

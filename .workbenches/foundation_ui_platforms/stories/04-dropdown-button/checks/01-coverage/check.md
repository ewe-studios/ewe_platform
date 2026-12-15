# Check Dropdown Button story coverage

Trigger: during-writing

## Purpose

Check the story, its three features and plans, and the links to source evidence.

## Prerequisites

Run from the foundation user interface workbench directory.
Use Python 3 and the workbench story coverage checker.

## Command

```sh
python3 -B checks/story-coverage/check.py --story 04-dropdown-button
```

## Expected observation and exit code

The checker reports coverage for `04-dropdown-button` and exits with code 0.

## Failure meaning

A nonzero exit identifies a missing record, link or coverage requirement.

## Evidence

[Story](../../STORY.md) · [Source evidence](../../research/01-source.md)

This check covers the specification records. The feature plans define the product checks.

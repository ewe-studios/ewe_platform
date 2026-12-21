# 01 Coverage for CandlestickChart

Trigger: during-writing

## Purpose

Detect missing records, broken links, incorrect Kit references and incomplete scenario steps for CandlestickChart.

## Prerequisites

Use Python 3, Git and the local Kit checkout from the [assignment](../../../../tasks/01-component-stories/task.md).
Start in `.workbenches/foundation_ui_platforms`.

## Command

```sh
python3 -B checks/story-coverage/check.py --story 115-candlestick-chart
```

## Expected observation and exit code

The report checks one story and shows zero problems. The command exits with code 0.

## Failure meaning

A nonzero exit code indicates a record problem or an unavailable prerequisite.
Read each diagnostic before repeating the check.

## Evidence

Return the command, output, exit code and Kit revision. This check does not exercise the product.

[Story](../../STORY.md)

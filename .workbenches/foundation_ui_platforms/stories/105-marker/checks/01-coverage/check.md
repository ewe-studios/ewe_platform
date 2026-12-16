# 01 Coverage for Marker

Trigger: during-writing

## Purpose

Detect missing records, broken links, incorrect Kit references and incomplete scenario steps for Marker.

## Prerequisites

Use Python 3, Git and the local Kit checkout from the [assignment](../../../../tasks/01-component-stories/task.md).
Start in `.workbenches/foundation_ui_platforms`.

## Command

```sh
python3 -B checks/story-coverage/check.py --story 105-marker
```

## Expected observation and exit code

The report checks one story and shows zero problems. The command exits with code 0.

## Failure meaning

A nonzero exit code indicates a record problem or an unavailable prerequisite.
Read each diagnostic before repeating the check.

## Evidence

Return the command, output, exit code and Kit revision. This check does not exercise the product.

[Story](../../STORY.md)

[Section measurements and limits](../../checks/04-acceptance/visuals.md) · [Light Kit image](../../../../design/explorer-review/reference/light/44-marker.jpg)

Run all 13 [gallery cases](../../checks/04-acceptance/gallery.feature) in both modes.
Compare ten sections and 34 rows. Keep Retry with the failed send only.
The Status failure has no action. Neither button has a Kit callback.
The loading examples appear together. Exclude Project files, Start loading and reset controls from detail.

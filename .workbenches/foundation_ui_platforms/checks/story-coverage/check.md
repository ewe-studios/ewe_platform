---
id: story-coverage
trigger: during-writing
scope: numbered component stories and Kit source assignments
---

# Check component story coverage

Use this check when you write a component story or change the [source map](../../source-map.md).
It compares the [task assignments](../../tasks/01-component-stories/task.md) with the local Kit sources.

## Prerequisites

Use Python 3 and Git on the Mac. Open the workbench directory.
Use the Kit revision in the task at `/Volumes/MacSSD/GitSources/src.Rust/src.gpui/gpui-kit`.
For a different checkout location, add `--kit` and its path.

## Commands

Check one assigned story while other writers work.

```sh
python3 -B checks/story-coverage/check.py --story 02-button
```

Check all component stories and the source map before delivery.

```sh
python3 -B checks/story-coverage/check.py
```

Verify that the check requires a named Rule before each Scenario or Scenario Outline.

```sh
python3 -B -m unittest discover -s checks/story-coverage
```

## Expected result

Expect `OK` from the regression tests.
Expect `Problems: 0` and exit code `0` from the story checks.
The current task has 118 component stories. The check leaves Story 01 unchanged and excludes it from this count.
Both commands compare the gallery registrations with the complete assignment list.
Each selected story links to three features, three matching plans, a source note and a writing check.
Each feature has a Gherkin rule with named scenarios and ordered Given, When and Then steps.
The check resolves pinned Kit source links from each research note against the local checkout.
The gallery feature names the registered type when one exists.

The full check reads module declarations, showcase examples and gallery registrations from Kit.
The current revision has 82 Base modules, 87 Component modules including inline actions, 45 examples and 84 gallery registrations.
Each source needs one row that links to an assigned story.
The check verifies local Markdown file paths. It skips heading anchors and remote destinations.
Review the meaning of each scenario and the choice of shared module owner separately.

## Failure and evidence

Exit code `1` means a source, assignment, record or link fails a check. Read the reported path and reason.
Exit code `2` means the command or story selection is invalid.
Record the command, Kit revision, output and exit code with the task evidence.

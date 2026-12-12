---
id: source-map
trigger: workbench
scope: story documents and local GPUI Kit sources
---

# Check the story source map

Run this check from the assigned worktree. Pass the path to the local Kit checkout.

```bash
python3 .workbenches/foundation_ui_platforms/checks/source-map/check.py \
  /Volumes/MacSSD/GitSources/src.Rust/src.gpui/gpui-kit
```

The check uses the standard Python library and Git. It reads files from disk.
The Kit head must match the revision in the [workbench](../../WORKBENCH.md).

The check compares the [source map](../../source-map.md) to the gallery and Base source lists.
It checks for duplicate, missing and unknown names.
It also checks the story links, the paired feature and plan files, and the order of the Gherkin steps.
It tests that relative Markdown link paths resolve.

Expect exit code `0` with eight stories, at least 25 scenarios, 83 Kit panels and 45 Base examples.
Any reported problem gives exit code `1`.
Use the [release conditions](../../RELEASE.md) to verify host behavior.

---
id: source-map
trigger: workbench
scope: story documents, component catalogs and local GPUI Kit sources
---

# Check the story source map

Run this check from the assigned worktree. Pass the path to the local Kit checkout.

```bash
python3 .workbenches/foundation_ui_platforms/checks/source-map/check.py \
  /Volumes/MacSSD/GitSources/src.Rust/src.gpui/gpui-kit
```

The check uses the standard Python library and Git. It reads files from disk.
The Kit head must match the revision in the [workbench](../../WORKBENCH.md).

The check reads file module declarations from `crates/base/src/lib.rs` and `crates/component/src/lib.rs`.
It reads panel registrations from the gallery and examples from the Base showcase.
The [source map](../../source-map.md) and each story catalog must assign each name to one story.
The check reports duplicate, missing, unknown and misplaced names.
Each catalog row needs seven nonempty fields. Its source anchor must name a line with text in the source for that row.
The check verifies the visible module lists and direct catalog links in the [workbench](../../WORKBENCH.md) and each story.
The [root catalog](../../catalog.md) must show the same module names and deliverables as the story catalogs.
The check also verifies feature and plan pairs, Gherkin step order, and relative Markdown link paths.

Expect exit code `0` with eight stories and at least 25 scenarios.
The inventory contains 81 Base modules, 86 Component modules, 83 panels, and 45 Base examples.
Any reported problem gives exit code `1`.
Use the [release conditions](../../RELEASE.md) to verify host behavior.

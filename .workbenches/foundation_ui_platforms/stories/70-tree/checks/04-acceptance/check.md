# Tree gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs)

Run all 14 scenarios in both delivery modes. Compare the [section measurements](visuals.md) with the light capture.
Use the Mac checkout only for the repository case. Other cases use the fixed browser sample.
Do not substitute Documents or Project brief.pdf. Record unavailable fixtures and missing observations as gaps.

- [View 1](../../../../design/explorer-review/reference/light/83-tree.jpg)

## Desktop verification limits

The desktop host opens the same Explorer in both modes. It cannot select the browser sample or the captured Mac directory.
The existing Documents example cannot satisfy either dataset. Keep the repository case separate from the 13 browser cases.
The proposed driver addresses unique sample rows as `tree-select-{label}`, with `-icon` and `-label` children.
It reads the icon source as Folder, FolderOpen or File. Inline drawings do not expose this value.
The driver expects `tree-title`, `tree-rename-shortcut` and a combined path label. Confirm these names when the product exposes them.
It compares the initial clipboard value with the final value. It cannot seed Before or read the command log.
Confirm one Rename, Delete, Copy Name or Copy Path request for the selected file. Confirm zero requests on Escape.
Check that no editor opens and no file changes on disk. Inspect unnamed controls and extra menu entries manually.
See [the visual review](visuals.md#open-observations) for the remaining appearance checks.

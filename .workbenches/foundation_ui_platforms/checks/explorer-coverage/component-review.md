# Component review on 20 December 2026

The three workers compare 118 component stories with the Explorer source, test definitions and visual references.
Story 01 covers language across components. The component count starts at story 02.

| Worker | Stories | Count | Example finding |
| --- | --- | ---: | --- |
| explorer_controls | [Button to Color Picker](stories-02-40.md) | 39 | Settings shows Auto Update and Reset. The gallery also needs Appearance, General, Font and search. |
| explorer_inputs | [Color Select to Dialog](stories-41-79.md) | 39 | The [Tabs results](../explorer-test-migration/browser-catalog.md#tabs-rerun-on-20-december-2026) supersede ten earlier failures. Both widths pass. |
| explorer_lint | [Diff to Avatar Group](stories-80-119.md) | 40 | Message Scroller has manual controls. The story also checks automatic scrolling as messages arrive. |

The [Avatar measurements](../desktop-avatar-review/measurements.md) cover four sizes in two modes. Another 41 gallery cases still need results.

## Read the evidence

The [golden set](../../golden-set.md) defines the expected behavior.
The tables describe source evidence at the time of review. The review includes local drafts.
A local draft has no published link. A file with local changes links to its published version.
The review does not change any approved example or authorize a new design.

1. Open the story and compare its base, style and gallery features.
2. Check the reference images and the required actions. An image cannot prove undo order or touch behavior.
3. Compare the source and test evidence. A test definition alone cannot prove that the test passes.
4. Run each applicable case locally and through the server. Record the platform, result and capture.
5. Apply the [release conditions](../../RELEASE.md) before you mark a component complete.

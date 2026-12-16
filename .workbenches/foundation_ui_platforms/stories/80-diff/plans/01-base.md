# Diff — base behavior plan

The previous plan records approval on 15 December 2026. This correction awaits review. Product work remains paused.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Start each [gallery case](../checks/04-acceptance/gallery.feature) with fresh data.
2. I choose Next change twice. Check that the targets in order are lines 12 and 21 of the first file.
3. I choose Source file. Check that both change commands are disabled.
4. Compare the [Kit opening view](../../../design/explorer-review/reference/light/24-diff.jpg) separately from interactive results.

## implementation plan

Track supplied lines separately from omitted lines. Expand all preserves the context setting. Collapse all restores it.

Derive changed groups from source rows. Wrap at the end. Exclude mode changes without source rows.
Keep line selection separate from annotations and search spans.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

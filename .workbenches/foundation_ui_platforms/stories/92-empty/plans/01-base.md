# Empty — base behavior plan

The earlier plan records approval on 15 December 2026. This revision awaits review. Implementation remains paused.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Open a fresh example for each [gallery case](../checks/04-acceptance/gallery.feature).
2. Start with all three results and an empty field. Type Archive. Check that No projects found replaces every row.
3. Start again with all three results and an empty field. Type wEb. Check that only Website remains.
4. Repeat in Local and signed Server modes. Record differences separately.

## implementation plan

1. The page owns the filter. It compares lowercase names with the lowercase query.
2. Preserve this rule. Archive removes every row and wEb matches only Website.
3. Compare the [light capture](../../../design/explorer-review/reference/light/29-empty.jpg) with the first three panels.
4. Check later sections against the [source](../research/01-source.md). Record missing captures separately.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

# Avatar gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/06-avatar.jpg)

## Run the gallery cases

Use the [measurements and manual checks](visuals.md) with the [scenarios](../../features/03-story.md#scenarios).

**Pending local test mapping.** The paths and case names below refer to the local worktree. This documentation update excludes the revised tests.

Run the desktop cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/avatar/desktop.rs`) in Local and in-process Server modes.
Open a fresh panel for each case. Record each menu choice separately.
Compare the complete detail page. Run preview removal, failed loading, restoration, Back and Reset separately.
Reject preview controls on the detail page. Record manual evidence before reporting visual agreement.

## First view evidence

Run `initial_portraits_have_the_original_images_without_a_theme_change` in each desktop mode.
This case checks all twelve picture positions in a fresh fixture.
It compares the original file fingerprints and rejects recorded text fallbacks.
The group integration check compares the paint order, clipping bounds and all four corners.
The custom portrait integration check compares all four border widths and radii.
The desktop observer cannot read final image pixels, a loading fill or the shadow layer.
Use the [first frame comparison](visuals.md#first-settled-frame) to check those results manually.
Record separate results for Local and signed Server. The in-process Server check does not verify a signed connection.

| Mode | First frame and recording | Twelve picture comparisons | Overlap and clipping | Custom shadow |
| --- | --- | --- | --- | --- |
| Local | Pending | Pending | Pending | Pending |
| Signed Server | Pending | Pending | Pending | Pending |

# Spinner gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs)

Run all five cases in Local and signed Server modes. Compare [positions and states](visuals.md) at Medium before changing size.

The desktop checks use named section frames and zero-based symbol names such as `spinner-color-0`.
The drawing checks read `loader-0` through `loader-7` or `loader-circle` from the painted paths.
These names describe proposed test targets. The current task controls do not supply them.
The checks sample each 100 milliseconds through 900 milliseconds. Compare angles modulo one turn.
Allow one pixel for frame and symbol positions. Compare heading ink separately from text boxes.
Record signed transport verification and exact action counts separately.

- [View 1](../../../../design/explorer-review/reference/light/70-spinner.jpg)

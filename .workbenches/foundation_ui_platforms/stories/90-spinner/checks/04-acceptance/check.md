# Spinner gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs)

Run all ten examples in Local and signed Server modes. Compare [positions and states](visuals.md) at Medium before changing size.

The desktop checks use named section frames and zero-based symbol names such as `spinner-color-0`.
The drawing checks read `loader-0` through `loader-7` or `loader-circle` from the painted paths.
These names describe proposed test targets. The current task controls do not supply them.
The checks sample each 100 milliseconds through 900 milliseconds. Compare angles modulo one turn.
Allow one pixel for frame and symbol positions. Compare heading ink separately from text boxes.
Record signed transport verification and exact action counts separately.

- [View 1](../../../../design/explorer-review/reference/light/70-spinner.jpg)

## Rust correspondence

Run the same checks in the `local` and `in_process_server` modules.
The size examples describe successive choices in one gallery. Keep the same instance across the four rows.
Reopen the menu before each choice. Check that only the preceding selection has a checkmark.
For a separate replay, establish the starting size before opening the menu.

| Gallery example | Rust check and observation |
| --- | --- |
| Open Spinner | `open_spinner` checks Medium, layout, absent controls and motion. |
| Compare one rotation | `compare_one_rotation` samples steps 1 through 8. |
| Observe the next cycle | `compare_one_rotation` continues to step 9 using the same clock and initial angles. |
| Medium to XSmall | `change_page_size` selects index 0 and checks 12 pixels. |
| XSmall to Small | `change_page_size` continues with index 1 and checks 14 pixels. |
| Small to Large | `change_page_size` continues with index 3 and checks 24 pixels. |
| Large to Medium | `change_page_size` returns to index 2 and checks 16 pixels. |
| Compare the visible headings and descriptions | `read_descriptions` checks the page text and five section pairs. |
| Compare both rotating shapes | `compare_rotating_shapes` checks the radial Loader and both moving rings. |
| Compare shapes with reduced motion | `compare_shapes_with_reduced_motion` calls `compare_static_shapes` at cumulative times of 100, 400 and 900 milliseconds. |

# Badge gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/07-badge.jpg)

Use the [measured visual comparison](visuals.md) for each group.
Check the Badge detail separately from the application preview.
Run the desktop cases from the assigned worktree.

```sh
cargo test --locked -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- badge::desktop:: badge_integration:: badge::application_preview::
```

The desktop cases exercise Local and in-process Server. Check signed Server separately.
Compare glyph shapes, image loading and overall spacing in the running window.

## Review on 16 December 2026

The Mac review compares the Kit source with the original light screenshot.
The previous desktop checks use portraits of 32, 36, 44 and 52 pixels.
Kit specifies 16, 24, 48 and 80 logical pixels. The desktop checks now use those values.
The current Badge detail supplies initials and separate application controls. The gallery requires pictures and a Size menu.

A temporary test supplies a matching Medium observation to the shared assertions. The assertions accept it.
Eight independent changes each cause a failure.

- Move the Icon group away from the center.
- Change a Medium portrait width to 44.
- Remove Nested.
- Exchange Badge icon and Dot.
- Remove a nested portrait.
- Put a digit in the dot.
- Add Reset to the detail.
- Move a lower symbol down four pixels.

These checks test the assertions. They do not verify the live application or the desktop driver.

## Independent case map

Run the following cases separately in Local and in-process Server.
Each case starts from a fresh view. A description failure must leave the layout cases executable.

| Check | Cases |
| --- | --- |
| Page description | `page_description_explains_the_unread_indicator` |
| Six groups at Medium | `gallery_matches_the_reference` |
| Menu order and selection | `opening_size_marks_only_medium` |
| Sizes and retained markers | `extra_small_becomes_selected`, `small_becomes_selected`, `large_becomes_selected`, `medium_becomes_selected_again` |
| Unrelated application actions | `gallery_excludes_application_controls` |
| Nested geometry | `size_changes_keep_the_two_indicators_apart` |
| XSmall paint | `local_xsmall_indicator_backgrounds`, `server_xsmall_indicator_backgrounds` |
| Small paint | `local_small_indicator_backgrounds`, `server_small_indicator_backgrounds` |
| Medium paint | `local_medium_indicator_backgrounds`, `server_medium_indicator_backgrounds` |
| Large paint | `local_large_indicator_backgrounds`, `server_large_indicator_backgrounds` |

Each paint case checks the frontmost visible rectangle at each marker center.
It compares the bounds, clipping region and expected background with the [reference](visuals.md).
The rectangle checks do not prove that text, images and vector paths draw correctly.

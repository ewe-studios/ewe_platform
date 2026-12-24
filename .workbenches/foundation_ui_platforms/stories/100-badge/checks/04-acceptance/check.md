# Badge gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/07-badge.jpg)

Use the [measured visual comparison](visuals.md) for each group.
Check the Badge detail separately from the application preview.
Run the desktop cases from the assigned worktree.

```sh
cargo test --locked -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- badge visual_component_routes_draw_and_restore_each_card_in_one_session --test-threads=1
cargo test --locked -p component_explorer --features desktop-headless-acceptance --test integration -- signed_badge
```

The desktop cases exercise Local and in-process Server. The integration test checks signed Size actions.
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
| Six groups at Medium | `gallery_matches_the_reference`, `medium_gallery_places_six_examples_in_the_kit_column` |
| Menu order and selection | `opening_size_marks_only_medium` |
| Sizes and retained markers | `extra_small_becomes_selected`, `small_becomes_selected`, `large_becomes_selected`, `medium_becomes_selected_again` |
| Unrelated application actions | `gallery_excludes_application_controls` |
| Nested geometry | `size_changes_keep_the_two_indicators_apart` |
| XSmall paint | `local_xsmall_indicator_backgrounds`, `server_xsmall_indicator_backgrounds` |
| Small paint | `local_small_indicator_backgrounds`, `server_small_indicator_backgrounds` |
| Medium paint | `local_medium_indicator_backgrounds`, `server_medium_indicator_backgrounds` |
| Large paint | `local_large_indicator_backgrounds`, `server_large_indicator_backgrounds` |

Each paint case checks the frontmost visible rectangle at each marker center.
The renderer can draw a rounded rectangle in strips.
Check that the strips do not overlap and that their masks cover the whole rectangle.
Compare all strip backgrounds with the [reference](visuals.md).
The rectangle checks do not prove that text, images and vector paths draw correctly.

## Desktop measurements

The six frames share center column 698 in a 1141 × 1399 window.
Their top edges start at rows 220, 338, 488, 638, 788 and 938.
Check the selected menu item before and after each change. Only that item shows a check mark.
Compare its accessible selection with its label.

Each size check compares 17 backgrounds, the six white outlines and eight symbol images.
Check the image source, size, position and painted color. Review the final artwork in the captures.

### Nested indicators

Kit draws the lower symbol first. A count or dot can then cover it at some sizes.
Keep the reference offsets unless the two indicators intersect.
Move the upper marker up by the smallest distance that clears the lower symbol.
Keep the portrait and symbol sizes fixed for that selection.

| Size | Nested portrait | Upward change in pixels |
| --- | --- | ---: |
| XSmall | First | 10 |
| Small | First | 2 |
| XSmall | Third | 4 |
| Large | Fourth | 6 |

The editable preview uses the Visuals category. Check Inbox, Clear, Reset and the Document pin there.
The detail page keeps its fixed counts when Size changes to Large.

## Mac automated results on 20 December 2026

The simulated desktop passes 28 gallery cases, 18 application preview cases and 15 integration cases.
Six workflow tests pass. They cover the Inbox limit, fixed Large counts and focus after return.
Local and in-process Server each pass the four size checks for all 17 backgrounds.
Each selection shows one check mark and exposes one selected choice to assistive technology.
The Large sun sits over a portrait of the same size. Compare its front outline with white.

At 390 × 1399, each of the six rows stays centered inside its frame at all four sizes.
Each menu choice stays in view. Both delivery modes pass this check.
The shared Visuals route checks the Size control on Avatar and Badge. It restores focus on each card.
The signed session test passes all four size changes and preserves the counts.
These results cover automated checks. Record visual comparisons separately.

# Badge gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs)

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

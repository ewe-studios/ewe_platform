# Desktop Tag findings

## 15 December 2026

Readers need to recognize Danger with or without a filled background.
The original Explorer changes one tag in place. A reader cannot compare both styles in one view.

The [reference story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L30-L210) starts at Medium.
The [toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs) changes all five groups together.
The [Tag control](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/tag.rs#L240-L278) gives XSmall and Small the same text size and spacing.
Medium and Large use more padding. Large also uses larger text.

| Group | Reference examples |
| --- | --- |
| Default | Tag, Secondary, Danger, Success, Warning, Info and Custom. Custom has an indigo background. |
| Outline | The same seven labels have clear interiors and visible borders. |
| Rounded | The six standard labels have fully rounded ends. |
| Square | The same six labels have square corners. |
| Colors | The row wraps after the available width, up to 640 pixels. It contains 18 named colors. |

The [color list](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/color.rs) returns 19 names. It excludes Black and White.
The [story filter](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L193-L206) removes Gray.
The five groups contain 44 tags in total.

The first fixture build tries to move the desktop host between threads.
The desktop must stay on the thread that creates it.
The specification macro also requires a recognized test attribute. It rejects `runtime::test`.
See the [verification record](progress.md).

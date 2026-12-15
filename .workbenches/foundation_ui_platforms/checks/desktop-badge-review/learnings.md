# Badge counts and status icons

The reader needs the exact unread count when the displayed count stops at 99.
The [reference control](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/badge.rs) hides a zero count.
It limits the number on screen to 99+. A dot or an icon can appear without a count.
The [desktop checks](progress.md) compare visible text with accessible names.

## Reference examples

The [story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L54-L222) starts at Medium.
The [size menu](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs) offers XSmall, Small, Medium and Large.
The Explorer uses four selected-state buttons and local initials in place of remote portraits.
Menu interaction and remote image loading are outside these checks.

| Example | Configured result |
| --- | --- |
| Icon | The bell shows 3. The inbox shows 99+ for 103. |
| Count | Two avatars repeat the same count comparison. |
| Badge icon | A cyan check and a yellow star occupy the lower corner of separate avatars. |
| Dot | The story sets a count of 1, but the dot displays no digit. |
| Color | A blue 3 and a green dot use the same avatar. |
| Nested | Large counts 212 and 2 sit above a check and a star. The second avatar stays large. |
| Nested | A green 3 sits above an asterisk. A red dot sits above a sun on a small avatar. |

## Placement

The existing desktop host places icons beside text. This keeps the Document pin clear of its label.
An avatar needs a lower corner for the icon and an upper corner for the count.
The [Badge builder](../../../../backends/foundation_ui/src/components/visuals.rs) makes the icon overlay optional.
The [desktop host](../../../../backends/foundation_ui_native/src/desktop/host/decorations.rs) uses the trailing edge for both reading directions.
The compact icon diameters are 10 pixels. Medium uses 16 pixels and Large uses 24 pixels.
A styled dot keeps its 6-pixel diameter.

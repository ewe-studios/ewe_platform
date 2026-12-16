# Source evidence for Pagination

The Kit checkout uses revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The [coverage finish rule](../../../checks/explorer-coverage/README.md#finish-rule) defines the gallery comparison.

- [Explorer coverage](../../../checks/explorer-coverage/05-collections.md#pagination)
- [Kit component](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/pagination.rs)
- [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L50)
- [Kit Base module](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/pagination.rs)

## Behavior evidence

The default example has ten pages. Other examples cover visible-page limits, compact style and disabled input.

## Registration

The Kit gallery registers [PaginationStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L117) as the dedicated panel.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/51-pagination.jpg)

## Layout and actions

Use these paths in the same Kit checkout as the linked example.

| Source | Evidence |
| --- | --- |
| `crates/story/src/stories/pagination_story.rs` | Three independent page values start at 5, 1 and 3. Disabled stays at 4. Only Visible Pages has a caption. |
| `crates/story/src/lib.rs` | StorySection centers the content. The size menu lists XSmall, Small, Medium and Large. |
| `crates/component/src/group_box.rs` | The outlined group sets the title gap, border and padding. |
| `crates/base/src/pagination.rs` | The item calculation preserves endpoints. The limit of ten gives six initial numbers for fifty pages. |
| `crates/component/src/pagination.rs` | The current page has an outline. Each gap opens the omitted range. Compact omits numbers and visible labels. |
| `crates/component/src/button/button.rs` and `crates/component/src/sizing.rs` | Medium and Large share a height. Small to Large demonstrates growth. |

[Measured Kit layout](../checks/04-acceptance/visuals.md)

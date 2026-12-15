# Desktop Avatar source audit

The [panel outcome](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/06-understand/catalog.md) requires image removal and group overflow.
The original action supplies an invalid image. Removal omits the source entirely.
The [public Avatar control](../../../../backends/foundation_ui/src/components/visuals.rs#L298-L330) then renders JL as text.
The desktop loader handles failed images separately. Both paths need tests.

## Pinned examples

- The [toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L580-L610) selects XSmall, Small, Medium or Large. Medium starts selected.
- The [size helper](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/avatar/mod.rs#L11-L18) maps these choices to 16, 24, 48 and 80 pixels.
- [Image](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L80-L89) uses a named portrait and an unnamed portrait.
- [Fallback](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L92-L101) shows Jason Lee’s initials, the [default user icon](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/avatar/avatar.rs#L36) and a building icon.
- [Group](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L104-L121) takes six entries from [eleven sources](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L14-L26), then uses all eleven.
  The [default limit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/avatar/avatar_group.rs#L24-L30) shows three. The second group shows five and an ellipsis.
  The [renderer](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/avatar/avatar_group.rs#L78-L111) overlaps portraits by 30 percent and preserves reading order.
- [Custom shape and style](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L124-L143) use fixed 100-pixel portraits.
  The first has a 20-pixel corner radius. The second has a 3-pixel foreground border and a small shadow.

## Desktop differences

Explorer reuses one bundled portrait. The reference uses different remote portraits.
Explorer uses four buttons for size selection and two inline icons for placeholders.
The first group can show an ellipsis. The separate initials group keeps its numeric overflow count.
The second group always shows an ellipsis.

The [image loader](../../../../backends/foundation_ui_native/src/desktop/host/image.rs#L51-L62) forces a circular crop inside the rounded frame.
The [style handler](../../../../backends/foundation_ui_native/src/desktop/style.rs#L127-L209) lacks negative horizontal margins and a general shadow setting.
The custom frame has a 20-pixel radius. The second frame has a 3-pixel border.
The image crop, shadow and group overlap remain open.

## Test migration

The acceptance driver can report portrait presence, initials, member visibility and indicators from the simulated desktop.
Renderer checks keep image sources, role fields and exact sizes.
Both checks use the [same panel setup](../explorer-test-migration/avatar.md).
The gallery's invalid-image case still covers load failure separately from removal.

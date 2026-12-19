# Carousel source index

This index links reference material for review. It records no owner approval or product result.

## Questions and answers (Q&A)

**Where does the example run?** Kit registers `CarouselStory` for this panel.

**What needs comparison?** Compare basic, custom, multiple-item and vertical controls. Test wrapping separately. Use Go to first and Go to last in Controlled.

## Evidence

[Explorer coverage](../../../checks/explorer-coverage/06-visuals.md#carousel) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L78)
- [crates/story/src/stories/carousel_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs)
- [crates/component/src/carousel/state.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/carousel/state.rs)

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/12-carousel.jpg)
- [Light Kit capture continuation 2](../../../design/explorer-review/reference/light/12-carousel-page2.jpg)

[Story](../STORY.md)


## Vertical clipping

Kit uses GPUI 0.3.0 at the pinned gallery revision. These source locations explain the missing Vertical arrows.

1. The story sets a 192-point viewport, caps its width at 256 points and adds three half-height items. [Vertical story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L255-L278)
2. The carousel root renders the clipped slide viewport and the controls as siblings. [Render tree](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/carousel/carousel.rs#L466-L497)
3. The controls sit 16 points beyond the viewport. Their visibility is independent of hover. [Control placement](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/carousel/carousel.rs#L735-L798)
4. The StorySection wrapper sets horizontal overflow to hidden on the outlined GroupBox surface. [Section wrapper](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L442)
5. The surface has a one-point border and 16 points of padding at default scale. [GroupBox surface](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/group_box.rs#L141-L178)
6. GPUI applies the border interior as the vertical clip even when only horizontal overflow is hidden. [Overflow mask](https://docs.rs/crate/gpui/0.3.0/source/src/style.rs#638)
7. GPUI clips paint and intersects button hit areas with the effective mask. Both button boxes fall outside the surface interior. [Paint and hitbox setup](https://docs.rs/crate/gpui/0.3.0/source/src/elements/div.rs#2658) · [Hit test](https://docs.rs/crate/gpui/0.3.0/source/src/window.rs#1185)

The carousel root can take focus through Tab or a card click. A card click suppresses the keyboard ring until focus leaves.
With focus, Up and Down move within Vertical. Left and Right leave its cards in place.
Home selects the first item. End selects the last item and shows 2 above 3.
[Root focus and key handlers](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/carousel/carousel.rs#L103-L205)

The viewport handles vertical mouse drag, wheel and trackpad input. A new scroll gesture at a matching edge can reach the outer page.
[Scroll handling](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/carousel/scroll_mask.rs#L115-L227)

A clipped button can still register for keyboard focus in the source. Check actual tab order and activation separately.
[Button focus and activation](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/button.rs#L935-L970)

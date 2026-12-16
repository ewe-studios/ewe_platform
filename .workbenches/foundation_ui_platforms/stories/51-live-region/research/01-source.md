# LiveRegion source

The Kit registers [LiveRegionStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L108) for LiveRegion.

The reference implements this contract in the component layer. The base feature specifies the result through a headless check.

- [Explorer coverage](../../../checks/explorer-coverage/01-language.md#liveregion)
- [Themed reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/live_region.rs)
- [Example source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/live_region_story.rs)

The links use Kit revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`. Coverage records contain the current verification status.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/42-liveregion.jpg)

The [light image measurements](../checks/04-acceptance/visuals.md) cover the initial state.
The story owns the count and failure flag. The Kit component receives text and priority.
The platform announces changed nonempty text on a stable node. Empty text and unchanged text produce no speech.

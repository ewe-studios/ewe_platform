# Source evidence for Combobox

The Kit checkout uses revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The [coverage finish rule](../../../checks/explorer-coverage/README.md#finish-rule) defines the gallery comparison.

- [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#combobox)
- [Kit component](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/combobox.rs)
- [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L329-L990)
- [Kit Base module](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/combobox.rs)

## Behavior evidence

Default, Multiple, Check icon, Custom trigger, Pinned items and Rich items use Next.js, SvelteKit, Nuxt.js, Remix and Astro.
Badges, Maximum selections, Overflow and Count use React, Nextjs, Angular, VueJS, Django, Astro, Remix, Svelte, SolidJS and Qwik.
The first two pinned rows always show checks. They do not set the initial trigger value.
The university action rebuilds the four original choices with the current query as the fifth choice.
The custom trigger receives Select framework. Select... is the fallback for a missing placeholder.

## Registration

The Kit gallery registers [ComboboxStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L84) as the dedicated panel.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/18-combobox.jpg)
- [Light Kit capture continuation 2](../../../design/explorer-review/reference/light/18-combobox-page2.jpg)

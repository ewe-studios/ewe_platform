# ThemeColors source index

This index links reference material for review. It records no owner approval or product result.

## Questions and answers (Q&A)

**Where does the example run?** Kit registers `ThemeColorsStory` for this panel.

**What needs comparison?** Compare the preview with the active theme before and after Set Theme. Inspect the active Check in the theme selector. Options controls inheritance and expansion.

## Evidence

[Explorer coverage](../../../checks/explorer-coverage/01-language.md#themecolors) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L145)
- [crates/story/src/stories/theme_story/color_theme_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs)
- [crates/component/src/theme/registry.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/registry.rs)

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/78-theme-colors-visual-only.jpg)
- [Light Kit capture continuation 2](../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page2.jpg)
- [Light Kit capture continuation 3](../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page3.jpg)
- [Light Kit capture continuation 4](../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page4.jpg)

[Story](../STORY.md)

## Supporting source

- [story/src/stories/theme_story/mapper.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/mapper.rs)
- [story/src/stories/theme_story/checkerboard.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/checkerboard.rs)
- [component/src/theme/default-theme.json](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json)
- [component/src/theme/schema.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/schema.rs)
- [component/src/clipboard.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/clipboard.rs)

The four [measured images](../checks/04-acceptance/visuals.md) define the visible Default Light set. The source defines transitions and filtering.

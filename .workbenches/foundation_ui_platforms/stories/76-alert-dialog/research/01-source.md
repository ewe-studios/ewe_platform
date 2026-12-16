# AlertDialog source evidence

Kit registers `AlertDialogStory` for this component. Inspect all ten sections in the reference example.
The Foundation outcome concerns the pending decision and its allowed actions. The example provides context for the proposed checks.

## Kit revision

`18cbaf6b64be0cc9d06115526bec6abb172bd21d`

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L70)
- [crates/story/src/stories/alert_dialog_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs)
- [crates/base/src/alert_dialog.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/alert_dialog.rs)
- [crates/component/src/dialog/alert_dialog.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/dialog/alert_dialog.rs)
- [crates/base/examples/showcase/components/alert_dialog.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/examples/showcase/components/alert_dialog.rs)

## Explorer evidence

[Example inventory](../../../checks/explorer-coverage/07-dialogs.md#alertdialog) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

## Questions and answers (Q&A)

What should the reviewer observe? The prompt closes without a discard action.
What does the image establish? It shows the AlertDialog layout. It cannot establish the action result.

## Approval

This source index makes no claim of owner approval or test success.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/04-alertdialog.jpg)

[Story](../STORY.md)

## Reference comparison

[Section measurements and open states](../checks/04-acceptance/visuals.md) · [Local Kit image](../../../design/explorer-review/reference/light/04-alertdialog.jpg)

Compare all ten sections in Local and signed Server modes. Use fresh state for each of the 39 scenarios.
The light image shows seven full groups and part of Keyboard. Use source evidence for the remaining states.

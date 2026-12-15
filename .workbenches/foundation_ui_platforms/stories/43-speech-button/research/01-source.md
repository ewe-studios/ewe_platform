# SpeechButton source

The Kit registers [SpeechStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L136) for Speech. The SpeechButton example uses this shared story.

The reference implements this contract in the component layer. The base feature specifies the result through a headless check.

- [Explorer coverage](../../../checks/explorer-coverage/03-forms.md#speech)
- [Themed reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/speech/button.rs)
- [Example source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/speech_story.rs)

The links use Kit revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`. Coverage records contain the current verification status.

## Reference images

Shared example in the Speech. No dedicated Kit capture exists for this story.
The Speech panel shows the idle microphone controls. The capture omits the active Stop state.

- [Light Kit capture](../../../design/explorer-review/reference/light/69-speech.jpg)

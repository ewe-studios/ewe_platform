# SpeechIndicator source

The Kit registers [SpeechStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L136) for Speech. The SpeechIndicator example uses this shared story.

The reference implements this contract in the component layer. The base feature specifies the result through a headless check. SpeechButton renders the indicator during capture.

- [Explorer coverage](../../../checks/explorer-coverage/03-forms.md#speech)
- [Themed reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/speech/indicator.rs)
- [Example source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/speech_story.rs)
- [Indicator inside the microphone button](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/speech/button.rs#L132)

The links use Kit revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`. Coverage records contain the current verification status.

## Reference images

- [1320x1000-light capture](../../../design/explorer-review/foundation/1320x1000-light/components/Speech.png)
- [640x760-light capture](../../../design/explorer-review/foundation/640x760-light/components/Speech.png)

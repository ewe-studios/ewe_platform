# Desktop NumberInput findings

The [reference setup](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L52-L134) defines six fields.
The old Explorer example has one quantity field. It starts at eight and stops at ten.
The reference range starts at ten and permits zero. A separate example preserves the original quantity behavior.

The [signed field](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L148-L196) remembers its last valid integer.
The [public NumberInput](../../../../backends/foundation_ui/src/components/forms.rs) now accepts step values from the application.
The [Explorer examples](../../../../backends/foundation_ui/examples/component_explorer/src/panels/forms_samples/numbers.rs) calculate decimal steps in integer units.
This keeps the change at one exact in both directions.
A named button replacement updates the action without replacing an active text field.

The [reference suffix](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L232-L240) has an information icon without a click handler.
The Explorer Info button shows the digit rule. The custom example checks dynamic steps only.
The visual comparison stays open.

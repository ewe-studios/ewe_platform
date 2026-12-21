# NumberInput source

The Kit registers [NumberInputStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L115) for NumberInput.

The base reference defines behavior before the themed component presents it.

- [Explorer coverage](../../../checks/explorer-coverage/03-forms.md#numberinput)
- [Base reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/number_input.rs)
- [Themed reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/input/number_input.rs)
- [Example source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs)

The links use Kit revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`. Coverage records contain the current verification status.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/49-numberinput.jpg)

[Measured light reference](../checks/04-acceptance/visuals.md) separates field sizing from the visible bounds.
The capture shows 1234.56. The story sets a comma separator and two decimal places.
The [step calculation](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/number_input.rs#L433-L477) retains the greater precision of the value and step.
A step of 0.1 from 0.9 yields 1.0. A decrement from 11 with maximum 10 returns 10.

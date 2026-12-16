# OtpInput source

The Kit registers [OtpInputStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L116) for OtpInput.

The base reference defines behavior before the themed component presents it.

- [Explorer coverage](../../../checks/explorer-coverage/03-forms.md#otpinput)
- [Base reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/otp_input.rs)
- [Themed reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/input/otp_input.rs)
- [Example source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs)

The links use Kit revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`. Coverage records contain the current verification status.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/50-otpinput.jpg)

## Local comparison

Read the Kit checkout at `/Volumes/MacSSD/GitSources/src.Rust/src.gpui/gpui-kit`.
Use `crates/story/src/lib.rs` for StorySection and story_toolbar.
Use `crates/story/src/stories/otp_input_story.rs` for initial values and the completion subscription.
The base setter keeps 654321. The themed renderer draws only the first four characters.
The base keyboard path handles digits and Backspace. It has no clipboard insertion action.
Only Default sends completed values to the report.
See the [measured light image](../checks/04-acceptance/visuals.md).

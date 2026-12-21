# Speech gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/speech_story.rs)

Compare [each section](visuals.md) in Local and signed Server modes. Use English and light mode.
Run the eleven scenarios on fresh pages. Feed 4800 mono samples per word at 16000 samples per second.
Use “Plan” for the custom draft and “Notes” for the system draft in the disabled case.
For the permitted case, keep “Plan” in the custom field. Dictate “Add notes” into the empty system field and stop.
For the error case, fail the active recognizer with “Microphone unavailable”. Check the exact notification and both drafts.
Record device, mode, audio source, actions and observed results. Keep missing device evidence open.

- [View 1](../../../../design/explorer-review/reference/light/69-speech.jpg)

## Desktop coverage

Use the Speech module in `tests/acceptance/controls/speech` and `tests/infra/simulated_speech.rs`.
Run each row in Local and signed Server modes. Keep the result open until the host supports the setup.

| Gallery example | Desktop case or required evidence |
| --- | --- |
| Open Speech | `open_speech` |
| Start dictation | `start_dictation` |
| Continue listening | `continue_listening` |
| Stop listening | `stop_listening` |
| Stop before any words appear | `stop_before_words` |
| Try the unavailable system recognizer | `unavailable_system`, `microphone_semantics`, `microphone_keyboard_access` |
| Receive a recognition error | Supply a recognizer failure during capture. The host has no failure input. |
| Dictate a short phrase | Supply permitted system audio. The host has no system audio input. |
| Compare the visible headings and descriptions | `headings` |
| Read the partial result before the sentence finishes | `partial_result` |
| Inspect the final transcript | `final_transcript` |

The simulated clock advances 300 milliseconds per word. Confirm that each interval supplies the required samples before accepting timing results.
The driver expects named controls for both fields. The current sample exposes Start and Cancel only.
Reject early insertion even if the completed draft matches. Check the temporary transcript after every word.

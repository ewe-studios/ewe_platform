# LiveRegion gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/live_region_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/42-liveregion.jpg)

## Run the nine examples

Use the [visual comparison](visuals.md) and executable cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/live_region/spec.rs`).
Run each case on a fresh Local desktop and a fresh signed Server desktop.
Record the mode, input, visible text, focus, accessibility result and visual differences.

Start speech before Save. Listen for one polite update after speech ends.
Repeat with Fail Save. Listen for one immediate interruption.
Repeat the failure and redraw. Expect silence. Save again and listen only for the new count.
Record these observations separately from the simulated desktop results.

## Check the speech sequence

Use a Mac with VoiceOver. Repeat these steps in Local and signed Server modes.
Open LiveRegion in English. Record the spoken output and the focused control for each step.
Let initial speech finish. Separate button names from live messages. Start the count after “Not saved”.

| Step | Input | Expected live speech | Keyboard focus |
| --- | --- | --- | --- |
| 1 | Focus Save. Press Enter during speech. | “Saved 1 time” once after speech ends. | Save |
| 2 | Wait for silence. Press Enter again. | “Saved 2 times” once. | Save |
| 3 | Wait for silence. Focus Fail Save. Press Enter during speech. | “Could not save: disk full” interrupts once. No count repeats. | Fail Save |
| 4 | Wait for silence. Press Enter again. | No live speech. | Fail Save |
| 5 | Resize the window and restore its size. | No live speech. | Fail Save |
| 6 | Focus Save. Press Enter. | “Saved 3 times” once. The error clears silently. | Save |

After step 3, verify exactly three live messages in order since the initial count.
Keep “Saved 2 times” visible through step 5. Reject late repeats after each pause.
Save the recording, mode, reader version and observed sequence. Mark the check open without that evidence.

The desktop driver checks each keyboard result immediately and after another draw.
The component test checks change signals, including a change to empty text.
Neither exposes platform speech events. A change to empty text must remain silent.

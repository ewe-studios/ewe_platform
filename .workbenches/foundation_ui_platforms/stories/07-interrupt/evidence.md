# Dismiss a dialog evidence

[Story](STORY.md) · [Scenarios](features/01-outcome.md) · [Technical plan](plans/01-outcome.md)

The Explorer opens a shared modal inside a named slot. It keeps the draft field and opener mounted.
A terminal task state adds one report. Repeated dismissal cannot add another report.

| Scenario | Application check |
| --- | --- |
| My draft stays unchanged | Dismiss with Escape. Read the same draft and verify focus on the opener. |
| I hear the cancellation once and can continue | Cancel the running task. Check one status report and return to editing. Speech remains open. |
| Keep my place during an announcement | Deliver the sample completion while its dialog is open. Check the task update, then dismiss the same dialog. |

The sample completion uses a named control with a fixed delivery order.
Headless Chromium passes all three cases in Local and Server modes.
The browser checks task cancellation, Escape and Space, the same editable draft and restored opener focus.
The focused button received Enter keydown and keyup through the browser driver. It received no click.
The scenario uses a trusted Space press for the final dismissal.
Live native focus, assistive speech and independent task delivery remain open.

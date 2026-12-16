# Plan for Questionnaire · Base behavior

The prior plan records approval on 15 December 2026. This revision awaits approval. Product work stays paused. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that Question prompts is selected and the workspace has an external error.
2. I fix the workspace answer and submit again.
3. Verify that the workspace submits Team and Question prompts stays selected in Complete flow.

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Implementation plan

1. Give each questionnaire its own answers, current item, errors and events.
2. Keep the Terminal text draft separate from the Terminal checkbox.
3. Confirm a single choice after selection. Keep multiple choices open.
4. Skip disabled items when counting progress and building the submission.
5. Record one Team submission after correction. Check that the main answers stay unchanged.

See [all scenarios](../checks/04-acceptance/gallery.feature) and [visual checks](../checks/04-acceptance/visuals.md).

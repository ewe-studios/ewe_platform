# Plan for Questionnaire · Themed component

The prior plan records approval on 15 December 2026. This revision awaits approval. Product work stays paused. See the [feature](../features/02-styled-component.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that a server error targets the workspace question.
2. I view that question.
3. Verify that both workspace choices have red borders and the error appears below Team.

Inspect the themed rendering against the source record. Repeat at both review widths in light and dark themes.

## Implementation plan

1. Render progress, question, description, answers, error and actions in order.
2. Align the leading indicator and trailing shortcut with the first label line.
3. Change the workspace borders and message together. Keep the internal validator independent.
4. Check the custom indicator and shortcut opacity separately. Keep the dialog at Small.
5. Record missing dark captures and uncaptured sections as open visual checks.

See [all scenarios](../checks/04-acceptance/gallery.feature) and [visual checks](../checks/04-acceptance/visuals.md).

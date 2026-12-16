# Plan for Form · Base behavior

The previous plan records approval on 15 December 2026. This revision awaits review. Product work stays paused. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

Use [the gallery cases](../checks/04-acceptance/gallery.feature) and [the measured layout](../checks/04-acceptance/visuals.md).
Compare [light](../../../design/explorer-review/reference/light/30-form.jpg) and [dark](../../../design/explorer-review/reference/dark/30-form.jpg) in Local and signed Server modes.

Set Email to pat@example.test. Preserve Bio and the selected birthday.

## Implementation plan

1. Keep separate title, name, email, biography, date and color values.
2. Bind both choice actions to one Boolean value. Check both directions and preserve the selected color.
3. Record results separately for each mode. Leave unverified observations open.

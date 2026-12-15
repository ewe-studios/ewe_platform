# Proposed plan for OtpInput · Themed component

This plan describes proposed tests and implementation steps. See the [feature](../features/02-styled-component.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the first three cells of a grouped code are full.
2. I enter one more digit.
3. Verify that the first cell after the gap fills and focus advances to the next cell.

Inspect the themed rendering against the source record. Repeat at both review widths in light and dark themes.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the themed component to the outcome in the feature.
3. Run the proposed case and record the observed result.

[Kit visual references](../research/01-source.md#reference-images)

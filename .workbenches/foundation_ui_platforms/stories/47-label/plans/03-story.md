# Proposed plan for Label · Gallery story

This plan describes proposed tests and implementation steps. See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the Highlighting example highlights 中文 inside AAA中文BB.
2. I activate Mask.
3. Verify that the private characters are unavailable in the display and accessibility output.

Open the matching example in the gallery. Run the case in Local and signed Server modes where supported.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the gallery story to the outcome in the feature.
3. Run the proposed case and record the observed result.

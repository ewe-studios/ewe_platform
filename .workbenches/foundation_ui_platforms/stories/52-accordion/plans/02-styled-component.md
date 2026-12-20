# Accordion — Styled component plan

The owner approves this revised plan and the Kit reference on 20 December 2026. Implement Accordion first.

## Test plan

1. Compare both centered 480 pixel groups with the [light Kit image](../../../design/explorer-review/reference/light/02-accordion.jpg).
2. Check the four Default insets and the three 32 pixel settings tiles.
3. Toggle Icons and Bordered separately. Compare the icon order, chevrons, outlines and answer positions.
4. Use the [visual checklist](../checks/04-acceptance/visuals.md) for paint and motion. Record missing dark evidence separately.

## Implementation plan

[Issue 2727](https://github.com/ewe-studios/ewe_platform/issues/2727) tracks the difference between the previous sample and the Kit gallery.

1. Center each group at 480 pixels. Constrain the width to the available space on narrow screens.
2. Apply Size, Icons and Bordered to Default only. Keep its answer inset when an icon appears.
3. Keep the tinted custom frame, three icon tiles and outlined New label independent of Default.
4. Compare actual captures with the [measurements](../checks/04-acceptance/visuals.md). Record any missing theme evidence.

## Visual target

![Kit Accordion with Default and Custom style](../../../design/explorer-review/reference/light/02-accordion.jpg)

Use the [Kit source and images](../research/01-source.md#reference-images) for the initial state.
Use the [gallery scenarios](../features/03-story.md#scenarios) for changes after an action.

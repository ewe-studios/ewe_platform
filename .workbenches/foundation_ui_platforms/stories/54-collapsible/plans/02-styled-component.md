# Collapsible — Styled component plan

The [owner approval on 20 December 2026](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers the [audited example](../../../checks/explorer-coverage/kit-audit.md).

## Test plan

1. Check the closed password question and trailing ChevronRight.
2. Click the text away from the arrow. Compare the complete answer below the row.
3. Click ChevronDown. Verify the answer disappears and ChevronRight returns.
4. Repeat in the other theme. Check each placement against the visual record.

## Implementation plan

Keep the summary separate from the detail. Place the disclosure indicator according to its section.
Use the whole question row for activation. Keep Billing, Add key and More separate from disclosure actions.

Use the [feature](../features/02-styled-component.md), [light image](../../../design/explorer-review/reference/light/16-collapsible.jpg) and [visual checks](../checks/04-acceptance/visuals.md).

![Nested and Profile](../../../design/explorer-review/reference/states/kit-collapsible.png)

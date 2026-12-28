# Collapsible — Base plan

The [owner approval on 20 December 2026](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers the [audited example](../../../checks/explorer-coverage/kit-audit.md).

## Test plan

1. Start with components open and ui closed.
2. Close components. Reject activation of the hidden ui folder.
3. Reopen components. Verify ui stays closed and login_form.rs precedes main.rs.
4. Open ui. Check button.rs, card.rs and dialog.rs in order.
5. Close and reopen components. Verify all three files return under ui.

## Implementation plan

Keep the two folder states independent. Hide descendants while their ancestor is closed.
Use the gallery scenarios for visible evidence. Verify the base state separately before implementation sign-off.

Use the [feature](../features/01-base.md), [light image](../../../design/explorer-review/reference/light/16-collapsible.jpg) and [visual checks](../checks/04-acceptance/visuals.md).

![Nested and Profile](../../../design/explorer-review/reference/states/kit-collapsible.png)

# Open the shared Todo view on desktop

## Context

The application author opens the shared Todo view on desktop.
The author may choose an optional desktop presentation.
The shared view keeps its Todo data and actions across web, iOS, Android, and desktop.
The reusable `foundation_ui_native` renderer handles the shared desktop view operations.
The Todo application supplies the example view and actions.
The `ui_todo` example validates the four rendering targets.

GPUI means Zed's Rust user interface framework.
A rendering target is the platform that displays the view.
A wire frame is the encoded view or action message between the application and a renderer.
A named target is a stable element name used for later updates.

## Owner outcome

The shared Todo view opens on desktop.
The application author can choose an optional desktop presentation.
The same item can receive the `toggle_todo` action from desktop.
Incoming updates show the changed item and keep other items unchanged.

The owner approves this feature scope and its validation targets.
The owner does not approve a specific layout or an unseen implementation plan.

## Behaviours

- B1: The application renders the shared Todo view on web, iOS, Android, and desktop.
- B2: The desktop renderer displays shared native view operations and preserves the identity bound to each action.
- B3: A desktop toggle changes the selected Todo item.
- B4: An incoming update changes the selected row and does not change another open row.

## Examples

| Case | Activity | Events in order |
| --- | --- | --- |
| B1-B4 positive | Open and use Todo | The app opens a real GPUI window. The desktop renderer shows two open rows. The user clicks Complete on one row. The renderer receives the update. The selected row appears under Done. The other row stays under Open. |
| B4 negative | Preserve the other item | The user completes one row. A broad refresh also marks the other row done. This fails because the other row must remain under Open. |

## Scope

Inside this story:

- The shared `ui_todo` view tree and its Todo row primitives.
- The platform identity used by the desktop native client.
- The GPUI adapter for shared view operations and bound Todo actions.
- Opening the real GPUI desktop window for the Todo view.
- The incoming update path for the selected item.
- The `ui_todo` parity evidence for web, iOS, Android, and desktop.

Outside this story:

- Desktop host packaging.
- A final desktop layout choice.
- Browser-specific operations remain outside this native scope.
- The Todo store and mutation writer, owned by `examples/ui_todo/src/shared/mutations.rs`.
- The existing web and mobile renderers.

| Entity | Meaning | Owner |
| --- | --- | --- |
| Todo view | The shared page tree for the Todo application. | `examples/ui_todo/src/shared/mod.rs` |
| Todo row | One checklist row with text and controls. | `examples/ui_todo/src/shared/mod.rs` |
| Wire frame | Encoded operations or action messages. | `foundation_ui_wire` |
| Desktop renderer | Reusable GPUI renderer for native shared operations. | This story |
| Todo mutation | The state change for add, toggle, or remove. | `examples/ui_todo/src/shared/mutations.rs` |

| Verb | Trigger | Effect |
| --- | --- | --- |
| Render | A shared view frame arrives. | The renderer displays the shared nodes. |
| Bind | A shared action operation arrives. | The renderer links the named action to the node. |
| Toggle | The user activates one row control. | The action sends that row's Todo identifier. |
| Reconcile | An incoming update arrives. | The renderer updates the selected row and preserves other rows. |

## Laws

- L1 shared rendering: The four targets use the same shared Todo view meaning.
- L2 identity: A row action carries the identifier of its row.
- L3 isolation: Toggling one Todo does not change another open Todo.
- L4 platform: Desktop identity maps to the existing wire desktop platform value.

## Invariants

- I1: Every rendered Todo row has one stable node identity for its mounted view.
- I2: Every toggle action names `toggle_todo` and carries one Todo identifier.
- I3: A failed or unrelated update does not change another Todo row.
- I4: Web operations stay separate from native operations.

## Must have

- M1: A desktop native platform identity maps to `Platform::Desktop`.
- M2: The adapter accepts shared checklist row, text, and checkmark button operations.
- M3: The adapter accepts named targets for later updates.
- M4: Verify desktop behavior and use the existing web, iOS, and Android checks for comparison.

## Must do

- D1: Render the shared Todo frame in GPUI.
- D2: Bind the row control to `toggle_todo`.
- D3: Send the selected Todo identifier with the action.
- D4: Apply the incoming update to the selected row.
- D5: Prove that another open row stays open.

## Must not

- N1: Do not claim that a specific desktop layout is approved.
- N2: Do not use a second Todo mutation path.
- N3: Do not claim that GPUI proof has run before it runs.

## Checks

| Order | Check | Trigger | Evidence |
| --- | --- | --- | --- |
| 01 | [Stack syntax](../../checks/01-stack-syntax/check.md) | During writing and before specification lock and handoff | A fresh language model reviewer checks each current file against the workbench stack. |
| 02 | Workbench documents resolve | After feature | Every local Markdown link resolves and every fence is balanced. |
| 03 | [Scenario parity](../../checks/03-scenario-parity/check.md) | After story | Rust acceptance tests match the Gherkin scenarios. |

## Evidence boundary

The existing source proves the shared wire vocabulary and the Todo action path.
The Rust specification describes the desktop behavior.
Desktop acceptance is pending until a concrete driver can observe a real GPUI window.

[Feature 01](features/01-render-shared-todo-messages.md)

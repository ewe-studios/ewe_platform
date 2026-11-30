# Internals

[Manual](../index.md)

## Follow component behavior

```mermaid
flowchart LR
    Config[Configuration and slots] --> Control[Component function]
    Control --> Tree[Template and event bindings]
    Tree --> Event[Host event]
    Event --> State[Field or control state]
```

The component builds a view. Its event bindings connect host input to the state that the control displays.

[Field state](../../src/field_state.rs) owns form state and validation. [Input](../../src/input.rs) renders field state with the control.
[Behavior](../../src/behaviour.rs) and [machinery](../../src/machinery) supply shared focus, positioning, and dismissal.
[Machinery guide](../../docs/machinery.md)

## Extend a component

Choose a component family and follow its config, slot, and state conventions.
Preserve label and focus behavior when you change a control. Add an assertion for each new data attribute or event that a caller uses.
Run [component tests](../../tests/components_tests.rs) and the [behavior matrix](../../tests/behaviour_matrix_tests.rs).
Update the [catalog](../../docs/catalog.md) with the component and its public contract.

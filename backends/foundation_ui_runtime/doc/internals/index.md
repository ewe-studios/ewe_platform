# Internals

[Manual](../index.md)

## Trace a request to a reply

```mermaid
flowchart LR
    Frame[Verified request frame] --> Registry[Action registry]
    Registry --> Handler[Typed action]
    Handler --> Receiver[Action receiver]
    Receiver --> Lower[View operations]
    Lower --> Reply[Ordered reply]
```

The dispatcher routes a verified request to its action. It returns the view operations in order.

[Registration](../../src/action/registry.rs) checks origin, surface, and input.
[Dispatch](../../src/dispatch/dispatcher.rs) resolves the request and invokes the declaration.
[Context](../../src/action/context.rs) collects updates. [Lowering](../../src/view/lower.rs) converts templates into operations.
[State](../../src/state) verifies client-carried state and prepares state attachments.

## Extend the action or adapter

Add an action by declaring its input and state types, registering it, and testing dispatch under the selected origin and surface.
Add an adapter by keeping request verification, state services, connection sequencing, and reply delivery in the public dispatcher path.
Use the [macros scenario index](../../../foundation_macros/docs/scenarios/README.md) for declaration changes.
Use [action declaration tests](../../tests/action_macro_tests.rs), [dispatch errors](../../tests/dispatch_errors_tests.rs), and [view lowering tests](../../tests/view_lower_tests.rs).

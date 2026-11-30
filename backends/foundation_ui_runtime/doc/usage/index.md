# Usage

[Manual](../index.md)

## Register and dispatch an action

Use `#[action(server)]` for a server operation or `#[action(host)]` for a host operation.
A web or mobile scope restricts where the action can run.
Create an `ActionRegistry` and register the declaration once for its origin and scope.
`Interaction` holds the decoded event input and state. The action declaration sets their types. Inspect the [action macro cases](../../tests/action_macro_tests.rs) for supported input types.

The host supplies a `Ctx`, builds a `Dispatcher`, and keeps a `Connection` for the view.
The dispatcher validates the request before it invokes the handler. Use the resulting frame as the reply.
See [the dispatcher](../../src/dispatch/dispatcher.rs) and [the request checks](../../tests/dispatch_errors_tests.rs).

## Apply a named update

Declare names with the `id` attribute. Use `Target::from("#name")` for an element in the view.
Use `Target::Receiving` for default placement in the view that receives the update.
A typed selector such as `view#inbox` resolves by name. Keep names stable during replacement.
Pass `PlacementKind::Swap` and a replacement tree to `place`. Use `Before` or `After` when you need a sibling placement.
[Placement implementation](../../src/view/render.rs) · [Frame writer and reader](../../../foundation_ui_wire/doc/getting-started/index.md)

For verified client state, inject a signer into the host context. State verification and event input decoding are separate steps.
[Signer tests](../../tests/state_signer_tests.rs) · [Registry contract](../../src/action/registry.rs)

---
id: checkbox-wire
trigger: workbench
scope: checkbox wire vocabulary, generated bindings, and template lowering
---

# Check the Checkbox wire vocabulary

Run from the assigned worktree. Use its Cargo storage and the pinned tools.

```sh
cargo test --locked --profile uat -p foundation_ui_wire --test integration vocab
cargo test --locked --profile uat -p foundation_ui_runtime --test integration portable_checkbox_lowers_the_mixed_state
mise run ui-wire:check
node --test backends/foundation_ui_wire/tests/ts/fixtures.test.mjs
```

The vocabulary defines the control and property numbers that a frame can carry.
Version 14 keeps its published bounds. Version 15 adds the Checkbox control and its Boolean mixed flag.
A mixed value means that some, but not all, items in a group are selected.
A checkbox template must lower to the Checkbox control and the typed flag.
The lowering must reject a flag value outside the Boolean type.

The generated language bindings and browser bundle must match the schema.
The Apple and Android copies must match the wire package copies.

See the [expanded Explorer plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) and the [check results](progress.md).

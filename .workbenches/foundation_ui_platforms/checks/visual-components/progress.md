# Visual component results

The `foundation_ui` library has a public Carousel and a Picture description fallback.
Carousel supports named navigation, bounded and looping selection, and named page controls.
It can show one or more items in horizontal or vertical order.
Picture retains a visible description with or without an available source.

All four package commands in the check pass on the assigned macOS worktree.
The component test target passes 25 cases. The documentation test also passes.
The WebAssembly build compiles the same public components.

Desktop acceptance is partial. It still needs tests for native action dispatch and recovery after a failed source.
The [desktop direction issue #2349](https://github.com/ewe-studios/ewe_platform/issues/2349) remains open.

[Commands](check.md) · [Findings](learnings.md)

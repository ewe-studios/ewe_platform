# Progress

## Active unit

Story 1 (`01-core-durable-promises-and-tasks`), Feature 01 (`01-promise-and-task-lifecycle`).

- Feature 01 (`01-promise-and-task-lifecycle.md`): confirmed at `a09efde38f28207efb26e04c3f74eccdf6a48ab6` (2026-12-26).
- Research (`01-architecture-and-dependencies.md`): approved at `e0519528c8614c9025a3f153fcb5a571f108a951` (2026-12-26).
- Data model plan (`plans/data-models/01-promise-and-task-lifecycle.md`): approved at `eff47b2294f30e64fe935e68728dd3fbf1434766` (2026-12-26).
- Main technical plan (`plans/technicals/01-promise-and-task-lifecycle/core.md`): approved at `a6bd57a0b866964ba816d2225aa187ace9094e95` (2026-12-26, quote: `"Ok A"`).
- Step 1 (`foundation_compact` prerequisite): complete and verified on Mac (`cargo test --all-features`, `--no-default-features --features std`, `clippy -D warnings`, and both `wasm32-unknown-unknown` checks exit 0).
- In progress: Step 2 — worker `spec-writer` is writing the 43-scenario executable specification (`tests/acceptance/promise_lifecycle.rs`), test fixtures/helpers, and public API skeleton in `foundation_core`.
- Next: Run scenario parity, lock the specification (`spec-lock`), and implement `MemoryPromiseStore` (Step 3).

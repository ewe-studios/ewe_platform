# Progress

## Active unit

Story 1 (`01-core-durable-promises-and-tasks`), Feature 01 (`01-promise-and-task-lifecycle`).
Pull request: https://github.com/ewe-studios/ewe_platform/pull/3042 (draft, `durable-promises-and-tasks` -> `master`).

- Feature 01 (`01-promise-and-task-lifecycle.md`): confirmed at `a09efde38f28207efb26e04c3f74eccdf6a48ab6` (2026-12-26).
- Research (`01-architecture-and-dependencies.md`): approved at `e0519528c8614c9025a3f153fcb5a571f108a951` (2026-12-26).
- Data model plan (`plans/data-models/01-promise-and-task-lifecycle.md`): approved at `eff47b2294f30e64fe935e68728dd3fbf1434766` (2026-12-26).
- Main technical plan (`plans/technicals/01-promise-and-task-lifecycle/core.md`): approved at `a6bd57a0b866964ba816d2225aa187ace9094e95` (2026-12-26, quote: `"Ok A"`).
- Step 1 (`foundation_compact` prerequisite): complete and verified on Mac (`56be6a27`).
- Step 2 (44-scenario executable specification): complete and frozen at `a16a7dfd`.
- Step 3 (`MemoryPromiseStore` & `DurablePromises`): complete and verified on Mac — 44/44 acceptance scenarios pass, `std`, `clippy -D warnings`, and `wasm32` exit 0.
- In progress: Step 4 — worker `test-suite-writer` is adding unit tests, `proptest` model oracle, DST tests, and the `shared/` architecture guard.
- Next: Step 5 — fresh verification agents (Mac + local Kiri Linux + WebAssembly + determinism).

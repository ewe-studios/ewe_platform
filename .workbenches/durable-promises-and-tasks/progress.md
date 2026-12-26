# Progress

## Active unit

Story 1 (`01-core-durable-promises-and-tasks`), Feature 01 (`01-promise-and-task-lifecycle`).

- Feature 01 (`01-promise-and-task-lifecycle.md`): confirmed at `a09efde38f28207efb26e04c3f74eccdf6a48ab6` (2026-12-26).
- Research (`01-architecture-and-dependencies.md`): approved at `e0519528c8614c9025a3f153fcb5a571f108a951` (2026-12-26).
- Data model plan (`plans/data-models/01-promise-and-task-lifecycle.md`): approved at `eff47b2294f30e64fe935e68728dd3fbf1434766` (2026-12-26).
- Main technical plan (`plans/technicals/01-promise-and-task-lifecycle/core.md`): approved at `a6bd57a0b866964ba816d2225aa187ace9094e95` (2026-12-26, quote: `"Ok A"`).
- In progress: Step 1 — worker `compact-impl` is implementing the `foundation_compact` prerequisite (`crypto-blake3`, `crypto-sha2`, `UuidV8`, `ByteHasher`, `ActorSigner`, `SignatureVerifier`).
- Next: Write the 43-scenario executable specification (`tests/acceptance/promise_lifecycle.rs`), run scenario parity, and lock the specification before implementing `foundation_core`.

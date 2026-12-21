---
workspace_name: "ewe_platform"
spec_directory: "specifications/completed/77-foundation-platform-sandbox"
feature_directory: "specifications/completed/77-foundation-platform-sandbox/features/06-programs-rpc-provider"
this_file: "specifications/completed/77-foundation-platform-sandbox/features/06-programs-rpc-provider/start.md"
created: 2026-11-14
---

# Start: Programs, RPC and Provider Feature

## Read first

- `feature.md` (goal, story, rules, tasks and "done when").
- `../../requirements.md` (laws, invariants and the feature order).
- `../../progress.md` and `../../learnings.md`.
- The feature files this feature builds on: `../05-firecracker-driver/feature.md`.
- `.agents/AGENTS.md`, `.agents/skills/rust-clean-code/skill.md`,
  `.agents/skills/rust-valtron-usage/skill.md`,
  `.agents/skills/rust-valtron-iterator/skill.md` and
  `.agents/skills/test-driven-development/skill.md`.

## Agent Workflow

1. Generate `compacted.md` with `.agents/skills/context-compaction/skill.md`.
2. Work on one task at a time. Write the test first.
3. Keep every limit in the configuration, as `feature.md` says. Stream every body.
4. Run the tests and verify commands that `feature.md` names.
5. Report to the Main Agent: the changed files, the commands you ran and their results.
6. After the commit, update `../../progress.md` and `../../learnings.md`.

**Order:** Feature 05 lands first. This feature closes MVP-A.

---

_Created: 2026-11-14_

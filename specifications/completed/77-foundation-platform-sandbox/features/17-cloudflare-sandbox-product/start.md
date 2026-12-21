---
workspace_name: "ewe_platform"
spec_directory: "specifications/completed/77-foundation-platform-sandbox"
feature_directory: "specifications/completed/77-foundation-platform-sandbox/features/17-cloudflare-sandbox-product"
this_file: "specifications/completed/77-foundation-platform-sandbox/features/17-cloudflare-sandbox-product/start.md"
created: 2026-11-14
---

# Start: Cloudflare Sandbox product support Feature

## Read first

- `feature.md` (goal, story, rules, tasks and "done when").
- `../../requirements.md` (laws, invariants and the feature order).
- `../../progress.md` and `../../learnings.md`.
- The feature files this feature builds on: `../08-cloudflare-worker/feature.md`.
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

**Order:** Feature 08 lands first.

The product deployable is a `DeploymentPlan` (section 6.8 of feature 08). Set
`ContainerDeployment.image` to `./Dockerfile.product` and deploy it with
`FoundationCloudflareDeployer`. `wrangler.product.toml` is the manual adapter's view, not the
primary path.

---

_Created: 2026-11-14_

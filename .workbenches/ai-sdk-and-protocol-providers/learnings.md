# Learnings

## Index

| ID | Topic | Unit | Date |
| --- | --- | --- | --- |
| L1 | PR #3061 uses a slash branch name that requires a matching worktree branch | setup | 2026-12-30 |
| L2 | GitHub OAuth rejects `.github/workflows/` updates without `workflow` scope | setup | 2026-12-30 |

An agent reads the index first. It reads only the rows that the current unit needs.

## L1

Pull Request (PR) #3061 uses branch `workbench/ai-sdk-and-protocol-providers` → `letsagent` requires a linked worktree `.worktrees/ai-sdk-and-protocol-providers` on branch `ai-sdk-and-protocol-providers`, so the coordinator imports commit `3fb912ff8f` onto the matching branch from `master`.

Source: PR #3061 (`3fb912ff8f`) and `letsagent` worktree rules.

## L2

The GitHub OAuth credential lacks `workflow` scope → pushing `.github/workflows/letsbegin-acceptance.yml` fails with remote rejection, so commit `.workbenches/scenario_gate.py` and workbench checks without that workflow file unless the owner pushes it.

Source: `git push` rejection on `origin/ai-sdk-and-protocol-providers` and sibling branch `foundation-lakehouse`.

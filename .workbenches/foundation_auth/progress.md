# Progress

Updated: 2026-12-30

## Active unit

`tasks/02-external-auth-and-secrets-research` (`task-02`)

## Current step

External research is active and pauses story implementation work.
The coordinator delegates research across Pi, Roam, `remy-id`, `remy-secrets`, and upstream Sigillo.

## Done

- Moved `specifications/98-foundation-auth-platform/` into `.workbenches/foundation_auth/`.
- Configured workbench checks under `checks/` and `tools/checks/research-approval/`.
- Created `tasks/01-map-the-feature-matrix/task.md` and `tasks/02-external-auth-and-secrets-research/task.md`.
- Completed earlier domain groundwork before the pause: [discovery records](discovery/index.md), [story map](stories/context-map.md), [GOAL.md](GOAL.md), and [RELEASE.md](RELEASE.md).
- Completed stories, Gherkin features, laws, invariants, and service trait skeletons for `00-platform-ownership`, `02-company-access`, and `03-company-application-sign-in`.

## Next

- Delegate research across Pi, Roam, `remy-id`, `remy-secrets` (including differences from upstream Sigillo), and upstream Sigillo.
- Discuss findings with the owner one item at a time before recording approved research notes or new stories.
- After research approval, map `backends/foundation_auth` feature flags for GitHub Issue #1549 in `tasks/01-map-the-feature-matrix/task.md`.

## Paused story work

Stories `00-platform-ownership`, `02-company-access`, and `03-company-application-sign-in` remain paused until `task-02` and `task-01` finish.

- **Completed so far:** discovery records, story narratives, Gherkin features, domain laws, invariants, and service trait skeletons without sample drivers.
- **Remaining work:** executable specifications using `#[scenario]` and protocol drivers, production implementations, runtime acceptance evidence ([runtime acceptance](discovery/05-runtime-acceptance.md)), and GitHub Issue #1549 feature matrix mapping.
- **Scenario parity gate:** `install_scenario_parity.py` activation waits until paused story work resumes and upgrades the 6 legacy features with executable specifications.

## Blockers

- None.

## Last check report

- Check: `02-docs`
- Result: pass on all moved and new workbench files (1 template link remains in `checks/03-scenario-parity/check.md`)
- Evidence: `python3 -B .workbenches/foundation_auth/checks/02-docs/check.py .workbenches/foundation_auth` reports `checked 41 files; 1 problems` (exit code 1 only for `checks/03-scenario-parity/check.md`).

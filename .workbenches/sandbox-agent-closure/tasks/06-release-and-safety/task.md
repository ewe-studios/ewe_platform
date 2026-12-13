# Cloud services, release and safety decisions

The owner approves decisions 22 through 31 on 13 December 2026.

| Decision | Acceptance requirement |
| --- | --- |
| 22. Cloud keys (#2133, #1483) | Use one resource lifecycle for manual and automated tests. Check selection before provisioning. Verify one cleanup per resource. |
| 23. Emulator (#1117) | Track the upstream defect and retain the regression test. Avoid a permanent fork. |
| 24. Catalog (#2076) | Generate the two guest disks, image digests and Worker archive through the version 6 release workflow. |
| 25. Publication | Verify completeness, signatures and installation before publication. Keep failures private and allow retry. |
| 26. Dependencies (#447) | Repair applicable vulnerabilities. Verify the workspace and embedded Firecracker dependency trees separately. |
| 27. Guest files | Enforce the guest root under native and emulated execution. Refuse operations when the runtime cannot guarantee containment. |
| 28. Capabilities | Return an explicit unsupported capability error. Never select a weaker isolation mode silently. |
| 29. Disk builder | Keep the prototype separate until correctness, containment, memory and performance checks pass. |
| 30. Issue closure | Verify the fix on master and link the evidence. Keep fixes on unmerged branches open. |
| 31. Obsolete issues | Cite the decision and the change that removes the functionality before closure. |

## Containment acceptance

Keep all three original link tests active during and after the repair.
Use isolated test files. Confirm the original failure under emulation.
Verify valid links resolve inside the guest and invalid links cannot reach files outside the guest.
Exercise a platform that cannot enforce containment. Require a clear error and no outside access.
Repeat the original tests under emulation and on native Linux. Record exact counts and revisions.
Do not skip the tests, relax their assertions or treat an unexpected error as success.

## Delivery

Use the assigned worktrees and the consolidated pull request. The owner retains merge and publication control.

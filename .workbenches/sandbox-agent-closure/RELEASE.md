# Sandbox and agent service release

The release remains open. The owner approves the storage design in pull request #2475.
This approval covers implementation. It does not establish release readiness.

| Work | Remaining check |
|---|---|
| [Secure calls](stories/01-secure-agent-calls/STORY.md) | Issue #2317 is closed. The wider audit remains open under #447. |
| [Named hosts](stories/04-deploy-to-a-named-host/STORY.md) | Verify owner isolation and recovery with current storage keys. |
| [Storage](tasks/07-deployment-storage/task.md) | The native checks pass on all three systems. Pull request #2518 merges the storage changes. |
| Presets | Verify the version 6 catalog and release inputs for issue #2076. |

Run the external WireGuard check last.
The owner approves the signed tag at revision `4ccd0f2fd`. The [production run](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875) must pass before publication.

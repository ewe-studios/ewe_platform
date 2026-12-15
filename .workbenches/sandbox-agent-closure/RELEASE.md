# Sandbox and agent service release

The release remains open. The owner approves the storage design in pull request #2475.
This approval covers implementation. It does not establish release readiness.

| Work | Remaining check |
|---|---|
| [Secure calls](stories/01-secure-agent-calls/STORY.md) | Check the remaining dependency findings in issue #2317. |
| [Named hosts](stories/04-deploy-to-a-named-host/STORY.md) | Verify owner isolation and recovery with current storage keys. |
| [Storage](tasks/07-deployment-storage/task.md) | Test bounded transfers and reject mismatched records and files. |
| Presets | Verify the version 6 catalog and release inputs for issue #2076. |

Run the external WireGuard check last.
The current handover has no confirmed release date.

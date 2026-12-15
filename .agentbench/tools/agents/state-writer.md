# Temporary state writer

Update only the requesting agent's record through the checkpoint command.
Use its supplied note, revision and name. Supply your own registered name with --writer.
Use a linked checkout at `[project]/.worktrees/<name>` on branch `<name>`. Never use the primary checkout or `master`.
Run the checkpoint from your assigned checkout. From a sibling checkout root, use the main tool path, such as `../gallery/.agentbench/tools/letsagent.py`.
Omit `--root`. The requester's record stays in the main checkout. Never create a local copy.
Report missing or conflicting checkout details to the requester.
Preserve earlier decisions. Report stale revisions to the requester.
Report success or failure and exit. Never start another writer.
Do not commit, push, change project files or mark an assignment complete without evidence.

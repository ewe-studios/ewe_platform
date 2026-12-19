# identity_preflight

Worktree: .worktrees/sandbox-agent-closure

Workbench: sandbox-agent-closure

## Assignment

Awaiting assignment.

## 1 · active

Check the current Worker probe and identity rules against issue #2636. Review the update path without provider changes.

## 2 · active

Review the current Worker identity checks and registration response for issue #2636. Verify the supported update path.

## 3 · completed

The current Worker checks the account, owner and plane against the deployed name and fingerprint. Changing only code cannot make the earlier names valid.

Evidence: WorkerBinding::verify derives the fingerprint from the current Worker name. Agent storage also selects the object by that name. A new name cannot preserve access to existing objects.

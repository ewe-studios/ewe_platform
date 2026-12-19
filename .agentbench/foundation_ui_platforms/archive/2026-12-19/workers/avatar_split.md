# avatar_split

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Separate Avatar and AvatarGroup user scenarios from renderer checks. Preserve three original test groups. Own registration and inventory for Avatar only.

## 1 · completed

Separate Avatar behavior and rendering. Verify focus after leaving and reopening the panel.

Evidence: Mac passes 29 checks. Each wrong observation fails at its intended assertion. Both revised keyboard cases pass and reject incorrect focus. See checks/explorer-test-migration/avatar.md.

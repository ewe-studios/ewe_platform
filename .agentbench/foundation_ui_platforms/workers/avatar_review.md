# avatar_review

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Repair the remaining native library lint failures outside libsql_delta on Mac. Preserve Linux behavior.

## 1 · active

Verify Avatar groups and repair portrait order under issue 2579 on Mac.

## 2 · active

Review stories 80 to 119 against the updated specifications. Verify Avatar groups and native file handling.

## 3 · verifying

Native strict library checks pass. Avatar acceptance target builds in a scoped export.

Evidence: native-focused-tests.log 79 passed, 1 ignored. native-strict-final.log passed.

## 4 · verifying

Mac native library and executor checks pass. Linux file offset and watcher tests wait for the shared build lock. Avatar checks run with separate Local and Server fixtures.

Evidence: native-focused-tests.log, native-two-tests.log, native-exec-tests2.log, native-exec-lint2.log and native-targets/mac-integrated.log. Coverage 80 to 119 includes 160 valid links.

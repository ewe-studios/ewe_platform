# todo_fix

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Repair the browser readiness and graphics adapter checks for Todo under #2433 and #2434. Use Mac Chrome.

## 1 · completed

Repaired #2433 and #2434. Poll readiness from the host and activate the reloaded tab. Set SwiftShader for both graphics interfaces only in the Linux Todo game check.

Evidence: Mac Chrome passed both Todo checks and strict Clippy. Three extra software-rendered game checks passed with both Linux flags in Mac Chrome. Setting only the WebGPU flag lost the device. Linux requires hosted verification. The staged files match todo.patch.

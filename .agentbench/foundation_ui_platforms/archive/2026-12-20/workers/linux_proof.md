# linux_proof

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Check regression coverage for duplicate controls and window identity on Linux.

## 1 · completed

The Linux specification checks positive window selection and roles. The patch adds rejection of a partial match and a different window. No public fixture produces duplicate accessibility nodes. The patch passes git apply --check. I run no builds per assignment.

Evidence: .artefacts/ci2663/linux-observation-tests.patch, backends/foundation_ui_native/tests/inspection_spec/linux.rs, backends/foundation_ui/tests/gpui_inspection/collections.rs

# chart-reflow-2804

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Mac worker /root/attachment_tests owns story 102 row 836 after the regional comparison. Check legend, date and statement visibility when the panel narrows.

## 1 · active

Both desktop modes show clipped text with system fonts. Issue #2875 tracks the narrow layout. Verify the date classification and test natural wrapping before changing the layout. Keep row 836 partial.

## 2 · active

Combined tests pass 14 of 16. Annual narrow captions report a column center of 138.63635 in both modes. Fix and rerun under #2875.

Evidence: .artefacts/2793/chart-device-stack-2804/combo/resize/combined-results.tsv

## 3 · completed

Issues #2875 and #2879. The corrected annual plot retains its height during Replay. All 20 focused checks pass.

Evidence: .artefacts/2793/chart-device-stack-2804/combo/resize/combined-results.tsv

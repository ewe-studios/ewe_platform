# Desktop Avatar review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) covers the [Avatar examples](../explorer-coverage/06-visuals.md#avatar).
The [Explorer plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md#continue-the-desktop-checklist) requires tests before implementation.
The shared macOS runner uses a simulated desktop on `feature/ui-coverage-controls`.
Local mode runs on the device. Signed Server mode sends signed view state to the server.

## Baseline

The runner stores logs in `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.
The baseline executable has fingerprint `55ebe9321d8397c54216560ecfb906d2fef76b40f3d4095d55866b8c9983a3ee`.
The log `reference-followup-toggle-stepper-avatar-progress-baseline.log` records three failures.
The first group lacks its first portrait. The Remove image action is absent. Medium has no selected state.

## Desktop checks

| Test | Expected result |
| --- | --- |
| [Portrait](https://github.com/ewe-studios/ewe_platform/blob/b51745b8623bc52dd7a7b14ea98144d1a9147ad4/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/avatar_review.rs#L19) | Click Remove image to see JL. Back keeps JL in the preview. Enter restores the image and keeps focus. |
| [Groups](https://github.com/ewe-studios/ewe_platform/blob/b51745b8623bc52dd7a7b14ea98144d1a9147ad4/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/avatar_review.rs#L62) | Show three and five images. Toggle the first ellipsis and +3 together. Keep the second ellipsis. |
| [Sizes](https://github.com/ewe-studios/ewe_platform/blob/b51745b8623bc52dd7a7b14ea98144d1a9147ad4/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/avatar_review.rs#L94) | Change the images, placeholders and groups together. Keep both custom portraits at 100 pixels. Reset selects Medium. |
| [Gallery](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_outcomes.rs#L367) | A failed image shows JL. Reset restores the image and hides +3. |

The shared runner compiles the revised tests in `reference-followup-final-controls-green-compile.log`.
The executable has fingerprint `3072ba8907a032d4e305c757bb4d5109f81071efde056b1661d2320ffd82c9c9`.
The revised tests add pointer input, keyboard focus, image labels and Back navigation after the baseline.
All three Avatar checks pass on macOS in both modes. See line 20 of `reference-followup-avatar-green.log`.
The assigned Visual sample regression also passes. See `reference-followup-final-controls-regression.log`.

The runner used this command for the historical result.
Use the [migration record](../explorer-test-migration/avatar.md) to run the current checks.

```sh
target/uat/build/component_explorer/5075f0e4ae1ced1c/out/desktop_headless-5075f0e4ae1ced1c avatar_review:: sample_routes::assigned_visual_sample_outcomes --test-threads=1
```

## Remaining checks

- [ ] Review the [source differences](learnings.md) with the owner.
- [ ] Compare wide and narrow views in both themes. Check screen reader announcements.
- [ ] Verify Linux and Windows separately. Web and mobile checks remain open.

# Check Explorer desktop review corrections

Use the [approved correction brief](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md#desktop-review-corrections).
Run these commands in the assigned Mac worktree with the normal build storage.

```sh
mise exec -- cargo test --locked --offline --profile uat -p component_explorer \
  --features desktop-headless-acceptance --test desktop_headless
mise exec -- cargo test --locked --offline --profile uat -p component_explorer \
  --features desktop-headless-acceptance --test integration
```

The Explorer desktop target runs the named actions in Local and signed Server modes.
The preview uses public Foundation controls.
The raster evidence uses the macOS Metal renderer with a simulated window.
It captures the rendered controls at wide and narrow sizes in light and dark appearances.

| Check | Expected result |
| --- | --- |
| Calendar | Friday and Monday skip both blocked weekend days. Wednesday stays blocked. |
| Rating | The last enabled and locked options fit. Pointer and keyboard activation select the enabled option. |
| Pagination | Next page fits and responds. The locked command stays inactive. |
| GridLayout | The occupied cell and move target fit. Drop on the free cell and reflow with the keyboard. |
| Badge | The pin stays clear of the attached text. The native layout follows both reading directions. |
| Button | Disabled and enabled faces differ. The Finish action becomes available during a save. |
| EditorDiff | Original and Modified stay identified. The paired rows scroll together. |
| Quantity | The card and detail show the same range. Correction preserves the other inputs. |
| Story return | Each detail uses the translated return label and returns focus to the same story. |

[Calendar coverage](../explorer-coverage/03-forms.md#calendar) · [Story checks](../explorer-story-review/check.md) · [Progress](progress.md)

# Check the gallery examples

Run this command from the workbench directory with Python and the uv package manager.

```sh
uv run --no-project --with gherkin-official==43.1.1 python -B checks/gallery-scenarios/check.py
python3 -B checks/visual-reference/check.py
```

The first command compiles the examples for all 84 gallery pages.
Each example needs setup, one action and a visible result. Each name must identify one example on its page.
The second command checks the Kit images, their links and the section captions.

These commands check documents. They do not operate the application.
For each example, compare the result with the specified values and the matching Kit image.
Record the host, delivery mode and actual result. Keep the case open if a driver cannot observe the result.

## Review each tab against Kit

Use the Kit revision in the [assignment](../../tasks/01-component-stories/task.md).
Open the story, its gallery feature, its acceptance examples and each linked Kit image together.

1. Compare the initial selection, section order, labels, symbols and controls with the Kit example.
2. Check each group separately. Match each value to its row, column and unit.
3. Distinguish fixed example data from values that Kit generates on each run.
4. Follow each action through the Kit source. Check what changes and what stays unchanged.
5. Confirm that each action exists in the stated section. Keep separate application workflows outside the gallery.
6. Check the story, plan and visual check for conflicting instructions.
7. Ask a different reviewer to repeat the comparison after each correction.

For [List](../../stories/59-list/checks/04-acceptance/gallery.feature), swap the prices of the two Veum Group rows.
The names and section counts still match. The price check must fail in both industries.
For [Avatar](../../stories/99-avatar/checks/04-acceptance/gallery.feature), replace the lower ellipsis with a number.
The portrait counts still match. The overflow check must fail.
For [Speech](../../stories/42-speech/checks/04-acceptance/gallery.feature), insert the first sentence before the user stops listening.
The final text still matches. The check during dictation must fail.

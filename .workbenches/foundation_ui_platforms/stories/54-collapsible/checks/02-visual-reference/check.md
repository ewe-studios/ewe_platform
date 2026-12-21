# Collapsible visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/16-collapsible.jpg](../../../../design/explorer-review/reference/light/16-collapsible.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The answer appears below the question and ChevronRight changes to ChevronDown | The password question is closed | I click the question text away from the arrow | The answer appears below the question and ChevronRight changes to ChevronDown |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Push, Email and SMS appear below the trigger with only Push checked | I closed the initially open Notification settings | I expand Notification settings | Push, Email and SMS appear below the trigger with only Push checked |
| The child row appears with its own details still hidden | I closed components while ui was closed | I open the parent without activating the child | The child row appears with its own details still hidden |

Use the gallery acceptance checks for these examples.

- Basic
- Row trigger
- Bottom trigger
- Settings
- Row actions
- Nested
- Profile

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 54-collapsible
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use [section measurements](../04-acceptance/visuals.md) for each comparison.
Only the first five sections have a light image. Use source rules for Nested and Profile.

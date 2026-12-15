# History — Return to a previous entry visual reference check

**Capture coverage** unavailable

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

No Kit capture shows this example. Use the feature checks to record the missing comparison.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Return to a previous entry | C replaces the forward branch from A | I inspect the navigation controls on the new branch | Back is available and Forward appears disabled |
| The current entry has no forward branch | the current entry has no forward branch | I inspect Forward | the disabled control offers no active destination |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Return to a previous entry | I have undone two grouped editor changes | I choose Redo | both changes return in their original order |
| Start a new edit after undo | I undo two grouped changes | I make a new edit after undo | Redo cannot restore the abandoned changes |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 95-history
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

# Empty — Recover from an empty search visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/29-empty.jpg](../../../../design/explorer-review/reference/light/29-empty.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Compare the [styled component](../../features/02-styled-component.md) with the light capture at 1141 by 1399 pixels.
Default centers a 32-pixel Folder tile above the title. Its two actions have an eight-pixel gap. Learn more sits below.
Outline has an inset dashed border and HardDrive. Background uses a muted fill at 30 percent opacity.
Bell sits above No notifications. RotateCw precedes Refresh. Only the Avatar heading and description follow in this image.

## Gallery

Check the [gallery feature](../../features/03-story.md). Use the [19 cases](../../features/03-story.md#scenarios) in both modes. Scroll through Minimal.
Compare avatar order, Plus, both Search prefixes, Folder on result rows and Inbox above the Chinese text.
Check the [source](../../research/01-source.md) for content below the capture. No dark or lower capture exists.

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 92-empty
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

# Carousel — Move through a collection visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/12-carousel-page2.jpg](../../../../design/explorer-review/reference/light/12-carousel-page2.jpg)
- [light/12-carousel.jpg](../../../../design/explorer-review/reference/light/12-carousel.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I reach the last item in a bounded row | looping is off | I reach the last item in a bounded row | the Next control looks disabled and cannot advance |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I press Right on the first item | the Basic example starts on the first item | I press Right on the first item | the centered numeral 2 appears with the second indicator selected |
| B5 — I choose Previous on the second item | the second item is current | I choose Previous on the second item | the first item returns |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 101-carousel
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Compare [all six groups](../04-acceptance/visuals.md). Record missing capture areas separately from measured pixels.

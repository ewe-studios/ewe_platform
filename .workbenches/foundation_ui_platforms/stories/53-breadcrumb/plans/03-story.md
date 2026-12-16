# Breadcrumb — Story plan

The owner approves this plan on 15 December 2026.

## Test plan

1. Set up this case. The Interactive example shows Home, Documents, Projects and Current.
2. Activate Documents.
3. Verify the result. The example displays “Selected: Documents”.
4. Set up the second case. The Default trail reads Home, Documents and Projects.
5. Activate its plain Documents crumb.
6. Verify the result. No selected-message appears and Projects stays current.
7. Activating a segment without a callback leaves the selection unchanged.

## Implementation plan

Open the example by its name. Use its visible controls and record each result.
Record the scenario evidence against [the feature](../features/03-story.md).

- [Kit visual references](../research/01-source.md#reference-images)

## Acceptance correction on 16 December 2026

The owner pauses product changes. This correction covers tests and reference evidence only.

1. Compare the [initial Kit view](../../../design/explorer-review/reference/light/08-breadcrumb.jpg) with the open page.
2. Check both descriptions and both framed trails. Reject Report, Reset and an initial selection.
3. Check every plain label and every link against the [gallery cases](../checks/04-acceptance/gallery.feature).
4. Verify label order, centering, chevron count and direction in both themes.
5. Record the Local and in-process Server results separately from visual evidence.

[Measured Kit layout and rejection checks](../checks/04-acceptance/visuals.md)

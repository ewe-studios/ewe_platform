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
3. Check every plain label and every link against the [gallery cases](../features/03-story.md#scenarios).
4. Verify label order, centering, chevron count and direction in both themes.
5. Record the Local and in-process Server results separately from visual evidence.

[Measured Kit layout and rejection checks](../checks/04-acceptance/visuals.md)

## Desktop audit for issue 2588

The [feature](../features/03-story.md) requires two paths. Revision `ceaf21759` shows one path with Report and Reset.
Compare the [measured examples](../checks/04-acceptance/visuals.md) with the light image below.

![Kit Default and Interactive paths](../../../design/explorer-review/reference/light/08-breadcrumb.jpg)

1. Center the paths in two 854 by 57 frames. Check column 271 and rows 203 and 359.
2. Keep Home, Documents and Projects inactive in Default. Use foreground text for Projects.
3. Keep Home inactive in Interactive. Expose Documents, Projects and Current as links.
4. Start without a report. Show one foreground line 16 points below the path after the first active selection.
5. Replace that line after each selection. Keep Current in the last position.
6. Verify the chevrons, six-point gaps, keyboard input, focus and reversed reading direction.
7. Preserve the Sidebar and editable preview behavior. Test both delivery modes and narrow layouts.
8. Compare native captures when the screen permits capture. Record unresolved observations separately.

# List — Story plan

The previous plan records approval on 15 December 2026. This revision awaits review. Product work stays paused.

## Test plan

1. Set up this case. Program Development has Harbor Labs as its second company in section 5. Veum Group is selected.
2. Choose “Section 5, Row 1” from Go To.
3. Verify the result. Harbor Labs appears at the center and Veum Group stays selected.
4. Set up the second case. The List example is at the bottom with the Go To menu open.
5. Choose Top.
6. Verify the result. The first row becomes visible again.
7. Disable Selectable before clicking a row and check that selection stays unchanged.

## Implementation plan

Open the example by its name. Use its visible controls and record each result.
Record the scenario evidence against [the feature](../features/03-story.md).

- [Kit visual references](../research/01-source.md#reference-images)

## Review the complete List example

Compare the [Kit List image](../../../design/explorer-review/reference/light/41-list.jpg) with the running desktop detail at 1141 by 1399 pixels.
Read the [company rows](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L153) and [menu actions](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L706).

1. Start with 100 companies. Group them by industry. Use repeatable data for tests.
2. Check the page title, description, toolbar, search field, border, row spacing and scroll area.
3. Check folder icons, section numbers, industry names and each section total.
4. Check each company name, price and percentage. Use green for gains, red for losses and normal text for zero.
5. Check that a refresh keeps each company name and industry.
6. Filter company names without regard to case. Check no matches, then clear the query.
7. Confirm and cancel selection in separate examples. Check the selected company by identity.
8. Check Top, Selected, Section 5 Row 1 and Bottom as separate actions.
9. Use section index 5 and row index 1 for the named jump. Kit counts from zero.
10. Measure the visible row against the list bounds. Check that scrolling preserves the selection and filter.
11. Check Selectable, Searchable, Loading, Lazy Load and Draggable separately. Check each menu mark and effect.
12. Check that loading more records preserves the current search without duplicate rows.
13. Check the insertion line, movement within and between sections, selection after drop and cancellation outside the list.
14. Check the compact preview and full detail separately. Repeat on Local and signed Server where supported.

Keep the expected values in the shared examples. Use a separate check for renderer geometry.
A named row can exist outside the visible area. Its presence alone cannot prove a successful scroll.
Keep test captures separate from Kit references. Return each mismatch to its worker and repeat the failed check.

### Named jump cases

Use at least six sections and at least two rows in section index 5 for the successful jump.
Kit generates company records. The reference image can show fewer rows in that section.
Use a separate case with no row at the requested position. Check that the viewport stays in place.
See [issue 2575](https://github.com/ewe-studios/ewe_platform/issues/2575).

[Detailed acceptance examples](../checks/04-acceptance/check.md) apply to this correction.

Compare [all nine industry groups](../checks/04-acceptance/visuals.md) in Local and in-process Server. Record each unverified visual detail separately.

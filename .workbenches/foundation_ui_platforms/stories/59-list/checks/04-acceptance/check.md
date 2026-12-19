# List acceptance examples

Use the [Kit image](../../../../design/explorer-review/reference/light/41-list.jpg) for displayed values in the first four visible sections.
Kit generates different data on each launch. Supply fixed records for these tests.
This small example includes records for the hidden section indices 0, 2 and 3.
Use a separate set with Harbor Labs for the successful jump. The image has only one company in section 5.

Supply records in this order. The first company for each industry determines its section number.
The Kit example suppresses sections 0, 2 and 3 even when they contain data.

| Industry | Company | Price | Change |
| --- | --- | --- | --- |
| Hidden A | Alpha | 1.00 | 0.00% |
| Staffing and Recruiting | Feeney and Hartmann Group | 951.77 | -11.12% |
| Hidden B | Bravo | 2.00 | 0.00% |
| Hidden C | Charlie | 3.00 | 0.00% |
| Commercial Real Estate | Brekke and Witting Group | 743.29 | -16.81% |
| Program Development | Rippin and Yost and Sons | 240.26 | 30.28% |
| Staffing and Recruiting | Veum Group | 66.80 | 31.78% |
| Fine Art | Littel and Harris Group | 451.83 | -49.87% |

Run the fixed company examples in [the gallery scenarios](../../features/03-story.md#scenarios).

## Check the assertions

Use the [Kit source comparison](../03-kit-review/check.md) and the [plan](../../plans/03-story.md).
Kit uses indices that start at zero. The named command targets section index 5 and row index 1.
Use the five visible companies for the missing target. Add Harbor Labs for the successful jump.
Test the exact position as well as the visible company identity.

Change one observed value at a time. Keep the expected rows fixed.
Swap two prices. Move a row to the wrong group. Reverse two rows. Change a sign. Duplicate a company.
Report a wrong subtotal. Leave an empty heading after search. Return a row outside the visible bounds.
Each change must fail the corresponding check.

## List gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/41-list.jpg)

[Visual checks by section](visuals.md) cover all nine visible headings. Use the extended fixture for sections 7 through 11.

## Additional fixed inputs

- For the jump, add Harbor Labs to Program Development. Add Office 1 through Office 24 to Commercial Real Estate.
  Add Gallery 1 through Gallery 24 to Fine Art. Give each added company 40.00 and 0.00%.
- For scrolling, use hidden Alpha followed by Studio 1 through Studio 200 in Fine Art.
  Each Studio quote reads 40.00 and 0.00%. Count the heading and footer when measuring the threshold.
- For the last batch, extend the Studio sequence to 5899. Alpha remains hidden.
  After one batch, check 6099 visible companies and 6100 source records. Scroll again and reject another batch.

## Open verification

The desktop checks use a taller window for extended data. Compare relative row centers within two pixels.
Use the original window size for the separate full image check. Verify the bottom clip before scrolling.
Check the [visual limits](visuals.md) and record Local and in-process Server results separately.
The visible rows cannot prove the initial hidden population, delivery of a confirmation event or the absence of another window.
The fixture supplies initial records and refresh values. It cannot prescribe the next batch with one matching Group company.
Check the original records for duplicates after the batch. A final count alone cannot prove record identity.

## Independent review 41

Run the List cases in both modes. Use [the manual comparison](visuals.md#manual-comparison-for-each-delivery-mode) for paint checks.
Check the search field configuration, nine painted folders, fifteen aligned quotes and the outer results border separately.
Report missing search artwork even if the field requests a magnifier. Record both Veum prices by section.

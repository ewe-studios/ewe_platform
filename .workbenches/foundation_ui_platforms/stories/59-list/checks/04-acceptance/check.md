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

Run the seven fixed company examples in [the gallery scenarios](gallery.feature).

## Check the assertions

Use the [Kit source comparison](../03-kit-review/check.md) and the [plan](../../plans/03-story.md).
Kit uses indices that start at zero. The named command targets section index 5 and row index 1.
The earlier feature summary describes the first row of the fifth section. That description conflicts with the source.
Test the exact position as well as the visible company identity.

Change one observed value at a time. Keep the expected rows fixed.
Swap two prices. Move a row to the wrong group. Reverse two rows. Change a sign. Duplicate a company.
Report a wrong subtotal. Leave an empty heading after search. Return a row outside the visible bounds.
Each change must fail the corresponding check.

## List gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/41-list.jpg)

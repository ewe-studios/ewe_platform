# Stepper visual checks

## Measured light image

Use the [original Kit image](../../../../design/explorer-review/reference/light/72-stepper.jpg) at 1141 × 1399 pixels.
Read approximate pixel positions from the top left. Each pair gives horizontal position first.
The sidebar ends at x 254. Stepper has a pale selection bar near y 912.
The bold black Stepper title starts near (271,61).
The gray subtitle starts at (271,100) and reads “A step-by-step process for users to navigate through a series of steps.”
A thin divider crosses the page at y 135.
The joined white buttons “Size: Medium” and “Options” occupy (952,152) to (1125,176), in that order.
They have thin gray outlines, rounded outer corners and dark regular text.
Reject extra orientation or reset controls.

Apply these checks to each section below.
Regular gray headings start at x 271, about 28 pixels above each frame.
White frames span x 271 to 1125 with a thin light gray border and rounded corners.
Leave about 40 pixels between each frame bottom and the next heading.
Center the contents horizontally with about 17 pixels above the circles.
Use dark regular captions and descriptions, smaller than the headings.
Keep all text on one line per caption or description. Reject clipping, overlap, wrapping or overflow.
Use dark filled circles with white content through the current step.
Use pale gray circles with dark content after it.
Connect adjacent circles through their centers. Stop each line before the circle edge.
Only lines before the current step are dark. All later lines are pale.
Reject extra or missing sections, steps, lines and labels. Reject shifted groups, unequal pitches or incorrect diameters.
Compare the four frames at the reference viewport. Use relative alignment at other widths.

## Horizontal Stepper

[Kit at y 192](../../../../design/explorer-review/reference/light/72-stepper.jpg)

The frame spans y 220 to 305. Centers lie at x 470, 688 and 907 on y 249.
Show 1, 2 and 3 above Step 1, Step 2 and Step 3.
Align caption starts with circle left edges near y 272. Only the last circle is pale.
Select Step 3. All circles and both lines turn dark. Keep all numbers.

## Icon Stepper

[Kit at y 345](../../../../design/explorer-review/reference/light/72-stepper.jpg)

The frame spans y 373 to 458. Centers lie at x 470, 617, 765 and 912 on y 402.
Pair Calendar with Order Details, Inbox with Shipping, Frame with Preview and Info with Finish.
Use thin line icons inside circles. Reject emoji in captions.
Align captions with circle left edges near y 425. Only Calendar starts dark.
Choose Shipping. Calendar and Inbox share the dark fill. The first line turns dark.

## Vertical Stepper

[Kit at y 498](../../../../design/explorer-review/reference/light/72-stepper.jpg)

The frame spans y 526 to 840. Centers lie near x 622 at y 555, 633, 711 and 789.
Show Building2, Asterisk, Folder and CircleCheck in order. Only CircleCheck starts pale.
Place each title at x 642 beside its circle. Start its description about 23 pixels lower at the same left edge.
Use the exact pairs below. Select Step 4. Keep the last description and darken the last circle and line.

## Text Center

[Kit at y 880](../../../../design/explorer-review/reference/light/72-stepper.jpg)

The frame spans y 908 to 1016. Centers lie at x 538, 698 and 858 on y 937.
Center 1, 2 and 3 in their circles. Only 1 starts dark.
Center titles near y 965 and descriptions near y 988 on each circle axis.
Select Step 3. All three circles turn dark. Other groups keep their choices.

| Title | Vertical Stepper | Text Center |
| --- | --- | --- |
| Step 1 | Description for step 1. | Desc for step 1. |
| Step 2 | Description for step 2. | Desc for step 2. |
| Step 3 | Description for step 3. | Desc for step 3. |
| Step 4 | Description for step 4. | No fourth item |

## Source dimensions and states

The [story](../../research/01-source.md) sets each inner example width to 480 logical pixels.
Vertical items one through three use bottom padding token pb_8.
The [item](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/stepper/item.rs) sets a four-pixel line gap.
The [trigger](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/stepper/trigger.rs) uses gap_1 below circles and gap_2 beside them.

| Size | Diameter in logical pixels | Line thickness in logical pixels | Circle content |
| --- | --- | --- | --- |
| Extra small | 8 | 1.5 | Empty |
| Small | 18 | 2 | Number or icon |
| Medium | 24 | 2 | Number or icon |
| Large | 32 | 3 | Number or icon |

Options toggles the Disabled check for all groups. Keep the choices and fills.
Reject pointer and keyboard changes while disabled. Restore selection input when enabled.
Only enabled future markers use hover and pressed secondary colors. Show a ring for visible keyboard focus.
The image records only the initial light state.

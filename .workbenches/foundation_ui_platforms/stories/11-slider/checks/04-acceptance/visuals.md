# Slider visual checks

Use the original Kit [top](../../../../design/explorer-review/reference/light/68-slider.jpg) and [continuation](../../../../design/explorer-review/reference/light/68-slider-page2.jpg).
Both light images measure 1141 × 1399 pixels. Coordinates below are approximate image pixels from the upper left.
Frame and rail spans include both end pixels. Centers and text anchors are approximate.
Gigabytes (GB), kelvin (K) and decibels (dB) follow the displayed numbers.

## Shared image measurements

The sidebar ends at x254. Slider is selected between Skeleton and Speech.
The fixed white header shows bold “Slider” near (271,61), about 24 pixels tall.
Below it, show “Displays a slider control for selecting a value within a range.” in muted text near (271,100).
The divider stays at y135. The footer starts at y1370. The second view shifts the examples up 473 pixels.
Keep one scroll column. Clip only at the viewport. Do not draw the captured pointer or its halo.
At the top, right-align the white outlined Options button within x1056–1124 and y152–175.
It has rounded corners, dark text and no leading icon. Open it to see only Disabled.
Check Disabled to lock all tracks. Show the check only when locked. The images show the closed menu.

Apply these measurements to each section below. Left-align each muted heading at x271 and its smaller description about 23 pixels lower.
Headings look about 16 pixels high and descriptions about 12. Leave about 40 pixels from each frame bottom to the next heading.
Each white rounded frame spans x271–1124 with a fine light gray border. Center the content at x698.
Allow about 16 pixels inside the frame above and below the group.
Keep each medium dark label left and its muted smaller value right on one line.
Labels look about 16 pixels high and values about 14, except where specified.
Use a rounded light gray rail about 6 pixels thick with near-black fill and white circular thumbs about 16 pixels across.
Each thumb has a thin gray outline. Fill from the left unless specified. Start enabled and unfocused.
Reject missing, duplicate, additional or reordered sections, labels, controls and icons. Only Color Picker has an action icon inside a section.
Reject off-center groups, stretched rails, clipped text, overlapping labels, misplaced thumbs or fills past their endpoints.
At narrow widths preserve order and readable values. Check horizontal overflow separately from vertical scrolling.

## Source dimensions and styles

[Kit story](../../research/01-source.md) uses a centered column with `gap_3` and `w_128` sections.
Horizontal groups use 360 logical pixels. Default and Range use `p_4`, large corner radii and `gap_4`.
Reverse, Playback speed and Output level also use `gap_4`. Duration uses `gap_2` and `px_4` around its scale.
Temperature uses `gap_3` and a strip of height `h_3`. Picker columns use `h_32`, `gap_3` and centered children.
The subtitle uses `gap_2`. These source names describe spacing and size settings. Use the image measurements for captured geometry.

## 1. Default

[Top](../../../../design/explorer-review/reference/light/68-slider.jpg) heading y192. “Adjust a single value within a defined range.”
Frame y239–372. A second white rounded box has a one-pixel theme border at x518–877, y256–355.
Show “Output volume” and “75” at y286. Rail x535–860 at y327. Thumb x746.
Step by 15 from -255 to 255. Reject a percentage suffix.

## 2. Range

[Top](../../../../design/explorer-review/reference/light/68-slider.jpg) heading y413. “Choose minimum and maximum values together.”
Frame y460–591. Inner background x518–877, y477–574 uses muted color at 40 percent opacity without a border.
Show “Price range” and “$12..45” at y506. Rail x534–861 at y547.
Fill only between x573 and x682. Keep two independent thumbs on one 0–100 scale with unit steps.
Reject separate rails, crossed endpoints and a second currency sign.

### Check the range before moving either thumb

1. Open Slider in English at the top in Local mode. Repeat in signed Server mode.
2. Compare the first capture at its original size. Inspect the frame at x271–1124 and y460–591.
3. Check the 360 × 98 inner card. Align “Price range” at x534 and the right edge of “$12..45” near x861.
4. Check the medium dark label and smaller muted value on the same row near y506, above both thumbs.
5. Open the platform accessibility inspector. Select the group containing both thumbs. Read its name as “Price range”.
6. Inspect its sliders in order. Expect “Minimum price” at 12 and “Maximum price” at 45.
7. Reject a missing, duplicated, clipped or shortened label. Fail if only the thumb names identify the range.
8. Move the lower thumb to 20. Check “$20..45” and confirm the upper thumb stays at 45.

The [Kit example](../../research/01-source.md) sets the visible text at line 353 and the accessible name at line 363.

## 3. Reverse

[Top](../../../../design/explorer-review/reference/light/68-slider.jpg) heading y632, frame y679–778.
[Continuation](../../../../design/explorer-review/reference/light/68-slider-page2.jpg) heading y159, frame y206–305.
“Reverse the fill direction for remaining capacity.”
Show “Storage remaining” and “5 GB” at y709 in the first view. Rail x518–877 at y750.
Fill from x698 to the right edge. Subtract the selection from 10. Reject a left fill or mirrored input.

## 4. Duration

[Top](../../../../design/explorer-review/reference/light/68-slider.jpg) heading y819, frame y866–991.
[Continuation](../../../../design/explorer-review/reference/light/68-slider-page2.jpg) heading y346, frame y393–518.
“Compose a slider with a labeled tick scale.”
Show “Duration (months)” and “5” at y896 in the first view. Rail x534–861 at y929. Thumb x671.
Center 13 ticks at equal intervals from x534 to x862 near y941. Show “0 2 4 6 8 10 12” below near y967.
Source uses a 34-pixel scale and 32-pixel centered cells. Muted ticks measure one pixel wide and six or three high.
Reject odd labels, equal tick heights or a thumb between month positions.

## 5. Color temperature

[Top](../../../../design/explorer-review/reference/light/68-slider.jpg) heading y1032, frame y1079–1198.
[Continuation](../../../../design/explorer-review/reference/light/68-slider-page2.jpg) heading y559, frame y606–725.
“Place a color scale beside a regular slider.”
Show “Color temperature” and “3600 K” at y1109 in the first view.
Place the rounded strip at x518–877, y1134–1145. Blend yellow through white to cyan in equal halves without a center seam.
Source blends warning at 85 percent and information at 65 percent over the light background or dark theme foreground.
Keep a separate ordinary rail at y1170 with thumb x646. Reject a gradient on the rail itself.
Use 2000–6500 K in steps of 100.

## 6. Color Picker

[Top](../../../../design/explorer-review/reference/light/68-slider.jpg) heading y1239, frame starts y1267. Only the upper portion fits.
[Continuation](../../../../design/explorer-review/reference/light/68-slider-page2.jpg) heading y766, frame y794–955.
Replace the description with green “#40BF6380” at x1009 and an outlined Copy symbol near x1115 on the heading line.
Show two overlapping squares. After copying, briefly show Check and restore Copy. Confirm “Color copied to clipboard.”
Space four columns around their content. Center them near x488, 618, 768 and 902.
Vertical rails span y811–874. Fill upward from the bottom. Thumb centers are near y851, 843, 843 and 843.
Center dark regular labels near y901 and numbers near y926.
Read “Hue” 137, “Saturation” 50, “Lightness” 50 and “Alpha” 50.
Source starts at 0.38, 0.50, 0.50 and 0.50 on unit scales with 0.01 steps.
Multiply hue by 360 and the others by 100. Reject horizontal rails, a missing alpha byte or a permanent Check.

## 7. Playback speed

[Continuation](../../../../design/explorer-review/reference/light/68-slider-page2.jpg) heading y996, frame y1043–1142.
“Logarithmic mappings provide finer control near common values.”
Show “Speed” and dark regular “1.00×” at y1074. Rail x518–877 at y1114. Thumb x698.
Read 0.25×, 0.50×, 1.00×, 2.00× and 4.00× at equal quarters. Step by 0.05.
Reject a linear midpoint or an extra percentage row.

## 8. Output level

[Continuation](../../../../design/explorer-review/reference/light/68-slider-page2.jpg) heading y1183, frame y1230–1329.
“A dB fader from silence to +6 dB, with finer travel around 0 dB.”
Show “Level” and dark regular “0.0 dB” at y1261. Rail x518–877 at y1301. Thumb x806.
Reject a centered zero. For a track fraction p below 0.8, use `-60 × (1 - p / 0.8)²`.
Above it, rise linearly to “6.0 dB”. Show “-∞ dB” at the minimum. Leave the frame clear of the footer.

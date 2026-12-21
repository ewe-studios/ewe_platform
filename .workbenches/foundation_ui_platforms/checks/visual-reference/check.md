# Kit visual reference checks

**Trigger** after-feature

Run the file check from the Foundation user interface (UI) workbench directory.
Use Python 3.9 or later. The check uses files in this worktree.

## All component stories

    python3 -B checks/visual-reference/check.py

## One component story

Replace the folder name with the component story to check.

    python3 -B checks/visual-reference/check.py --story 02-button

A passing full run reports 118 stories, 84 dedicated panels, 138 dedicated captures, and zero problems.
Shared captures can appear in more than one story. The dedicated count includes each capture once.

Each story has a [check and manifest](../../stories/02-button/checks/02-visual-reference/check.md).
The manifest lists the filename and Secure Hash Algorithm 256-bit (SHA-256) digest.
Paths start at the [capture directory](../../design/explorer-review/README.md).
The script checks the manifest against the [capture inventory](../../design/explorer-review/images.tsv).
It uses the [source map](../../source-map.md) to match each dedicated story to its gallery panel.
For shared examples it checks the captures that the source evidence links.

## Review a component

1. Open the story check. Use its capture links to view the upstream reference.
2. Use the styled component and gallery steps to reproduce the example.
3. Compare the visible result with the Kit capture for the same state and theme.
4. Record the visible differences. Mark any state or theme without a matching capture.
5. Check interactive behavior in the running example. Record that evidence with the corresponding feature.

The file check verifies the references and their digests. The running example supplies product evidence.

## Check the gallery feature images

Each dedicated gallery feature embeds every matching Kit image once.
The heading names the theme and the visible sections. The image opens its full-size original.
The check compares the paths with the story inventory. It checks the theme and the link to the detailed scenarios.
Button, Accordion, Breadcrumb and Icon each have one additional detail image.
The checker verifies its assigned capture and exact alternative text.
A reviewer checks the section names, controls, colors, icon shapes and visible values against the original images.

## Check state captures, theme frames and icons

Each state capture records a separate view of an example.
The checker validates 41 state captures, three Kit theme frames and 87 Kit icons against their inventories.
Each assigned story must link its assets. A link in a different story fails the check.
The checker counts those assets separately from the 138 captioned light and dark captures.
Use Kit assets from this workbench. External images and unassigned assets fail the check.

## Check the measured visual records

The same command also checks each dedicated [visual record](../../stories/53-breadcrumb/checks/04-acceptance/visuals.md).
The [gallery feature](../../stories/53-breadcrumb/features/03-story.md) must link directly to that record. A section anchor is optional.

1. Start the record with the component name. Welcome uses the Kit title Introduction.
2. Give the original image width and height before any control dimensions.
3. Link every assigned Kit image, including dark views and later pages.
4. Name each section from the Heading and Description table in the gallery scenarios.
5. Include measured layout evidence beyond the original image size.
6. Mark any section outside the image. Use the Kit source for that section.

The checker reads the image headers and compares the first size pair with each assigned capture.
Use `1141 × 1399` or `1,141 by 1,399` for these images. Later size pairs can describe controls or test windows.
An image from another component, an external image or a Foundation Explorer capture fails the check.
The page title identifies the Page row. Tree and Shell use prose instead of heading tables.
The checker uses the named examples for those two pages.
It looks for a coordinate, range or length in each record. It ignores numbers in link destinations.

A passing record does not prove that each measurement matches the picture.
Compare each section with the assigned image. Check the order, relative positions, type, colors and icon shapes.
Check states outside the image against the source. Test the application separately.

## Check the verifier

    python3 -B checks/visual-reference/check.py --self-test

This command changes example strings in memory. It leaves the workbench files intact.
The controls cover direct and reference links, a later control size, and assigned state captures and icons.
The negative examples cover the wrong page, missing or incorrect links, missing captures and unrelated images.
They also cover incorrect dimensions, absent measurements, missing headings and a section name that appears only in a link destination.
The negative examples also cover missing assigned assets and links to external images.

## Compare desktop results with Kit

The [Alert Dialog measurements](../../stories/76-alert-dialog/checks/04-acceptance/kit/README.md) describe ten prompts and one closed gallery.
Compare each trigger with the [Kit story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs).
The [Alert Dialog inventory](alert-dialog.tsv) records the owner, size and checksum of each additional capture.
Keep this inventory separate from the [original asset inventory](assets.tsv).
All 11 images measure 2000 × 3500 device pixels. Only story 76 can use these images.
Keep all 138 original gallery captures. Pair each open prompt with its desktop result under the matching trigger.

A gallery feature can show desktop results outside the Kit sections and images.
A desktop report can also link these results.
Use local `.png` or `.jpg` files under that story’s `checks/04-acceptance/desktop/` directory.
The check reads the image header and requires positive dimensions.
It rejects missing files, symbolic links, remote images and results from another story.
Desktop results cannot replace a Kit section, prompt, preview or measured reference.

Run `python3 -B checks/visual-reference/check.py --self-test` to test valid comparisons and invalid substitutions.

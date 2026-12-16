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
A reviewer checks the section names, controls, colors, icon shapes and visible values against the original images.

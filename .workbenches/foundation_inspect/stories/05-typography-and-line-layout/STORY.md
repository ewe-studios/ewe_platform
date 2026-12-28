---
status: completed
completed: 2026-12-24
---

# Evaluate typography and line layout

## Context

- **Type hierarchy** is the size progression across heading levels and body text on a page.
- **Primary font face** is the first family in a font stack that is not a Cascading Style Sheets (CSS) generic family.
- **Tracking** is letter spacing divided by font size in `em` units.
- **Leading** is the ratio of rendered line height to font size.
- **Measure** is the rendered width of a text column or block in pixels (px) or estimated characters per line.
- **Line-box geometry** records rendered line rectangles, word rectangles, and vertical gaps between adjacent blocks.
- **Chinese, Japanese, Korean (CJK)** text follows distinct tracking, justification, and wrapping conventions.
- **Scalable Vector Graphics (SVG)** text scales by its rendered viewBox ratio inside a browser.
- **Unicode Transformation Format, 16-bit (UTF-16)** units measure string lengths for thresholds and snippet slices.
- An **`unknown` result** reports missing layout or style evidence and names the missing observation.
- A **`not-applicable` result** reports that a rule has no meaning on the inspected surface and gives the reason.

## Rust runtime

The confirmed asynchronous Rust runtime is `Valtron`, confirmed by the owner on 23 December 2026.
Asynchronous Rust tests use `#[valtron::test]`.

## Goal

[Inspect the running interface](../../GOAL.md).

## Outcome

As an application author, I evaluate all 15 typography and line-layout rules across server, static HyperText Markup Language (HTML), and live browser captures.
I catch overused primary fonts, flat type ladders, italic serif heroes, oversized long headlines, tiny body copy, and undersized interactive text.
I also catch crushed negative tracking, wide body tracking, tight leading, long uppercase runs, and narrow unhyphenated justified columns.
For layout-dependent line-box rules, I evaluate live browser captures and return explicit `unknown` outcomes on non-layout surfaces.

## Example

I inspect a landing page across static HTML and a live Chromium browser session.
The font and size rules report an overused `Inter` primary font, a flat size step below 1.25, and a 9px navigation link below the 11px functional floor.
On a hero with an 88px italic `Fraunces` heading, the hero rule flags the pattern while ignoring a 24px italic pull quote.

Next, the spacing and casing rules catch `-0.08em` crushed tracking at 16px, `1.14x` tight leading on wrapped prose, and a 120-character uppercase paragraph.
A narrow justified column without `hyphens: auto` fails, while an Arabic column passes.

Finally, the live browser geometry rules catch two 100-character lines in a wide paragraph, two crowded `h2` headings, a lone last word, and an unbalanced two-line heading.
When I run those four geometry rules on a static HTML file without layout, each returns `unknown` because line boxes are absent.

## Activities and narratives

### Activity 1: Evaluate font faces, type scale, and minimum text sizes

1. I identify each text element's normalized primary face, character share, brand-domain exemption, and font-load evidence for `overused-font`.
2. I settle dominant role sizes across headings and body text to test the 1.25 adjacent size step for `flat-type-hierarchy`.
3. I detect `h1` and `h2` italic serif headings at 48px or larger and long `h1` headlines at 72px or larger dominating the viewport.
4. I enforce the 12px reading floor for body copy (`tiny-text`) and the 11px functional and 10px smallprint floors (`undersized-ui-text`).

### Activity 2: Evaluate tracking, leading, casing, and justification

1. I measure negative tracking in `em` units against `-0.07` for body copy and `-0.09` at 40px or larger, exempting CJK text.
2. I flag positive body tracking above `0.05em` while standing down for short caps labels, single-line control labels, and CJK text.
3. I check multi-line body text below 24px for rounded leading ratios under `1.3` with lead-text, caps, code, and bold-title exemptions.
4. I flag non-heading uppercase body runs at 80 or more UTF-16 units and narrow unhyphenated justified columns at or below 45 characters per line.

### Activity 3: Evaluate live line-box geometry and wrapping balance

1. I measure per-line character estimates from rendered line widths and flag columns with two or more lines above `lineMax + 5`.
2. I measure `above` and `below` gaps for `h2`, `h3`, and `h4` headings with eyebrow folding and report pages with two or more crowded headings.
3. I advise on multi-line prose blocks with one lone word on a short last line (`straggler`) and two- or three-line headings with a short tail (`unbalanced-heading`).
4. I return `unknown` with an explicit layout-missing reason whenever line-box or spacing rules lack rendered geometry.

## Features

- [Font face, size, and hierarchy checks](features/01-font-face-size-and-hierarchy.md)
- [Leading, tracking, casing, and alignment checks](features/02-leading-tracking-casing-and-alignment.md)
- [Line-box and wrapping geometry checks](features/03-line-box-and-wrapping-geometry.md)

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Research approval | during-writing | Confirm owner approval for every research note before planning. |
| 02 | Documentation and style check | during-writing | Verify links, domain language, and Simplified Technical English (STE). |
| 03 | Scenario parity | after-feature | Verify every scenario maps to one named host test on each platform. |
| 04 | Specification lock | after-feature | Freeze confirmed features, plans, and executable specifications together. |
| 05 | Typography and line-layout validation | after-story | Prove all 15 typography rules across static source and live browser captures. |

# Feature: Line-box and wrapping geometry checks

## Context

**Line-box geometry** records each rendered text line's bounding width and position inside a running browser layout.
**Line length** (`line-length`) warns when running prose sets at least two rendered lines longer than `lineMax + 5` characters (default `80`).
**Heading rhythm** (`heading-rhythm`) warns when two or more `h2`, `h3`, or `h4` headings sit closer to the previous block than to their own content.
**Straggler** (`straggler`) advises when the last line of a multi-line prose block holds one word at `30` percent or less of the widest line.
**Unbalanced heading** (`unbalanced-heading`) advises when a two- or three-line heading ends with a line narrower than `35` percent of the line above it.
**Chinese, Japanese, Korean (CJK)** text, **Unicode Transformation Format, 16-bit (UTF-16)** units, and **HyperText Markup Language (HTML)** describe script exemptions, string lengths, and static surfaces.
See [Story 05](../STORY.md) and [Data models](../plans/data-models/03-line-box-and-wrapping-geometry.md).

## Domain models

| Model | Purpose | Controlled by |
| --- | --- | --- |
| Prose line-box sample | Holds reading-block eligibility, block width, nested list exclusions, rendered character count, per-line box widths, configured `lineMax`, and fine-print tier. | Live browser extractor |
| Heading gap sample | Holds heading tag (`h2` to `h4`), trimmed text, eyebrow-folded `above` gap, `below` gap, separating-block flag, and running-prose flag. | Live browser extractor |
| Wrapping balance sample | Holds block tag, computed wrap setting, authored-break flag, rendered line widths, word count, last two word rectangles, one-face flag, and column character density. | Live browser extractor |
| Geometry rule outcome | Reports rule identifier, severity (`warning` or `advisory`), status (`pass`, `fail`, `advisory`, `unknown`), measurements, and reason. | Geometry evaluator |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Line length flags reading blocks with at least two rendered lines exceeding `lineMax + 5` estimated characters minus nested list boxes and fine-print exemptions. |
| L2 | Conservation | Heading rhythm flags a page only when two or more eligible `h2`–`h4` headings are crowded or even under closing running prose without a separator. |
| L3 | Bound | Straggler advises on painted single-face non-CJK prose blocks of at least 30 characters per line when one lone trailing word fills at most 30 percent of the widest line. |
| L4 | Bound | Unbalanced heading advises on 2- or 3-line non-balanced headings of at least 3 words when the final line width is strictly below 35 percent of the line above. |
| L5 | Atomicity | Non-layout surfaces (`server`, static `html`, `svg`, or static native source) and captures missing line boxes or word rects return `unknown` with a clear layout reason. |

## Scenarios

```gherkin
Feature: Line-box and wrapping geometry checks

  Rule: Line length flags reading blocks with at least two rendered lines exceeding lineMax plus 5 estimated characters minus exemptions

    Scenario: Flag two long rendered lines and pass one long line with a short tail
      Given a live browser capture where paragraph A renders 2 of 3 lines above 85 estimated chars and paragraph B renders 1 long line and a short tail
      When I evaluate line-length with default lineMax 80
      Then paragraph A fails with warning severity while paragraph B passes

    Scenario: Demote or exempt legal fine print and exclude nested list boxes
      Given a wide paragraph containing a nested unordered list and a legal-marked fine-print disclaimer paragraph
      When I evaluate line-length
      Then nested list lines are excluded from the parent line count
      And the exempt legal disclaimer drops its finding while an advisory fine-print block sets advisory severity

  Rule: Heading rhythm flags a page only when two or more eligible h2-h4 headings are crowded or even under running prose

    Scenario: Pass a single crowded heading and flag when two headings crowd or sit even under prose
      Given page one with a single crowded h2 (8px above, 40px below) and page two with two such headings or two headings with equal gaps after running prose
      When I evaluate heading-rhythm on both browser captures
      Then page one passes while page two fails with warning severity on each qualifying heading

    Scenario: Fold eyebrow into above gap and skip headings in short cards or after separators
      Given an h2 preceded by a 16px eyebrow cluster with 48px above the eyebrow and an h3 inside a 180px card
      When I evaluate heading-rhythm
      Then the eyebrow folds into the heading cluster and both headings pass

  Rule: Straggler advises on eligible prose blocks when one lone trailing word fills at most 30 percent of the widest line

    Scenario: Advise at 30 percent last-line share and pass when two words share the last row or text-wrap pretty applies
      Given a 3-line non-CJK paragraph with one trailing word at 30 percent of the widest line, a paragraph with two trailing words on the last row, and a paragraph using text-wrap pretty
      When I evaluate straggler
      Then the lone-word paragraph returns status advisory
      And the two-word and text-wrap-pretty paragraphs pass

  Rule: Unbalanced heading advises on 2- or 3-line non-balanced headings when the final line is below 35 percent of the line above

    Scenario: Advise at 34 percent tail ratio and pass at 35 percent, 4 lines, or text-wrap balance
      Given a 2-line heading with last line at 34 percent of the line above, a 2-line heading at 35 percent, a 4-line heading, and a heading with text-wrap balance
      When I evaluate unbalanced-heading
      Then the 34-percent heading returns status advisory
      And the 35-percent, 4-line, and balanced headings pass

  Rule: Non-layout surfaces and captures missing line boxes or word rectangles return unknown with a clear layout reason

    Scenario: Return unknown on server, static HTML, SVG, or static native captures lacking rendered layout
      Given a server response, static HTML file, static SVG file, or static mobile source file
      When I evaluate line-length, heading-rhythm, straggler, or unbalanced-heading
      Then the rule returns status unknown and explains that rendered layout geometry is unavailable

    Scenario: Return unknown when live browser capture omits required line widths or last-word rectangles
      Given a live browser snapshot where line-box or last-word rectangle collection failed or was disabled
      When I evaluate straggler or line-length on that partial snapshot
      Then the rule returns status unknown naming the missing geometry evidence
```

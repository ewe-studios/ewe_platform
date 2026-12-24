# Feature: Spacing, padding, and viewport fit

## Context

**Declared spacing** records authored padding, margin, gap, and spacing utility values before browser layout runs.
**Glyph inset** measures the rendered distance between text glyphs and the inner side of a container border.
A **flush wrapper** is a container without direct text whose child text lands directly against a visible border, outline, or background.
A **viewport gutter** is the horizontal space between rendered body prose and the left or right viewport edge.
**First-viewport column overflow** compares sibling column heights in a multi-column opening section across the first fold.
**Pixels (px)** measure declared and rendered distances.
**HyperText Markup Language (HTML)** and **Cascading Style Sheets (CSS)** define web markup and styling.
An **`unknown` result** reports missing required surface evidence, and a **`not-applicable` result** reports that a rule has no meaning on the inspected surface.
See [Story 06](../STORY.md).

## Domain models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Spacing sample pool | Collects normalized 4 px rounded spacing values, dominant share, and distinct positive count for one source. | Source observer |
| Padding inset probe | Holds font size, declared side paddings, measured glyph insets, visible boundary flags, and child insulation gaps. | Surface observer |
| Body edge measurement | Records prose left and right rendered text spans, viewport width, truncation clamp, and active gutter floor. | Browser observer |
| Opening column set | Tracks multi-column container bounds, aligned sibling columns, visible content heights, and viewport height. | Browser observer |
| Rule outcome | Reports rule identity, severity (`warning` or `advisory`), status (`pass`, `fail`, `advisory`, `unknown`, `not-applicable`), and evidence. | Rule evaluator |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Conservation | Monotonous spacing reports when over 60 percent of at least 10 rounded spacing samples repeat one nonzero value with at most 3 distinct positive values. |
| L2 | Geometry | Cramped padding reports containers whose glyph inset falls below font-scaled floors or whose children sit flush against a visible boundary. |
| L3 | Bound | Body text viewport edge reports prose closer than 16 px to a viewport edge, or 12 px at widths up to 480 px, plus page-wide overflow. |
| L4 | Ordering | First viewport column overflow reports an opening column above 1.4 viewport heights beside an aligned sibling inside 1 viewport height. |
| L5 | Bound | Static or server reads without required layout metrics return not-applicable or unknown with an explicit reason. |

## Scenarios

```gherkin
Feature: Spacing, padding, and viewport fit

  Rule: Monotonous spacing reports when over 60 percent of at least 10 rounded spacing samples repeat one nonzero value with at most 3 distinct positive values

    Scenario: Flag dominant repeated nonzero spacing and pass varied or zero-reset stylesheets
      Given a static HTML or server stylesheet declares 10 spacing values that all round to 16 px
      And a second stylesheet uses 4 distinct positive rounded spacing values or repeats 0 px resets
      When I evaluate monotonous-spacing on both stylesheets
      Then the repeated 16 px stylesheet fails with a warning showing 100 percent dominance
      And the four-value stylesheet and the zero-reset stylesheet return clear pass results

    Scenario: Enforce the 10-sample floor and the 60 percent dominance boundary
      Given one stylesheet declares 9 samples of 16 px and another declares 10 samples with 6 matching 16 px
      And a third stylesheet declares 10 samples with 7 matching 16 px across 3 positive values
      When I evaluate monotonous-spacing across all three stylesheets
      Then the 9-sample and exact 60 percent stylesheets return clear pass results
      And the 70 percent stylesheet fails with a warning finding

  Rule: Cramped padding reports containers whose glyph inset falls below font-scaled floors or whose children sit flush against a visible boundary

    Scenario: Flag cramped measured insets, flush wrappers, and downgrade drawn mockups to advisory
      Given a browser box with 16 px text has 2 px declared padding and 3 px measured horizontal glyph inset
      And a static HTML or browser wrapper without direct text places child copy 0 px from a visible border
      And a third cramped box sits inside a drawn product mockup
      When I evaluate cramped-padding across all three boxes
      Then the measured box and the flush wrapper produce warning findings
      And the box inside the drawn mockup lowers its finding to advisory

    Scenario: Pass adequate insets, insulated children, and clipped overflowing children
      Given a 16 px text box maintains at least 4.8 px vertical inset and 8 px horizontal inset
      And a bordered wrapper insets its child by at least 4 px or clips a child extending past 1 px
      When I evaluate cramped-padding on both containers
      Then both containers return clear pass results

  Rule: Body text viewport edge reports prose closer than 16 px to a viewport edge, or 12 px at widths up to 480 px, plus page-wide overflow

    Scenario: Flag edge-touching prose and pass paragraphs keeping the width-based gutter floor
      Given a browser page at 1280 px width renders a paragraph at 0 px from the left edge
      And another paragraph at 1280 px width keeps 16 px padding on both edges
      When I evaluate body-text-viewport-edge on both paragraphs
      Then the flush paragraph fails with a warning naming left 0 px
      And the 16 px padded paragraph returns a clear pass result

    Scenario: Enforce the 480 px phone breakpoint and exemptions for navigation, running tracks, and truncation
      Given a 480 px viewport renders prose at 12 px from each edge and another at 11 px from an edge
      And a 481 px viewport renders prose at 15 px from an edge
      And an excluded navigation paragraph or truncated ellipsis line sits near the edge
      When I evaluate body-text-viewport-edge across all cases
      Then the 12 px phone prose and the exempted elements pass
      And the 11 px phone prose and the 15 px desktop prose fail with warning findings

  Rule: First viewport column overflow reports an opening column above 1.4 viewport heights beside an aligned sibling inside 1 viewport height

    Scenario: Flag an unbalanced opening row and pass balanced columns inside one viewport
      Given an opening multi-column section on an 800 px viewport has a 1520 px column beside a 480 px sibling
      And a second opening section keeps both aligned columns at or below 800 px
      When I evaluate first-viewport-column-overflow on both sections
      Then the unbalanced section fails with a warning comparing 190 percent and 60 percent heights
      And the balanced section returns a clear pass result

    Scenario: Enforce the 1.4 viewport height boundary and skip navigation or stacked columns
      Given one opening section has a tall column at exact 1.4 viewport heights beside a short sibling
      And another opening section places an oversized column beside a navigation rail or stacks both columns vertically
      When I evaluate first-viewport-column-overflow on both sections
      Then both sections return clear pass results

  Rule: Static or server reads without required layout metrics return not-applicable or unknown with an explicit reason

    Scenario: Return not-applicable when browser-only layout rules inspect static HTML or server reads
      Given a static HTML file or a server HTTP capture without rendered layout geometry
      When I evaluate body-text-viewport-edge and first-viewport-column-overflow on that capture
      And I evaluate cramped-padding on a server HTTP capture
      Then each result returns not-applicable explaining that rendered layout geometry is absent

    Scenario: Return unknown when an active browser capture omits required viewport dimensions
      Given a partial browser snapshot omits measured viewport width or column bounding rectangles
      When I evaluate body-text-viewport-edge and first-viewport-column-overflow on that partial snapshot
      Then each result returns unknown naming the missing viewport or column measurement
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Collect spacing samples | Behaviour | Source extraction scans CSS rules and class tokens. | Extracts valid pixel, rem, gap, and utility samples and rounds each to 4 px. |
| Probe padding insets | Behaviour | Browser or static inspection walks bounded boxes and wrappers. | Measures glyph insets, visible edges, and child insulation up to four shell levels. |
| Measure viewport edges | Behaviour | Browser inspection evaluates prose blocks and opening grid or flex rows. | Scores rendered text spans against width-dependent floors and compares sibling column heights. |

## Scope

This feature owns evaluation of `monotonous-spacing`, `cramped-padding`, `body-text-viewport-edge`, and `first-viewport-column-overflow`.
It relies on authored stylesheet tokens for spacing variety and live browser geometry for glyph insets, gutters, and column folds.
It excludes scroller edge clipping, text hit occlusion, and color contrast rules.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Zero spacing resets never trigger `monotonous-spacing`. |
| I2 | `cramped-padding` checks vertical glyph insets before horizontal glyph insets and downgrades drawn mockups to advisory. |
| I3 | `body-text-viewport-edge` uses 12 px at viewports up to 480 px and 16 px above 480 px. |
| I4 | `first-viewport-column-overflow` never flags stacked columns or navigation rails as mismatched siblings. |

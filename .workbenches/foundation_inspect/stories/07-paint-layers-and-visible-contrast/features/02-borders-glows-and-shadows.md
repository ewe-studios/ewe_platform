# Feature: Borders, glows, and shadows

## Context

A **side-tab accent** is a thick chromatic stripe on one side of a rounded container drawn via a border, pseudo-element, inset shadow, stripe child, or table row stripe.
A **border accent** is a dominant chromatic top or bottom border on a rounded box outside live status regions.
A **glowing shadow** is a chromatic blurred `box-shadow` or `text-shadow` drawn at zero offset on any ground or at nonzero offset on a dark ground.
A **hairline-and-shadow card row** repeats a thin border and wide diffuse shadow across at least three comparable sibling boxes.
A **hard offset shadow** is an unblurred visible `box-shadow` with non-negative spread and an offset of at least 4 px.
**Pixels (px)** measure widths, radii, blurs, and offsets.
**HyperText Markup Language (HTML)**, **Cascading Style Sheets (CSS)**, and **Scalable Vector Graphics (SVG)** name web source formats.
An **`unknown` result** reports missing layout or shadow context, and **`not-applicable`** reports web-only border rules on unsupported surfaces.
See [Story 07](../STORY.md).

## Domain models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Border box sample | Holds element tag, four border widths and colors, corner radii, leading radius, and status, tab, or badge flags. | Surface observer |
| Shadow layer list | Holds parsed shadow layers with offsets, blur, spread, alpha, effective opacity, and surface lift metrics. | Surface observer |
| Card row group | Tracks comparable sibling boxes sharing cell kind, resting visibility, and 25 percent size tolerance. | Surface observer |
| Rule outcome | Reports rule identity, severity (`warning` or `advisory`), status (`pass`, `fail`, `advisory`, `unknown`, `not-applicable`), and evidence. | Rule evaluator |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Geometry | Side tab reports dominant chromatic left or right borders on rounded-away boxes, plus pseudo, inset-shadow, stripe-child, and row stripes, honoring tab and status exemptions. |
| L2 | Geometry | Border accent on rounded reports dominant chromatic top or bottom borders at least 2 px wide on boxes with positive radius outside live regions. |
| L3 | Conservation | Dark glow reports chromatic blurred shadows at zero offset on any ground or nonzero offset on dark grounds within scale and lift gates. |
| L4 | Ordering | GPT thin border wide shadow advises when at least three comparable boxes in one row combine two hairline border sides with a 32 px outer halo shadow. |
| L5 | Bound | Hard offset shadow advises on valid box-shadow declarations containing a visible unblurred outer layer with non-negative spread and at least 4 px offset. |
| L6 | Bound | Missing surface evidence or inapplicable platforms return unknown or not-applicable with an explicit reason. |

## Scenarios

```gherkin
Feature: Borders, glows, and shadows

  Rule: Side tab reports dominant chromatic left or right borders on rounded-away boxes, plus pseudo, inset-shadow, stripe-child, and row stripes, honoring tab and status exemptions

    Scenario: Flag a rounded card with a colored left border and pass a square callout, tab, or live status region
      Given a rounded card sets a 4 px indigo left border with 12 px corner radius
      And a second card sets a 2 px indigo left border with 0 px corners or sits inside a tab or live status role
      When I evaluate side-tab on both cards
      Then the rounded 4 px side-tab card fails with a warning naming the border form and side
      And the square 2 px callout, tab element, and live status element return clear pass results

    Scenario: Detect pseudo-element, inset-shadow, and table row stripes while honoring 4 px far-corner and 30 chroma gates
      Given a stylesheet defines a 4 px chromatic pseudo-element stripe or a 3 px inset shadow stripe on a table row with status markup
      And another card sets a neutral gray left border with RGB spread below 30 or far corners below 4 px
      When I evaluate side-tab across both cases
      Then the pseudo-element and row stripes fail with warning findings
      And the neutral border and sub-4 px far-corner cards return clear pass results

  Rule: Border accent on rounded reports dominant chromatic top or bottom borders at least 2 px wide on boxes with positive radius outside live regions

    Scenario: Flag a colored top border on a rounded panel and pass a square panel or neutral divider
      Given a rounded panel sets a 3 px coral top border with 4 px border radius
      And a second panel sets the same 3 px top border with 0 px border radius or a neutral gray border
      When I evaluate border-accent-on-rounded on both panels
      Then the rounded panel fails with a warning naming top side and radius
      And the square panel and neutral divider return clear pass results

    Scenario: Honor the 2 px width floor, dominance ratio, circular exemption, and live-region status exemption
      Given a rounded alert status box sets a 3 px colored top border inside an assertive live region
      And a circular box sets a dominant colored top border
      When I evaluate border-accent-on-rounded on both elements
      Then both the live-region box and circular box return clear pass results

  Rule: Dark glow reports chromatic blurred shadows at zero offset on any ground or nonzero offset on dark grounds within scale and lift gates

    Scenario: Flag zero-offset chromatic glows and dark-ground offset glows while passing light-ground offset shadows
      Given a button casts a 0 px offset 20 px blur violet box-shadow on any background
      And a second button casts a 4 px offset 20 px blur cyan box-shadow on a dark background below 0.1 luminance
      And a third button casts the same offset cyan shadow on a white background or casts a neutral black elevation shadow
      When I evaluate dark-glow across all three buttons
      Then the zero-offset glow and dark-ground offset glow fail with warning findings
      And the light-ground offset shadow and neutral shadow return clear pass results

    Scenario: Enforce the 4 px blur, 3.0 perceptibility, 2.0 area ratio, and 20.0 surface lift gates
      Given a dark-ground button casts a chromatic shadow with blur at 4 px or lit ring area exceeding twice the button area
      And a shade shadow darker than a saturated background contributes zero surface lift
      When I evaluate dark-glow across both buttons
      Then both buttons return clear pass results

  Rule: GPT thin border wide shadow advises when at least three comparable boxes in one row combine two hairline border sides with a 32 px outer halo shadow

    Scenario: Advise on three comparable row cards and pass fewer than three cards or standalone dropdowns
      Given a row contains three 280 by 180 px cards each combining 1 px hairline borders with a 40 px blur outer shadow
      And a second layout shows only one dropdown or two cards with the identical border and shadow styles
      When I evaluate gpt-thin-border-wide-shadow on both layouts
      Then the three-card row returns an advisory finding naming border width, blur, and row size 3
      And the single dropdown and two-card pair return clear pass results

    Scenario: Enforce the 1.5 px hairline ceiling, 32 px adjusted halo blur floor, and 25 percent size tolerance
      Given three row cards pair a 2 px border or a 31 px shadow blur, or differ by 30 percent in card width
      And another three-card row has a negative shadow spread pulling adjusted halo blur below 32 px
      When I evaluate gpt-thin-border-wide-shadow on both rows
      Then both rows return clear pass results

  Rule: Hard offset shadow advises on valid box-shadow declarations containing a visible unblurred outer layer with non-negative spread and at least 4 px offset

    Scenario: Advise on a 4 px unblurred offset shadow and pass blurred shadows or offsets below 4 px
      Given an element casts a visible 4 px by 4 px outer box-shadow with 0 px blur and non-negative spread
      And a second element casts a 3 px by 3 px unblurred offset shadow or a 12 px blurred elevation shadow
      When I evaluate hard-offset-shadow on both elements
      Then the 4 px hard offset shadow returns an advisory finding
      And the 3 px offset and blurred shadows return clear pass results

    Scenario: Reject malformed shadow declarations safely and honor inset, opacity, and ignore waivers
      Given an element declares a box-shadow list containing one malformed layer alongside a 6 px hard offset layer
      And a second element declares an inset hard shadow or sits at effective alpha 0.1 or carries a rule waiver
      When I evaluate hard-offset-shadow on both elements
      Then both elements return clear pass results without failing

  Rule: Missing surface evidence or inapplicable platforms return unknown or not-applicable with an explicit reason

    Scenario: Return unknown on server reads lacking computed card rows or shadow layers and not-applicable on native or SVG filters
      Given a server HTTP capture lacks layout row sizes and computed shadow opacity
      And an SVG element applies a filter drop shadow while a native screen lacks CSS rounded border tabs
      When I evaluate gpt-thin-border-wide-shadow and hard-offset-shadow on the server capture
      And I evaluate dark-glow on the SVG filter and side-tab on the native source
      Then the server reads return unknown naming the missing layout or opacity evidence
      And the SVG filter and native checks return not-applicable with clear reasons
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Extract border profiles | Behaviour | Browser or static inspection reads box borders, corner radii, and contexts. | Classifies dominant colored sides, far corners, status regions, and tab roles. |
| Parse shadow stacks | Behaviour | Browser or static inspection evaluates `box-shadow` and `text-shadow` layers. | Extracts offsets, blur, spread, alpha, scale area, and surface lift metrics. |
| Walk sibling card rows | Behaviour | Browser or static inspection visits boxes pairing hairlines with wide halos. | Counts comparable row mates within 25 percent size tolerance up to two wrapper levels. |

## Scope

This feature owns evaluation of `side-tab`, `border-accent-on-rounded`, `dark-glow`, `gpt-thin-border-wide-shadow`, and `hard-offset-shadow`.
It consumes border widths, border colors, corner radii, shadow layers, surface colors, and sibling row geometry.
It excludes background gradients, radial spotlights, clip paths, and raster layers.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Elements inside live-region status roles never trigger `side-tab` or `border-accent-on-rounded`. |
| I2 | Nonzero offset shadows on light backgrounds never trigger `dark-glow`. |
| I3 | `gpt-thin-border-wide-shadow` requires at least three comparable boxes in one row and reports advisory only. |
| I4 | `hard-offset-shadow` never emits a finding when any layer in the `box-shadow` declaration fails to parse. |

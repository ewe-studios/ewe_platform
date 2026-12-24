# Feature: Overflow, clipping, and hit occlusion

## Context

A **horizontal scroller** is a scrollable container whose horizontal overflow allows scrolling while resting near zero offset.
**Hit occlusion** occurs when a front layer hides rendered text behind an opaque box, overhanging card, leaking inline fill, or overlapping text run.
**Harmful text overflow** occurs when text spills at least 16 px past its container and hits a clip, another box, or the viewport edge.
A **clipped popover layer** is an absolutely or fixed positioned menu, dialog, listbox, or tooltip trapped by an overflow-hidden or overflow-clipped ancestor.
**Drawn product mockups** identify embedded UI previews whose covered text lowers occlusion findings to advisory.
**Pixels (px)** measure rendered boxes, gaps, and spill distances.
**HyperText Markup Language (HTML)** and **Scalable Vector Graphics (SVG)** name web source formats.
An **`unknown` result** reports missing required browser evidence, and a **`not-applicable` result** reports that a rule has no meaning on the inspected surface.
See [Story 06](../STORY.md).

## Domain models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Scroller card row | Records horizontal scroller clip edges, rest scroll offset, page gutters, and card row gaps. | Browser observer |
| Occlusion probe sample | Records text run bounds, line rectangles, sampled hit-test stacks, occluder styles, and mockup containment. | Browser observer |
| Text spill measurement | Records content width, scroll width, painted box spill, font-size tolerance, and harm targets. | Browser observer |
| Clipped popover trap | Records clipping ancestor axes, positioned child popover role, escape pixels or insets, and deferral checks. | Surface observer |
| Rule outcome | Reports rule identity, severity (`warning` or `advisory`), status (`pass`, `fail`, `advisory`, `unknown`, `not-applicable`), and evidence. | Rule evaluator |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Geometry | Edge flush cards reports horizontal scrollers at rest when a card row touches one clip edge with under 8 px while keeping at least 6 px opposite gutter. |
| L2 | Ordering | Text occlusion reports painted text runs hidden by opaque boxes, overlapping text, headline card overhangs, or leaking inline fills, downgrading mockups to advisory. |
| L3 | Bound | Text overflow reports horizontal text spills of at least 16 px that meet a clip, another box, or the viewport edge within one quarter em. |
| L4 | Containment | Clipped overflow container advises when a non-scrolling clipping ancestor traps an escaping positioned popover layer. |
| L5 | Bound | Surfaces lacking required hit-test or layout geometry return unknown or not-applicable with an explicit reason. |

## Scenarios

```gherkin
Feature: Overflow, clipping, and hit occlusion

  Rule: Edge flush cards reports horizontal scrollers at rest when a card row touches one clip edge with under 8 px while keeping at least 6 px opposite gutter

    Scenario: Flag a flush card row at rest and pass a padded or already scrolled track
      Given a browser horizontal scroller at rest with 0 px scroll offset holds two 200 px cards with 6 px left gutter and 0 px right gap
      And a second scroller keeps 16 px padding on both sides or has already scrolled past 4 px
      When I evaluate edge-flush-cards on both scrollers
      Then the flush scroller fails with a warning naming the right edge and 0 px gap
      And the balanced or scrolled scroller returns a clear pass result

    Scenario: Enforce the 8 px flush threshold, table exclusion, and page-gutter exclusion
      Given a card inside a resting scroller keeps an exact 8 px gap on both sides
      And a second scroller contains table-cell elements or sits inside a 12 to 48 px page gutter
      When I evaluate edge-flush-cards across both cases
      Then both cases return clear pass results

  Rule: Text occlusion reports painted text runs hidden by opaque boxes, overlapping text, headline card overhangs, or leaking inline fills, downgrading mockups to advisory

    Scenario: Flag opaque box occlusion, layered text overlap, headline overhang, and inline fill leak
      Given a painted text run has 30 percent of its line-rect probes hit an opaque box above it
      And a second run has 45 percent hit layered overlapping text outside its own SVG
      And a third 40 px headline overhangs an opaque card or an inline fill leaks past its line boxes
      When I evaluate text-occlusion across all four shapes
      Then each shape produces a warning finding with measured coverage or overhang

    Scenario: Enforce opacity, blur, mockup advisory, and curtain-layer exemptions
      Given a covered text run sits inside a drawn product mockup
      And a second text run has opacity at 0.02 or blur at 4 px or sits inside a scrolled-off bottom curtain footer
      When I evaluate text-occlusion on both text runs
      Then the covered mockup text returns an advisory result
      And the invisible, blurred, and curtain-buried text runs pass without findings

  Rule: Text overflow reports horizontal text spills of at least 16 px that meet a clip, another box, or the viewport edge within one quarter em

    Scenario: Flag harmful clipped or colliding text overflow and pass free-space spills or intentional ellipsis
      Given a 92 px clipping box holds nowrap 36 px text with 116 px scroll width
      And a second 160 px clipping box uses text-overflow ellipsis or spills 16 px into empty space
      When I evaluate text-overflow on both boxes
      Then the clipped 24 px spill fails with a warning naming the spill distance
      And the intentional ellipsis box and free-space spill return clear pass results

    Scenario: Enforce the 16 px minimum spill and code-block clip exception
      Given an element spills 15 px into a clipping ancestor and another spills 16 px into a neighboring box
      And a code block inside a clipping container does not reach a neighbor or viewport edge
      When I evaluate text-overflow across all three elements
      Then the 15 px spill and the clipped code block return clear pass results
      And the 16 px colliding spill fails with a warning

  Rule: Clipped overflow container advises when a non-scrolling clipping ancestor traps an escaping positioned popover layer

    Scenario: Advise on a trapped popover menu and pass scrolling containers, intentional viewports, and decorative overlays
      Given a browser or static HTML box with hidden overflow wraps an absolutely positioned menu escaping by 8 px
      And a second clipping box has an auto scroll axis, carries a carousel class, or wraps a decorative image badge
      When I evaluate clipped-overflow-container on both boxes
      Then the trapped menu container reports an advisory finding
      And the scrolling container, carousel viewport, and decorative child return clear pass results

    Scenario: Enforce the 2 px browser escape threshold and nearer-clip deferral
      Given an outer clipping box wraps an inner clipping box that traps a positioned tooltip escaping by 3 px
      And another positioned menu stays within 2 px of its clipping box edge
      When I evaluate clipped-overflow-container on both structures
      Then only the nearer clipping box reports the 3 px escaped tooltip as advisory
      And the 2 px non-escaping menu returns a clear pass result

  Rule: Surfaces lacking required hit-test or layout geometry return unknown or not-applicable with an explicit reason

    Scenario: Return not-applicable or unknown when browser geometry and hit tests are unavailable
      Given a static HTML file without layout and a server HTTP capture without browser hit testing
      When I evaluate edge-flush-cards, text-occlusion, and text-overflow on both surfaces
      And I evaluate clipped-overflow-container on the server HTTP capture
      Then the browser-only layout rules return not-applicable on static HTML and unknown or not-applicable on server captures
      And clipped-overflow-container returns unknown on the server HTTP capture with a clear missing-context reason
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Inspect resting scrollers | Behaviour | Browser inspection visits horizontal overflow containers. | Measures rest scroll position, card row bounds, and clip-edge gaps. |
| Sample text hit stacks | Behaviour | Browser inspection queries live hit tests across painted text runs. | Computes occluded probe ratios, headline card overlaps, and inline fill overhangs. |
| Measure spill and popover clips | Behaviour | Browser or static inspection checks overflow boxes and positioned descendants. | Computes harmful 16 px spills and detects trapped popover layers outside intentional viewports. |

## Scope

This feature owns evaluation of `edge-flush-cards`, `text-occlusion`, `text-overflow`, and `clipped-overflow-container`.
It consumes live hit-test stacks, clipping ancestors, scroll extents, and positioned popover declarations.
It excludes card composition patterns, declared spacing variety, and color-contrast calculations.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | `edge-flush-cards` never flags a scroller scrolled beyond 4 px or a row of table cells. |
| I2 | `text-occlusion` ignores text at opacity 0.02 or below, blur 4 px or more, or inside the same vector drawing. |
| I3 | `text-overflow` never flags free-space spills or intentional ellipsis truncation. |
| I4 | `clipped-overflow-container` defers to the nearer clipping container and emits advisory findings only. |

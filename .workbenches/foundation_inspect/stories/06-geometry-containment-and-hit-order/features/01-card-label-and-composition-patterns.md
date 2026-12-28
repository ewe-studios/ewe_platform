# Feature: Card, label, and composition patterns

## Context

A **card-like box** is a visible container with a shadow or rounded corners that also draws at least three edges or a distinct background fill.
A **drawn product mockup** is an embedded interface preview identified by structure such as a three-dot title bar, preview caption, tilted frame, or phone clock frame.
An **icon tile** is a square-ish painted box holding an icon directly before a heading.
An **eyebrow chip** is a small stylized label directly above a display-size primary heading.
A **kicker** is a small tracked uppercase or small-caps label directly above a level-one through level-four heading.
A **numbered section label** is a small styled numeric index placed directly before a level-two through level-four heading.
**Pixels (px)** measure rendered and declared lengths.
**HyperText Markup Language (HTML)** and **Cascading Style Sheets (CSS)** define web markup and styling.
An **`unknown` result** reports missing required surface evidence, and a **`not-applicable` result** reports that a rule has no meaning on the inspected surface.
See [Story 06](../STORY.md).

## Domain models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Composition candidate | Captures target element identity, tag, text length, box bounds, style metrics, and ancestor or sibling relations. | Surface observer |
| Card surface context | Records the resolved opaque surface color beneath a box, text readability sanity status, and mockup containment flag. | Surface observer |
| Label typography probe | Holds resolved label tag, text, font size, letter spacing, weight, font family, case transform, accent status, and dash pseudo flag. | Surface observer |
| Page label tally | Aggregates qualifying numeric section labels and distinct index counts across one inspected page. | Rule evaluator |
| Rule outcome | Reports rule identity, severity (`warning` or `advisory`), status (`pass`, `fail`, `advisory`, `unknown`, `not-applicable`), and measurements. | Rule evaluator |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Containment | Nested cards reports card-like boxes inside non-frame card-like ancestors and downgrades drawn mockups to advisory. |
| L2 | Geometry | Icon tile stack reports 32 to 128 px non-circular painted icon tiles positioned directly above headings. |
| L3 | Ordering | Hero eyebrow chip reports small tracked-caps, accent-bold, or dash-prefixed labels directly above display primary headings. |
| L4 | Exclusion | Kicker above heading reports tracked uppercase or small-caps labels above level-one to level-four headings outside skipped contexts and hero handoffs. |
| L5 | Conservation | Numbered section labels advises only when at least two qualifying numeric labels carry at least two distinct indexes on a page. |
| L6 | Bound | Missing surface evidence or inapplicable platforms return unknown or not-applicable with an explicit reason. |

## Scenarios

```gherkin
Feature: Card, label, and composition patterns

  Rule: Nested cards reports card-like boxes inside non-frame card-like ancestors and downgrades drawn mockups to advisory

    Scenario: Report a nested card inside an outer card and pass a card directly inside a page frame
      Given a live browser or static HTML page contains an outer card holding an inner bordered card at least 50 by 30 px with 10 characters
      And another page places a single card directly inside the page frame
      When I evaluate nested-cards on both captures
      Then the nested card produces a warning finding naming the inner card
      And the single card inside the page frame returns a clear pass result

    Scenario: Respect edge-difference boundaries and mockup advisory downgrade
      Given a rounded inner box paints only a background fill without a border or shadow
      And a second card nests inside a container with a three-dot window title bar mockup
      When I evaluate nested-cards on both captures
      Then the borderless and shadowless inner fill passes as a clear result
      And the card inside the drawn mockup lowers its finding severity to advisory

  Rule: Icon tile stack reports 32 to 128 px non-circular painted icon tiles positioned directly above headings

    Scenario: Flag an 80 by 80 px rounded icon tile above a heading and pass a circular avatar
      Given a page places an 80 by 80 px rounded painted tile holding an icon directly above a level-three heading
      And a second heading follows a 64 by 64 px circular painted box with a 50 percent radius
      When I evaluate icon-tile-stack on both headings
      Then the 80 by 80 px rounded tile produces a warning finding with tile dimensions and heading text
      And the circular avatar passes without a finding

    Scenario: Enforce the 32 to 128 px size, 0.7 to 1.4 aspect ratio, and vertical proximity boundaries
      Given a tile directly above a heading measures 31 by 31 px, and another measures 32 by 32 px
      And a third 64 by 64 px tile sits more than 4 px below the heading top edge in a browser view
      When I evaluate icon-tile-stack across all three pairs
      Then the 31 px tile and the lower non-above tile pass
      And the 32 px painted icon tile produces a warning finding

  Rule: Hero eyebrow chip reports small tracked-caps, accent-bold, or dash-prefixed labels directly above display primary headings

    Scenario: Flag tracked-caps, accent-bold, and dash-prefixed chips above a display primary heading
      Given a primary heading at 48 px or larger follows a 12 px uppercase label with 1.8 px letter spacing
      And a second primary heading at 48 px follows a 14 px bold accent label or a label with an accent dash pseudo-element
      When I evaluate hero-eyebrow-chip on both heroes
      Then both heroes produce warning findings in tracked-caps, accent-bold, dash-prefix priority order

    Scenario: Pass untracked labels, dated meta lines, and primary headings below 48 px
      Given an uppercase label above a 48 px primary heading has normal letter spacing under 1.6 px and under 0.08 em
      And a second uppercase tracked label holds a year between 1900 and 2099 under the fixed floor
      And a third tracked label sits above a 47 px primary heading
      When I evaluate hero-eyebrow-chip on all three pairs
      Then all three pairs return clear pass results

  Rule: Kicker above heading reports tracked uppercase or small-caps labels above level-one to level-four headings outside skipped contexts and hero handoffs

    Scenario: Flag a tracked uppercase kicker above a section heading and pass an untracked or oversized label
      Given a level-two heading at 28 px follows a 12 px uppercase paragraph with 0.08 em letter spacing
      And a second 28 px heading follows a 16 px label above the 14 px ceiling
      When I evaluate kicker-above-heading on both pairs
      Then the 12 px tracked kicker produces a warning finding
      And the 16 px label returns a clear pass result

    Scenario: Honor card-context exclusions, skipped containers, and handoffs to hero-eyebrow-chip
      Given a tracked uppercase label sits inside a navigation container or inside a short card beside its title
      And another tracked uppercase label sits directly above a 64 px primary heading qualifying for hero-eyebrow-chip
      When I evaluate kicker-above-heading on both structures
      Then kicker-above-heading passes the skipped container, the card metadata, and the handed-off hero label

  Rule: Numbered section labels advises only when at least two qualifying numeric labels carry at least two distinct indexes on a page

    Scenario: Advise on two distinct tiny numbered labels and pass a single label or duplicate index
      Given a page places monospace 11 px bold labels "01" and "02" directly before two 28 px level-two headings
      And a second page contains only one "01" label or repeats "01" twice
      When I evaluate numbered-section-labels on both pages
      Then the first page returns an advisory status listing both candidates and distinct indexes
      And the second page returns a clear pass result

    Scenario: Enforce the label ceiling, 1.3 heading ratio, index cap of 40, and ranked-list drop
      Given a page pairs labels "01" and "41" above headings, where one label exceeds the 40 index cap
      And another browser page lists "#1 Connect" and "#2 Connect" with identical trailing words
      When I evaluate numbered-section-labels on both pages
      Then index 41 and the uniform hash-ranked list are dropped without producing an advisory

  Rule: Missing surface evidence or inapplicable platforms return unknown or not-applicable with an explicit reason

    Scenario: Return unknown on server reads lacking layout and return not-applicable on native sources
      Given a server HTTP response capture lacks element layout bounds and computed sibling positions
      And a native mobile view tree lacks web document heading tags and card ancestry rules
      When I evaluate nested-cards and icon-tile-stack on the server capture
      And I evaluate all five composition rules on the native mobile source
      Then the server capture returns unknown stating that layout and computed boxes are missing
      And the native mobile source returns not-applicable stating that the composition rules are web-only
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Collect composition boxes | Behaviour | An inspection runs on a browser document or static HTML file. | Records card styles, parent chains, sibling bounds, and label typography. |
| Classify mockup context | Entity | A nested card candidate has a card-like ancestor. | Checks drawn-mockup structure and sets severity to advisory when matched. |
| Evaluate pattern gates | Behaviour | Rule evaluation checks the five composition rules. | Applies thresholds, exclusions, hero handoffs, and page-level distinct index counts. |

## Scope

This feature owns evaluation of `nested-cards`, `icon-tile-stack`, `hero-eyebrow-chip`, `kicker-above-heading`, and `numbered-section-labels`.
It consumes computed browser measurements or parsed HTML styles and structural ancestry.
It excludes spacing rhythm checks, viewport overflow checks, and color-contrast math.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | A borderless, shadowless fill box never counts as an inner nested card. |
| I2 | A display primary heading label handled by `hero-eyebrow-chip` never double-reports under `kicker-above-heading`. |
| I3 | `numbered-section-labels` never reports on fewer than two candidates or fewer than two distinct indexes. |
| I4 | Missing server layout or native surfaces always report `unknown` or `not-applicable` with a reason. |

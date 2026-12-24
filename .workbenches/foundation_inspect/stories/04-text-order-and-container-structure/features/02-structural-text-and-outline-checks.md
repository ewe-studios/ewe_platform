# Feature: Structural text and outline checks

## Context

A **card-like container** is a visible block element with a shadow or three-sided border paired with a rounded corner or opaque background.
A **structural signature** is the normalized sequence of tag and sorted class names from a card container down to a descendant element.
**Repeated container text** (`repeated-container-text`) warns when identical short text appears in at least three distinct structural spots inside one container.
**Skipped heading** (`skipped-heading`) warns when a heading level jumps upward by more than one step outside an exempt footer transition.
**Footer identity** identifies the nearest enclosing footer element (`footer`, `contentinfo` landmark, or `#footer`).
**HyperText Markup Language (HTML)** and **Scalable Vector Graphics (SVG)** are static source surfaces.
**Unicode Transformation Format, 16-bit (UTF-16)** units measure descendant and heading text lengths.
See [Story 04](../STORY.md) and [Data models](../plans/data-models/02-structural-text-and-outline-checks.md).

## Domain models

| Model | Purpose | Controlled by |
| --- | --- | --- |
| Container tree snapshot | Holds candidate card containers, skip-region flags, visibility flags, and descendant capture status. | Surface extractor |
| Descendant text spot | Holds cleaned direct text (4 to 48 UTF-16 units), alphabetic flag, and normalized structural signature inside one container. | Surface extractor |
| Heading outline entry | Holds heading level (1 to 6), trimmed text up to 60 UTF-16 units, source location, paint visibility, and footer identity. | Surface extractor |
| Structural rule outcome | Reports rule identifier, severity (`warning`), status (`pass`, `fail`, `unknown`, `not-applicable`), measurements, and reason. | Structural evaluator |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Repeated container text inspects only visible card-like containers outside skip regions and under the 250-descendant cap. |
| L2 | Conservation | Repeated container text flags when identical 4-to-48-unit alphabetic text repeats across at least three occurrences and three distinct structural signatures. |
| L3 | Ordering | Skipped heading completes authored source heading capture with footer identity and flags upward jumps greater than one outside footer entry transitions. |
| L4 | Atomicity | Surfaces without HTML card structure or numbered heading levels return `not-applicable`, and truncated tree captures return `unknown`. |

## Scenarios

```gherkin
Feature: Structural text and outline checks

  Rule: Repeated container text inspects only visible card-like containers outside skip regions and under the 250-descendant cap

    Scenario: Ignore unstyled boxes, navigation regions, inner owned cards, and over-sized containers
      Given an HTML page with a plain unstyled box, a navigation menu, a nested card inside a card, and a card holding 251 descendants
      When I collect candidate containers and descendants for repeated-container-text
      Then the collector skips the plain box, navigation region, and 251-descendant container
      And descendants inside the inner card belong only to that inner card

    Scenario: Ignore hidden slides and unpainted text on the browser surface
      Given a live browser carousel card where parked slides repeat "Buy now" while only one slide paints on screen
      When I evaluate repeated-container-text on the browser capture
      Then unpainted slides are excluded and the card returns status pass

  Rule: Repeated container text flags when identical 4-to-48-unit alphabetic text repeats across at least three occurrences and three distinct structural signatures

    Scenario: Pass three identical strings that share fewer than three distinct structural signatures
      Given a visible card-like container where "Learn more" appears three times across only two distinct class paths
      When I evaluate repeated-container-text
      Then the rule returns status pass with zero findings

    Scenario: Flag three identical strings across three distinct structural signatures
      Given a visible card-like container where "Learn more" appears in header, body, and footer slots with three distinct signatures
      When I evaluate repeated-container-text
      Then the rule returns status fail with severity warning and one finding for that text group
      And generated identifier tokens in class names are stripped before comparing signatures

  Rule: Skipped heading completes authored source heading capture with footer identity and flags upward jumps greater than one outside footer entry transitions

    Scenario: Capture source headings with offsets and flag non-footer upward jumps while allowing downward jumps
      Given a static HTML file with h1 followed by h3 in main content and then h3 followed by h2
      When I capture source headings and evaluate skipped-heading with replay parity
      Then the capture records exact source offsets and nearest footer identity for every heading
      And the upward jump from h1 to h3 fails with warning severity while the downward jump to h2 passes

    Scenario: Allow one entry skip into a footer while flagging a second skip inside that footer
      Given an HTML page where main content ends at h1 and a footer opens with h3 followed by h5
      When I evaluate skipped-heading on both static source and browser captures
      Then the entry skip from h1 to h3 inside the footer passes under the footer exemption
      And the subsequent jump from h3 to h5 inside the same footer fails with warning severity

  Rule: Surfaces without HTML card structure or numbered heading levels return not-applicable, and truncated tree captures return unknown

    Scenario: Return not-applicable on SVG or native surfaces lacking numbered headings or HTML card containers
      Given a static SVG file or native mobile screen without numbered HTML heading levels or HTML card containers
      When I evaluate skipped-heading or repeated-container-text
      Then the rule returns status not-applicable with a clear surface reason

    Scenario: Return unknown when element capture exceeds configured document caps
      Given an HTML document capture truncated by the configured element or byte limit before tree extraction finishes
      When I evaluate repeated-container-text or skipped-heading
      Then the rule returns status unknown and names the limit that stopped capture
```

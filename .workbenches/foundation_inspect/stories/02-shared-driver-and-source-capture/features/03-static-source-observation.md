# Feature: Static source observation

## Context

A **source surface** is a static HyperText Markup Language (HTML) or Scalable Vector Graphics (SVG) file read directly without a running browser.
**Source location** identifies where an element or phrase appears in the source file.
**Footer identity** records the nearest enclosing authored footer container (`footer`, `contentinfo` landmark, or `#footer`).
**Skipped heading** (`skipped-heading`) detects when a document heading level jumps upward by more than one step outside an exempt footer transition.
**Em-dash overuse** (`em-dash-overuse`) advises when prose saturates with at least eight em dashes at no more than 500 text units per dash.
An **`unknown` result** reports that required source evidence is missing or incomplete and gives the reason.
A **`not-applicable` result** reports that a rule has no meaning on the inspected source surface and gives the reason.
See [Story 02](../STORY.md).

## Domain models

- **Source snapshot**: Identified by `snapshot_id`. Stores surface (`html` or `svg`), file path, and configured observation limits. Immutable once parsed without a browser.
- **Heading entry**: Keyed by `(snapshot_id, document_order_index)`. Stores heading level (1 to 6), trimmed text, source location, and nearest authored footer identity. Immutable child of a source snapshot.
- **Copy measurement**: Keyed 1-to-1 to a source snapshot (`snapshot_id`). Records normalized text, decoded em-dash count, Chinese double-dash count, separator count, and scan completeness. Immutable after capture.
- **Rule outcome**: Identified by `(snapshot_id, rule_id, settings_digest)`. Reports status (`pass`, `fail`, `advisory`, `unknown`, or `not-applicable`), severity, measurements, and reason. Produced identically on replay.

See [Data models for static source observation](../plans/data-models/03-static-source-observation.md).

## Scenarios

```gherkin
Feature: Static source observation

  Rule: Static observation reads HTML and SVG source files without a running browser

    Scenario: Inspect static HTML and SVG files without browser execution
      Given a static HTML source file and a static SVG source file exist on disk
      When I observe both static source files with explicit settings
      Then the observer produces snapshots tagged with each file's source surface and target path
      And no browser process starts during observation

  Rule: Static observation preserves source locations and authored footer identity

    Scenario: Record ordered headings with source locations and footer ancestry
      Given a static HTML document contains headings inside main content and inside a footer container
      When I observe the HTML source file
      Then the snapshot preserves heading levels in document order with their source locations
      And each heading inside a footer keeps its nearest authored footer identity

  Rule: Skipped-heading evaluates static headings and respects the footer transition rule

    Scenario: Flag an upward heading jump outside a footer and allow downward jumps
      Given a static HTML source snapshot records a level-one heading followed by a level-three heading in main content
      And a second document moves from level three back down to level two
      When I evaluate skipped-heading on both snapshots
      Then the upward jump from level one to level three fails with both heading levels and locations
      And the downward jump from level three to level two passes

    Scenario: Allow one entry skip into a footer while flagging later skips inside that footer
      Given a static HTML source snapshot enters a footer container with a skipped heading level
      And a second snapshot skips another level after entering the same footer
      When I evaluate skipped-heading on both snapshots
      Then the single skip entering the footer passes under the footer exemption
      And the subsequent skip inside the same footer produces a warning finding

  Rule: Em-dash overuse decodes entities, handles hyphen rules, and applies separator settings

    Scenario: Count em-dash entities and hyphen patterns while ignoring non-dash rules
      Given a static HTML or SVG source file uses named and numeric em-dash entities and hyphen pairs
      And the file also contains longer horizontal hyphen rules and non-prose tag markup
      When I observe and evaluate em-dash-overuse with explicit threshold settings
      Then the observer strips script, style, and tag markup and decodes em-dash entities
      And the evaluator counts valid em-dash forms, ignores longer hyphen rules, and scores against the configured floor and density

    Scenario: Subtract qualifying list-separator dashes when complete separator evidence exists
      Given a static HTML source file contains a list with qualifying short-term separator dashes
      And the prose count only exceeds the threshold if those separator dashes count as prose
      When I observe and evaluate em-dash-overuse with complete separator collection
      Then the observer records the qualifying list-separator count separately from prose dashes
      And the evaluator subtracts those separators and passes the document

    Scenario: Replay saved source snapshot with original settings
      Given a saved snapshot from a failing static HTML source observation
      When I replay that snapshot with its original explicit settings
      Then replay reproduces the exact original finding, target, and measurement counts

  Rule: Missing facts or inapplicable surfaces return unknown or not-applicable with a reason

    Scenario: Report unknown when separator scan limits leave evidence incomplete
      Given a static source observation hits a configured separator scan limit
      When I evaluate em-dash-overuse on that partial snapshot
      Then the result status is unknown rather than pass or fail
      And the result explains which scan limit stopped collection

    Scenario: Report not-applicable when a rule does not apply to the source surface
      Given a static SVG source file snapshot or a native source file without numbered heading levels
      When I evaluate skipped-heading on that snapshot
      Then the result status is not-applicable
      And the result explains that the source surface lacks numbered heading levels
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Observe static source | Behaviour | A caller submits an HTML or SVG source file with explicit observation settings. | Parses markup without a browser and saves an immutable snapshot with locations and limits. |
| Evaluate source rules | Behaviour | A caller evaluates `skipped-heading` or `em-dash-overuse` on a source snapshot. | Returns `pass`, `fail`, `advisory`, `unknown`, or `not-applicable` with supporting facts and reasons. |
| Replay source snapshot | Behaviour | A caller replays a saved source snapshot with explicit rule settings. | Reproduces the identical finding and measurements without re-reading the file. |

## Scope

This feature owns static source parsing, location capture, footer ancestry capture, entity decoding, and separator accounting.
It also owns deterministic evaluation of `skipped-heading` and `em-dash-overuse` on static HTML and SVG files.
It relies on explicit configuration limits for text length and separator scanning, and stores snapshots for replay.
It excludes live browser execution, computed pixel styles, and desktop or mobile window capture.

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Source snapshot | Immutable record holding source surface (`html` or `svg`), target path, extracted facts, and active limits. | Static observer |
| Heading entry | Holds heading level (1 to 6), trimmed text, source location, and nearest footer identity if present. | Static observer |
| Copy measurement | Holds normalized body text, decoded em-dash count, Chinese double-dash count, separator count, and scan completeness flag. | Static observer |
| Rule outcome | Reports rule identity, severity, status (`pass`, `fail`, `advisory`, `unknown`, `not-applicable`), measurements, and reason. | Rule evaluator |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Static observation reads HTML and SVG source files without a running browser. |
| L2 | Linkage | Static observation preserves source locations and authored footer identity. |
| L3 | Ordering | Skipped-heading evaluates static headings and respects the footer transition rule. |
| L4 | Conservation | Em-dash overuse decodes entities, handles hyphen rules, and applies separator settings. |
| L5 | Atomicity | Missing facts or inapplicable surfaces return unknown or not-applicable with a reason. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Static observation never launches a browser process or executes page scripts. |
| I2 | Incomplete separator evidence never produces a silent pass; it returns `unknown` with a reason. |
| I3 | Inapplicable rules return `not-applicable` with a reason rather than failing or passing falsely. |
| I4 | Replaying an immutable source snapshot with identical settings always returns the same outcome. |

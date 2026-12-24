# Feature: Prose and copy pattern checks

## Context

**Body copy** is the visible page text after removing script blocks, style blocks, and markup tags.
A **marketing buzzword** (`marketing-buzzword`) is any phrase from a closed 29-item list matched without case sensitivity.
An **aphoristic cadence** (`aphoristic-cadence`) is a repeated contrast or short-rebuttal sentence pair across a page.
A **theater slop phrase** (`theater-slop-phrase`) pairs one of 27 closed head words directly before the word `theater`.
**Em-dash overuse** (`em-dash-overuse`) advises when prose saturates with at least eight em dashes at no more than 500 text units per dash.
A **list-separator dash** separates a short leading term from its description inside a list item.
**Unicode Transformation Format, 16-bit (UTF-16)** units measure string length for snippet slicing and density gates.
**HyperText Markup Language (HTML)**, **Scalable Vector Graphics (SVG)**, **WebAssembly (Wasm)**, and server responses are the supported surfaces.
See [Story 04](../STORY.md) and [Data models](../plans/data-models/01-prose-and-copy-pattern-checks.md).

## Domain models

| Model | Purpose | Controlled by |
| --- | --- | --- |
| Prose copy capture | Holds extracted plain body text, character length in UTF-16 units, source surface, and capture completeness status. | Surface extractor |
| Buzzword scan ledger | Holds the total count of matched closed-list phrases and the trimmed 12-unit sample window around the earliest list match. | Copy rule evaluator |
| Aphorism match ledger | Holds counts of contrast pairs and rebuttal pairs plus the first trimmed match up to 80 UTF-16 units. | Copy rule evaluator |
| Theater phrase match | Holds the first matched head word from the closed 27-word list and the quoted phrase snippet. | Copy rule evaluator |
| Em-dash measurement | Holds decoded prose dash count, removed choice lines and lone-dash cells, separator count, scan limit state, and UTF-16 length. | Surface extractor |
| Prose rule outcome | Reports rule identifier, severity (`warning` or `advisory`), status (`pass`, `fail`, `advisory`, `unknown`), measurements, and reason. | Copy rule evaluator |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Marketing buzzword detection flags one or more matches from the closed 29-phrase list in list tie-break order. |
| L2 | Conservation | Aphoristic cadence flags at three or more contrast or rebuttal constructions and passes at two or fewer. |
| L3 | Bound | Theater slop phrase advises only on the first match whose head word belongs to the closed 27-word list. |
| L4 | Conservation | Em-dash overuse completes static source entity decoding and live Wasm separator parity at the 8-dash and 500-unit boundaries. |
| L5 | Atomicity | Incomplete text capture or capped separator collection returns `unknown` with an explicit reason instead of passing silently. |

## Scenarios

```gherkin
Feature: Prose and copy pattern checks

  Rule: Marketing buzzword detection flags one or more matches from the closed 29-phrase list in list tie-break order

    Scenario: Pass body copy with zero closed-list buzzwords or substring-only words
      Given extracted body copy that contains no phrase from the closed 29-item buzzword list
      When I evaluate marketing-buzzword on server, browser, HTML, and SVG captures
      Then the rule returns status pass with severity warning and zero findings

    Scenario: Flag one or more closed-list buzzword matches with earliest list-order sample
      Given extracted body copy that contains a later text phrase first and an earlier list phrase second
      When I evaluate marketing-buzzword with case-insensitive non-overlapping scanning
      Then the rule returns status fail with severity warning and one page finding
      And the finding reports the total match count and the 12-unit sample around the earliest list phrase

    Scenario: Treat exactly one non-overlapping match as the minimum failure boundary
      Given extracted body copy with one instance of a closed-list buzzword phrase
      When I evaluate marketing-buzzword
      Then the rule returns status fail with match count one

  Rule: Aphoristic cadence flags at three or more contrast or rebuttal constructions and passes at two or fewer

    Scenario: Pass ordinary prose and copy with at most two aphoristic constructions
      Given body copy that contains two matching contrast or rebuttal sentence pairs
      When I evaluate aphoristic-cadence
      Then the rule returns status pass with severity warning and zero findings

    Scenario: Flag three or more aphoristic constructions with Pattern A sample priority
      Given body copy that contains two short-rebuttal pairs followed by one contrast pair
      When I evaluate aphoristic-cadence
      Then the rule returns status fail with severity warning and match count three
      And the finding sample uses the contrast match capped at 80 UTF-16 units

  Rule: Theater slop phrase advises only on the first match whose head word belongs to the closed 27-word list

    Scenario: Pass literal theater references outside the closed 27-word list
      Given body copy that contains "official theater" and zero closed-list head words
      When I evaluate theater-slop-phrase on server, browser, HTML, and SVG surfaces
      Then the rule returns status pass with zero findings

    Scenario: Advise on the first closed-list head word before theater
      Given body copy that contains "official theater" followed by "security theater" and "compliance theater"
      When I evaluate theater-slop-phrase
      Then the rule returns status advisory with severity advisory and one finding
      And the finding reports head word "security" and snippet "\"security theater\""

  Rule: Em-dash overuse completes static source entity decoding and live Wasm separator parity at the 8-dash and 500-unit boundaries

    Scenario: Decode static source entities and ignore table hyphen rules
      Given static HTML and SVG files containing named and numeric em-dash entities, Chinese double dashes, and table hyphen rules
      When I evaluate em-dash-overuse across static source and live Wasm surfaces
      Then both surfaces decode entities, count each Chinese double dash once, ignore horizontal rules, and subtract qualifying separators
      And a document with seven adjusted dashes passes

    Scenario: Advise at the eight-dash and 500-unit density boundary and pass above it
      Given one snapshot with eight adjusted dashes across 4000 UTF-16 units and another across 4001 UTF-16 units
      When I evaluate em-dash-overuse on both snapshots
      Then the 4000-unit snapshot returns status advisory with count eight
      And the 4001-unit snapshot returns status pass

  Rule: Incomplete text capture or capped separator collection returns unknown with an explicit reason instead of passing silently

    Scenario: Return unknown when separator scan limits stop list collection
      Given a live browser or Wasm capture where list items exceed the configured separator scan limit
      When I evaluate em-dash-overuse on that partial capture
      Then the rule returns status unknown rather than pass or advisory
      And the outcome names the separator scan limit that stopped collection

    Scenario: Return unknown when body text extraction fails or is truncated
      Given a capture whose body copy extraction failed or exceeded its text cap before completion
      When I evaluate marketing-buzzword, aphoristic-cadence, theater-slop-phrase, or em-dash-overuse
      Then the rule returns status unknown with the capture failure or cap reason
```

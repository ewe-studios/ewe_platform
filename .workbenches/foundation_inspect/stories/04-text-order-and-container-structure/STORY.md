---
status: completed
completed: 2026-12-24
---

# Evaluate text order and container structure

## Context

- **Copy pattern rules** scan rendered or authored text for repeated marketing phrases, contrast sentences, dismissive idioms, and dash saturation.
- **Structural text rules** examine document heading order and repeated labels inside card containers.
- A **source surface** is a static HyperText Markup Language (HTML) or Scalable Vector Graphics (SVG) file inspected without a browser.
- **Footer identity** records the nearest enclosing authored footer element (`footer`, `contentinfo` landmark, or `#footer`).
- A **structural signature** describes the cleaned element path from a card container down to a descendant text node.
- A **snapshot** stores immutable observations from one application state or source state.
- **WebAssembly (Wasm)** is the compiled form of the inspection rule core that runs inside a browser.
- An **`unknown` result** reports missing or incomplete evidence and gives the reason.
- A **`not-applicable` result** reports that a rule has no meaning on the inspected surface and gives the reason.

## Rust runtime

The confirmed asynchronous Rust runtime is `Valtron`, confirmed by the owner on 23 December 2026.
Asynchronous Rust tests use `#[valtron::test]`.

## Goal

[Inspect the running interface](../../GOAL.md).

## Outcome

As an application author, I inspect body copy across server responses, live browsers, static HTML files, and static SVG files.
I complete static source capture and Wasm parity for `em-dash-overuse` and source heading capture for `skipped-heading`.
I detect marketing buzzwords, aphoristic cadences, theater slop phrases, and repeated container text with deterministic rules.
I receive explicit `unknown` or `not-applicable` outcomes whenever scan caps stop collection or a surface lacks container structure.

## Example

I run the inspector against a static HTML marketing page and a live browser page.
The prose rules catch a buzzword phrase, three contrast aphorisms, and a dismissive "security theater" phrase.
They also decode HTML em-dash entities in static source and subtract list-separator dashes in complete browser scans.

When a separator scan reaches its configured item limit, the evaluator returns `unknown` instead of guessing.
When a card container shows "Learn more" in three distinct structural slots, the container rule raises one warning.
When a main section jumps from `h1` to `h3`, the outline rule reports the missing `h2`, while one entry jump into a footer passes.

## Activities and narratives

### Activity 1: Inspect prose and copy patterns across source and live surfaces

1. I scan stripped HTML, SVG, and live rendered body text for the 29 closed marketing buzzword phrases.
2. I count "Not a X. Y." and "X. No/Just Y." sentence pairs and raise a warning at three or more matches.
3. I match `theater` preceded by one of 27 closed head words and return the first advisory match.
4. I complete source entity decoding and live Wasm parity for `em-dash-overuse` with explicit separator scan limits.
5. I return `unknown` with the stopping limit when separator evidence or text capture is incomplete.

### Activity 2: Inspect container repetition and heading outline order

1. I identify visible card-like containers outside navigation, table, menu, and hidden regions.
2. I group short descendant text by structural class path and report three occurrences across three distinct paths.
3. I complete source heading capture with authored offsets and nearest footer identity for `skipped-heading`.
4. I evaluate heading jumps against the footer transition rule and preserve replay parity across snapshots.
5. I return `not-applicable` with a clear reason when evaluating HTML container or numbered heading rules on SVG or native surfaces.

## Features

- [Prose and copy pattern checks](features/01-prose-and-copy-pattern-checks.md)
- [Structural text and outline checks](features/02-structural-text-and-outline-checks.md)

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Research approval | during-writing | Confirm owner approval for every research note before planning. |
| 02 | Documentation and style check | during-writing | Verify links, domain language, and Simplified Technical English (STE). |
| 03 | Scenario parity | after-feature | Verify every scenario maps to one named host test on each platform. |
| 04 | Specification lock | after-feature | Freeze confirmed features, plans, and executable specifications together. |
| 05 | Text and structure validation | after-story | Prove copy, container, and outline parity across source, native, and Wasm surfaces. |

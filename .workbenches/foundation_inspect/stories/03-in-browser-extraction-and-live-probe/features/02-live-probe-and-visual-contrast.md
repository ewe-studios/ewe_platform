# Feature: Live probe and visual contrast

## Context

A **live probe** inspects live Document Object Model (DOM) elements on demand through an isolated integer handle registry.
A **fixpoint loop** runs rule evaluation repeatedly and answers new probe queries until zero unresolved queries remain.
**Visual contrast** measures readable contrast by loading images and reading real canvas pixels behind text.
**Cross-Origin Resource Sharing (CORS)** governs whether a browser script may read stylesheets or pixel data from another origin.
An **`unknown` reason** explicitly records missing or blocked browser evidence so rules never pass or fail by guessing.
See [Story 03](../STORY.md).

## Domain models

- **Handle registry**: Keyed by `registry_id` for one active scan. Maps live elements to positive integer handles while reserving zero for null and a dedicated sentinel for invalid selectors. Clears cleanly between scans.
- **Hit-test record**: Keyed by `(scan_id, round_index, viewport_x, viewport_y)`. Stores topmost element identity, ordered hit stack, and resolution status during fixpoint rounds.
- **Visual sample**: Keyed by `(scan_id, candidate_point_id)`. Stores Red Green Blue Alpha (RGBA) channels, composite opacity flag, source kind, and either resolved status or an explicit `unknown` reason.
- **Cross-origin refusal**: Identified by `refusal_id` for one scan. Records blocked boundary kind (`frame`, `stylesheet`, or `image`), target origin, and the explicit `unknown` reason. Immutable record.

See [Data models for live probe and visual contrast](../plans/data-models/02-live-probe-and-visual-contrast.md).

## Scenarios

```gherkin
Feature: Live probe and visual contrast

  Rule: The live probe indexes captured elements through an isolated integer handle registry

    Scenario: Issue deterministic integer handles and reset them cleanly between scans
      Given a captured page contains live elements referenced during inspection
      When the live probe interns elements and caches computed styles for a scan
      Then each non-null element receives a unique positive integer handle
      And resetting the registry clears prior handles before the next scan begins

    Scenario: Return a sentinel error when a probe selector is invalid
      Given an active live probe registry on a loaded page
      When a caller sends an invalid selector query to the live probe
      Then the probe catches the selector failure and returns the dedicated error sentinel
      And existing probe handles and cached styles remain intact

  Rule: Follow-up probe queries resolve hit tests, linked stylesheets, and last-word geometry to a fixpoint

    Scenario: Answer hit-test and last-word queries across rounds until rules reach a fixpoint
      Given an initial page snapshot leaves occlusion hit tests or prose tail geometry unresolved
      When the evaluator sends follow-up hit-test and last-word queries to the live probe
      Then the probe returns top hits, hit stacks, and last-word rectangles mapped to snapshot identities
      And rules re-run with the new facts until zero unresolved probe queries remain

    Scenario: Read readable linked stylesheets and filter rules against live host matches
      Given a page links a readable stylesheet with matching rules, unused selectors, and container queries
      When the live probe collects linked stylesheet text
      Then the probe includes only rules that match live elements and apply in current container state
      And temporary probe properties are removed immediately after checking rule application

  Rule: Visual-contrast measurement reads real image and canvas pixels over backgrounds and gradients

    Scenario: Sample pixel contrast across images, canvases, gradients, and translucent layers
      Given text sits over an image, a canvas, or a gradient with translucent layers
      When the visual-contrast pass prepares candidate points and samples the paint stack
      Then the pixel adapter draws each drawable onto a canvas and reads Red Green Blue Alpha (RGBA) values
      And the evaluator composites translucent layers until an opaque background completes the stack

    Scenario: Report missing canvas contexts and unreadable surfaces explicitly
      Given a visual-contrast candidate sits over unrasterizable vector artwork or lacks a canvas context
      When the visual-contrast pass evaluates that candidate point
      Then the pass records an explicit unresolved reason for the missing context or unreadable surface
      And the rule does not guess a background color

  Rule: Cross-origin frames and unpermitted cross-origin assets return unknown with explicit reasons

    Scenario: Refuse cross-origin frame reads explicitly as unknown
      Given a page embeds a cross-origin frame containing uninspectable child elements
      When the live probe or snapshot extractor reaches that frame boundary
      Then the probe stops at the top document and refuses to read inside the cross-origin frame
      And affected checks report unknown with a clear cross-origin frame reason

    Scenario: Report unknown when cross-origin images or stylesheets block read access
      Given a page loads a cross-origin stylesheet or an image without Cross-Origin Resource Sharing (CORS) permission
      When the probe reads linked stylesheets or samples image pixels
      Then the probe skips blocked stylesheet rules and catches canvas taint or load failures
      And affected rules report unknown with the blocked asset reason
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Intern probe handle | Entity | A rule query touches a live DOM element. | Assigns one positive integer handle and caches computed styles for the scan. |
| Answer follow-up queries | Behaviour | Snapshot evaluation requests missing hit tests, stylesheet text, or last-word boxes. | Queries the live page, maps results to snapshot identities, and feeds the fixpoint loop. |
| Sample visual pixels | Behaviour | A visual-contrast candidate requires background color evidence. | Loads permitted images, draws rasters onto cached canvases, and reads pixel values. |
| Report cross-origin block | Entity | A frame or asset enforces a cross-origin boundary without permission. | Stops without bypassing browser security and records `unknown` with a clear reason. |

## Scope

This feature owns the live probe handle registry, follow-up hit-test and stylesheet queries, fixpoint resolution, pixel sampling, and cross-origin refusal.
It runs against live page elements in either an in-page context or a content-script bridge.
It excludes initial full-tree snapshot serialization, presentation overlay rendering, and variant writeback.

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Handle registry | Maps live elements to positive integer handles for one scan while reserving zero for null. | Live probe |
| Hit-test record | Stores viewport coordinates, topmost hit element identity, and ordered hit stack identities. | Live probe |
| Visual sample | Holds RGBA pixel channels, opaque composite status, or an explicit unresolved reason. | Visual-contrast adapter |
| Cross-origin refusal | Records the blocked boundary kind (frame, stylesheet, or image) and the resulting `unknown` reason. | Live probe |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Freeze | The live probe indexes captured elements through an isolated integer handle registry. |
| L2 | Ordering | Follow-up probe queries resolve hit tests, linked stylesheets, and last-word geometry to a fixpoint. |
| L3 | Conservation | Visual-contrast measurement reads real image and canvas pixels over backgrounds and gradients. |
| L4 | Bound | Cross-origin frames and unpermitted cross-origin assets return unknown with explicit reasons. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Handle zero always represents null, and selector errors always return the dedicated sentinel value. |
| I2 | Follow-up hit-test and stylesheet queries terminate in a bounded fixpoint without mutating page layout. |
| I3 | Tainted canvases, missing contexts, and unreadable artwork never guess contrast colors. |
| I4 | Cross-origin frames are never traversed, and blocked cross-origin reads always report `unknown` with a reason. |

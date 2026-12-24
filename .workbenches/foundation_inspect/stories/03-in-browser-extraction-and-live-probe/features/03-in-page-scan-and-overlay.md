# Feature: In-page scan and presentation overlay

## Context

An **in-page scan interface** invokes rule evaluation on a live page and returns structured element groups and page-level findings.
A **presentation overlay** renders visual markers directly in the browser without modifying rule thresholds or finding counts.
A **spotlight** dims the viewport behind a rounded cutout around one targeted element to highlight a selected finding.
**Overlay isolation** guarantees that injected outlines, labels, banners, and styles never appear inside captured snapshots or pattern markup.
See [Story 03](../STORY.md).

## Domain models

- **Scan generation**: Keyed by `(scan_key, generation_number)`. Tracks scan mode (`synchronous` or `asynchronous`), page-level findings, and lifecycle state (`running`, `awaiting_visual`, `completed`, `superseded`, or `policy_blocked`).
- **Finding group**: Keyed by `(generation_number, target_element_key)`. Groups ordered element findings and active label index for cycling display. Receives asynchronous visual-contrast merges only while its generation stays current.
- **Overlay marker**: Identified by `marker_id` with a dedicated exclusion prefix. Represents an outline, cycling label, or page banner mounted in the document root or modal top layer. Transitions between visible, hidden, and removed.
- **Spotlight cutout**: Identified by `cutout_id` for one scan generation. Clips a full-viewport backdrop with an even-odd path around one target element. Follows overlay visibility and removal rules.

See [Data models for in-page scan and presentation overlay](../plans/data-models/03-in-page-scan-and-overlay.md).

## Scenarios

```gherkin
Feature: In-page scan and presentation overlay

  Rule: The in-page scan interface evaluates rules and returns structured finding groups

    Scenario: Return structured element groups and page-level findings from synchronous and asynchronous scans
      Given an active in-page scan interface on a loaded page with design defects
      When I trigger a synchronous scan or an asynchronous scan with visual-contrast sampling
      Then the scan returns structured finding groups keyed by element plus page-level findings
      And asynchronous visual-contrast findings merge into the matching element groups

    Scenario: Fence stale asynchronous results when a newer scan starts
      Given an asynchronous scan is still waiting on visual-contrast pixel samples
      When I start a newer scan on the same page before the earlier pass finishes
      Then the newer scan advances the scan generation and clears earlier overlays
      And stale results from the earlier scan are dropped without rendering or posting

    Scenario: Report a clear policy error when strict page rules block in-page evaluation
      Given a page enforces a strict Content Security Policy (CSP) that prevents in-page rule startup
      When a caller invokes any method on the in-page scan interface
      Then the scan interface throws one clear policy-block error without mutating the page

  Rule: The optional presentation overlay renders outlines, labels, banner, and spotlight

    Scenario: Render outlines, cycling labels, a page banner, and a hover spotlight
      Given an in-page scan produces element findings and page-level findings
      When the presentation overlay renders those findings
      Then each flagged element receives an outline and a label that cycles when multiple findings overflow
      And page-level findings appear in a top banner while spotlighting highlights one selected target

    Scenario: Position overlays accurately inside fixed ancestors and modal top-layer dialogs
      Given a flagged element sits inside a fixed container or an open modal dialog
      When the presentation overlay places and updates the element outline
      Then the overlay mounts inside the active top-layer host and uses viewport coordinates
      And moving or closing the modal updates outline placement cleanly

  Rule: Presentation overlay nodes remain strictly excluded from rule measurements and raw captures

    Scenario: Strip presentation overlay nodes from raw document clones and pattern checks
      Given an active presentation overlay is currently mounted on the page
      When a caller captures raw document markup or runs a new snapshot capture
      Then the extractor excludes every presentation overlay node from element records and cloned markup
      And rule measurements return identical findings with and without the overlay mounted

  Rule: Toggling or removing the overlay restores the clean page without leftover state

    Scenario: Toggle overlay visibility off and back on without losing findings
      Given an active presentation overlay displays outlines and a page banner
      When the user toggles overlay visibility off and then toggles visibility back on
      Then toggling off hides the overlays while preserving the finding set
      And toggling back on displays the same overlays immediately

    Scenario: Remove the overlay completely and clear injected styles and listeners
      Given an active presentation overlay holds outlines, a banner, a spotlight backdrop, and event listeners
      When the caller runs full overlay removal
      Then the page removes all overlay elements, style sheets, hidden classes, and spotlight backdrops
      And zero overlay listeners or visual artifacts remain in the document
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Run in-page scan | Behaviour | A script or extension command starts a synchronous or asynchronous scan. | Evaluates rules, merges visual-contrast findings, and returns structured finding groups. |
| Render overlay | Behaviour | Findings arrive for visible elements or page-level rules. | Creates outlines, cycling labels, a top banner, and optional spotlight cutouts. |
| Exclude overlay nodes | Entity | Snapshot extraction or raw HyperText Markup Language (HTML) cloning runs while overlays exist. | Filters out every overlay element so rule inputs match the unannotated page. |
| Toggle or remove overlay | Behaviour | A caller hides or tears down the presentation overlay. | Hides markers or detaches all injected elements, styles, backdrops, and listeners. |

## Scope

This feature owns the in-page scan interface, scan generation fencing, presentation overlay rendering, top-layer positioning, overlay exclusion, and cleanup.
It consumes structured findings from rule evaluation and renders markers inside the active document.
It excludes rule scoring logic, offscreen extension messaging, and source-file writeback.

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Finding group | Pairs one target element with its ordered list of serialized rule findings. | Scan coordinator |
| Scan generation | Monotonic counter used to discard stale asynchronous visual and lazy-observer updates. | Scan coordinator |
| Overlay marker | Visual outline, label, or banner node tagged with a dedicated prefix for exclusion. | Presentation overlay |
| Spotlight cutout | Full-viewport backdrop clipped with an even-odd path around one target element. | Presentation overlay |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Ordering | The in-page scan interface evaluates rules and returns structured finding groups. |
| L2 | Linkage | The optional presentation overlay renders outlines, labels, banner, and spotlight. |
| L3 | Conservation | Presentation overlay nodes remain strictly excluded from rule measurements and raw captures. |
| L4 | Atomicity | Toggling or removing the overlay restores the clean page without leftover state. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Presentation overlay markup never enters captured page snapshots or pattern evaluation. |
| I2 | Stale asynchronous scan results from an earlier generation never overwrite or decorate a newer scan. |
| I3 | Full overlay removal leaves zero overlay nodes, style tags, or listeners behind in the page. |
| I4 | The presentation overlay never modifies rule thresholds or suppresses findings when toggled off. |

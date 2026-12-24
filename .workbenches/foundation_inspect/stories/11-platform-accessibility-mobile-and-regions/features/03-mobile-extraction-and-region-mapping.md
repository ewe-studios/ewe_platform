# Feature: Mobile extraction and structured region mapping

## Context

**Mobile extraction** captures iOS and Android interface evidence across three strict levels.
Level 1 records source declarations, Level 2 records accessibility or semantics trees, and Level 3 records rendered screenshots.
**Unique Device Identifier (UDID)** identifies a booted iOS Simulator unambiguously when multiple simulators run concurrently.
**Android Debug Bridge (ADB)** extracts Android Extensible Markup Language (XML) window hierarchies and device screenshots using an explicit device serial.
A **region map** defines named regions on an approved comp before plate production using stable identifiers, kinds, notes, and one coordinate form.
**Map inspection** generates overlays, exact crops, and masked reference comparison sheets in fresh output directories.
**Painted-material detection** flags code-kind regions (`text`, `control`, `chrome`) whose 64-by-64 pixel windows show continuous-tone shading and many off-segment colors.
**Portable Network Graphics (PNG)** stores extracted mobile screenshots and inspection crops.
See [Story 11](../STORY.md).

## Domain models

| Model | Purpose | Owner |
| --- | --- | --- |
| Mobile extraction record | Binds platform, explicit device ID, evidence level (1, 2, or 3), extraction command route, output path, and explicit limits. | Mobile extractor |
| Mobile tree node | Captures one node from an iOS accessibility tree or Android `uiautomator` / Compose semantics hierarchy with bounds and labels. | Mobile extractor |
| Region map document | Stores comp path, comp dimensions, regions input digest, inspection output directory, and unresolved geometry findings. | Region map inspector |
| Mapped region | Defines one region's stable ID, kind, note, single coordinate form, container linkage, and painted-material reading. | Region map inspector |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Classification | Mobile fact extraction separates Level 1 source declarations, Level 2 accessibility trees, and Level 3 rendered screenshots without promoting lower-level claims. |
| L2 | Bound | iOS and Android extraction uses explicit device identifiers, rejects native `detect` claims, returns `not-applicable` for web-only rules, and returns `unknown` when unavailable. |
| L3 | Uniqueness | Structured region maps assign each region one stable identifier, one valid kind, one coordinate form, explicit container separation, and fresh inspection artifacts. |
| L4 | Integrity | Region map measurement detects painted material inside code regions, refuses painted notes without explicit override, and keeps comp crops as reference-only evidence. |

## Scenarios

```gherkin
Feature: Mobile extraction and structured region mapping

  Rule: Mobile fact extraction separates Level 1 source declarations, Level 2 accessibility trees, and Level 3 rendered screenshots without promoting lower-level claims

    Scenario: Record each evidence level with its exact scope and limitations
      Given an iOS or Android application inspected across source code, runtime accessibility tree, and rendered screenshot
      When the mobile extractor collects Level 1, Level 2, and Level 3 artifacts
      Then Level 1 records only declared values, Level 2 records labels, roles, states, and frames, and Level 3 records single-frame pixels
      And a declared size, padding, or accessibility label never counts as proof of rendered pixels, contrast, or tap target size

  Rule: iOS and Android extraction uses explicit device identifiers, rejects native detect claims, returns not-applicable for web-only rules, and returns unknown when unavailable

    Scenario: Extract hierarchy and PNG screenshot on iOS Simulator and Android device using explicit target IDs
      Given a booted iOS Simulator selected by UDID and an attached Android target selected by ADB serial
      When I extract the accessibility or semantics tree and capture a rendered PNG screenshot on each platform
      Then iOS captures via Accessibility Inspector or UI test hierarchy and Simulator screenshot command using the UDID
      And Android captures via uiautomator dump or Compose semantics tree and ADB screencap using the serial

    Scenario: Return unknown when mobile targets are missing and not-applicable for web-only rules
      Given a mobile audit where no simulator, emulator, or readable source is available, alongside a web-only rule check
      When the mobile extractor evaluates applicability and evidence availability
      Then missing devices or trees return status "unknown" with limits recorded in notes
      And web-only rules or native detect attempts return "not-applicable" with a clear reason

  Rule: Structured region maps assign each region one stable identifier, one valid kind, one coordinate form, explicit container separation, and fresh inspection artifacts

    Scenario: Author and inspect a comp region map with independent regions and container separation
      Given an approved comp image gridded at 10 by 10 cells and a region map input
      When I validate region definitions and run map inspection into a fresh output directory
      Then each region uses a unique ID, valid kind, note, and exactly one of pixelBox, normalized box, or grid span
      And container regions reference children by parentId without replacing child crops or transferring approval
      And map inspection outputs an overlay, exact crops, comparison sheets of masked foreground boxes, and comp-derived markers

  Rule: Region map measurement detects painted material inside code regions, refuses painted notes without explicit override, and keeps comp crops as reference-only evidence

    Scenario: Detect painted material in code regions and refuse unflagged painted notes
      Given a region map containing a text, control, or chrome region whose pixels are continuous-tone painted artwork or whose note names painted material
      When region map measurement evaluates painted windows while skipping nested raster child boxes
      Then any code region whose 64-by-64 window meets the painted color and softness clauses receives flag "painted-pixels" for review
      And a painted-material note under a code kind is refused unless codeDrawn is explicitly true, and crops never ship as production assets
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Extract mobile facts | Behaviour | A check inspects an iOS or Android target at Level 1, 2, or 3. | Runs platform route with explicit UDID or serial, captures tree or PNG, and records strict limits. |
| Inspect region map | Behaviour | A comp-led build defines regions on an approved comp. | Validates single coordinate forms, writes fresh overlays and masked sheets, and reports geometry findings. |
| Detect painted material | Behaviour | Map measurement scans code regions and containers. | Skips owned raster boxes, evaluates 64-by-64 windows, and flags painted code or refuses painted notes. |

## Scope

This feature owns three-level mobile extraction routes (iOS, Android, React Native, Flutter) and structured comp region mapping with inspection and painted-material detection.
It excludes the 62 source catalog rule implementations, image-metric diff scoring, and shipping plate asset generation.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Level 1 source declarations never count as Level 2 tree proof or Level 3 rendered pixel proof. |
| I2 | Mobile runtime commands always disambiguate targets by UDID (iOS) or serial (Android) when multiple devices exist. |
| I3 | Every mapped region uses exactly one coordinate form and never transfers approval across container boundaries. |
| I4 | Map inspection outputs and comp crops are reference-only evidence and never ship as production assets. |

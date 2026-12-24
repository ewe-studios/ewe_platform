# Feature: Responsive accessibility, user preferences, and interaction checks

## Context

**Touch target sizing** verifies interactive control bounds and spacing against platform minimums using runtime bounds and hit tests.
**Text scaling** checks layout adaptation under user font-size settings such as Dynamic Type on iOS and `font_scale` on Android.
**Theme switching** verifies light and dark mode adaptation using semantic color tokens rather than hard-coded values or quick inverts.
**Reduced motion** checks that user motion preferences replace large slides or parallax with accessible crossfades or instant state changes.
**Interaction and performance checks** measure interaction area, rapid interaction, response time, startup and reload, resource use, sustained load, and runtime errors.
**Web Content Accessibility Guidelines (WCAG)** defines web target size (`24` by `24` Cascading Style Sheets (CSS) pixels minimum, `44` by `44` recommended).
**Human Interface Guidelines (HIG)** sets iOS targets at `44` by `44` points (pt) minimum.
**Material Design 3** sets Android targets at `48` by `48` density-independent pixels (dp) minimum with `8` dp spacing, and uses scale-independent pixels (sp) for text.
See [Story 11](../STORY.md).

## Domain models

| Model | Purpose | Owner |
| --- | --- | --- |
| Touch target measurement | Records runtime target bounds, spacing gap, native host unit, hit-test verification, and exception status. | Responsive auditor |
| Preference pass snapshot | Captures one combination of appearance mode, text scale setting, and reduced-motion flag with clipping and contrast findings. | Preference auditor |
| Interaction performance row | Stores one audited category, host condition, sample count, 95th-percentile and max timing, budget rule, verdict, and raw trace path. | Performance auditor |
| Reload cache diagnostic | Separates normal and hard reload evidence with cache source, status, policy, validators, byte counts, and loaded asset version. | Performance auditor |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Touch targets satisfy platform-specific minimum dimensions and spacing in native host units using runtime bounds and hit tests. |
| L2 | Conservation | Text scaling and light-to-dark theme switching preserve readable layouts, semantic color contrast, and zero clipped controls across tested settings. |
| L3 | Preservation | Reduced-motion preferences replace large spatial animations with accessible crossfades or instant transitions while keeping state feedback intact. |
| L4 | Traceability | Interaction and performance audits measure all seven user-impact categories against host budgets, separate reload cache paths, and mark unmeasured categories `unknown`. |

## Scenarios

```gherkin
Feature: Responsive accessibility, user preferences, and interaction checks

  Rule: Touch targets satisfy platform-specific minimum dimensions and spacing in native host units using runtime bounds and hit tests

    Scenario: Measure touch targets in distinct host units and verify center and edge hit tests
      Given interactive controls rendered on Web, iOS, and Android hosts
      When the responsive auditor measures runtime bounds and dispatches hit tests at centers, edges, and adjacent points
      Then Web targets enforce 24 by 24 CSS pixels minimum or 24-pixel circle spacing clearance, iOS enforces 44 by 44 points, and Android enforces 48 by 48 dp with 8 dp gap
      And CSS pixels, points, and density-independent pixels stay strictly separated and declared padding alone never counts as rendered proof

    Scenario: Verify touch gestures recover cleanly from cancellation and do not depend on mouse-only hover
      Given a touch-enabled slider, drag surface, or scrollable control strip
      When a synthesized touch gesture starts and then encounters cancellation, lost capture, or blur
      Then drag state resets cleanly without trapping page scroll or leaving stuck controls

  Rule: Text scaling and light-to-dark theme switching preserve readable layouts, semantic color contrast, and zero clipped controls across tested settings

    Scenario: Test enlarged text scaling without truncation or overlapping layouts
      Given a running interface tested at default scale and enlarged scale (such as Android font_scale 1.3 or large iOS Dynamic Type)
      When the preference auditor inspects layout frames and rendered screenshots at the enlarged scale
      Then text expands cleanly using Dynamic Type or scale-independent pixels without clipped labels or overlapping controls

    Scenario: Switch between light and dark appearances without hard-coded color failures or contrast drops
      Given an interface supporting light and dark appearances across Web, desktop, iOS, and Android
      When the preference auditor toggles appearance mode and captures each state
      Then semantic tokens and system colors update all surfaces, text, and shadows while preserving contrast ratios

  Rule: Reduced-motion preferences replace large spatial animations with accessible crossfades or instant transitions while keeping state feedback intact

    Scenario: Honor reduced-motion settings without breaking state updates or visual hierarchy
      Given an interface with animated transitions tested under prefers-reduced-motion, iOS Reduce Motion, or Android Remove Animations
      When the auditor triggers state changes and inspects transition behavior
      Then large parallax or sliding motion switches to crossfade or instant completion while state change and focus stay visible

  Rule: Interaction and performance audits measure all seven user-impact categories against host budgets, separate reload cache paths, and mark unmeasured categories unknown

    Scenario: Measure interaction budgets, rapid taps, and runtime errors with raw evidence paths
      Given a running browser or native interface with defined timing, rapid-input, resource, and error budgets
      When the performance auditor executes interaction area, rapid interaction, response time, startup and reload, resource, sustained load, and runtime error checks
      Then each category records sample size, 95th percentile, maximum, timeouts, user-visible impact, and raw value paths
      And rapid repeated input must persist the final requested selection even when timing meets budget

    Scenario: Separate cold, warm, normal reload, and hard reload cache diagnostics and mark unrun checks unknown
      Given a browser interface audited across cold start, warm reload, and hard reload conditions
      When a category lacks required runtime measurements or observes stale asset reuse
      Then normal and hard reloads report separate cache source, policy, validator, wire byte, and asset version rows
      And any category missing live measurements records status "unknown" instead of passing
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Measure touch targets | Behaviour | A responsive check inspects interactive controls on Web, iOS, or Android. | Reads runtime bounds in native units, tests center/edge hits, and evaluates spacing rules. |
| Audit user preferences | Behaviour | A check switches text scale, light/dark appearance, and reduced-motion settings. | Captures layout trees and frames per state and checks clipping, contrast, and motion fallback. |
| Audit interaction performance | Behaviour | A check tests responsiveness, rapid actions, startup/reload, resources, sustained load, and errors. | Evaluates measurements against host budgets, records raw traces, and marks missing data `unknown`. |

## Scope

This feature owns platform touch target bounds, gesture cancellation safety, text scaling, light/dark theming, reduced-motion checks, and interaction/performance auditing.
It operates outside the 62 source catalog rules and relies on live host drivers and preference toggles.
It excludes comp-diff pixel scoring, font-index matching, and static HyperText Markup Language (HTML) or Scalable Vector Graphics (SVG) rule scanning.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Host target units (`CSS px`, `pt`, `dp`) are never mixed or converted silently across platforms. |
| I2 | Declared source spacing never replaces runtime bounds or hit-test evidence for touch targets. |
| I3 | An interaction check fails when rapid input drops or misorders final state even if latency meets budget. |
| I4 | Missing performance measurements always yield `unknown`, never `pass`. |

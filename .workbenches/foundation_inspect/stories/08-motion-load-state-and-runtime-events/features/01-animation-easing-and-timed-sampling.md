# Feature: Animation easing and timed sampling

## Context

**Motion easing** governs how animated elements accelerate and decelerate over time in Cascading Style Sheets (CSS) rules and transitions.
**Bounce easing** (`bounce-easing`) advises against bounce, elastic, wobble, jiggle, or spring animation names, `animate-bounce` classes, and cubic-bezier curves with `y1` or `y2` outside `-0.1` to `1.1`.
**Pulse exemption** clears a bounce-named animation when all readable keyframes only scale between zero and one or fade without moving.
A **pulsing dot** (`pulsing-dot`) warns on elements sized `2` to `16` pixels (px) with aspect ratio at most `1.5`, a round border radius, and an infinite stationary `pulse`, `blink`, or `ping` animation.
A **blinking cursor** (`blinking-cursor`) is a browser-only advisory rule that reports infinite blinking glyph or block carets in the first `1200` px outside editable controls.
An **auto-scrolling marquee** (`marquee`) warns on `<marquee>` markup and infinite horizontal translations of at least `20` percent width that carry visitor content.
**HyperText Markup Language (HTML)** and **Scalable Vector Graphics (SVG)** provide static markup and style text without browser layout.
See [Story 08](../STORY.md).

## Domain models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Motion sample | Holds element tag, style classes, computed or declared animation names, timing functions, iteration counts, dimensions, radius, and viewport coordinates. | Surface observer |
| Keyframe behavior summary | Records whether named keyframes only scale or fade in place, toggle visibility, or translate horizontally by at least 20 percent. | Style analyzer |
| Caret candidate | Captures browser-only text glyph or block dimensions, fill or border presence, editable ancestry, and hero-region membership. | Browser observer |
| Marquee loop candidate | Pairs a selector or `<marquee>` tag with horizontal travel percentage and whether the target carries readable or visual content. | Style and browser analyzer |
| Motion rule finding | Reports rule identifier, severity (`advisory`, `warning`, or `error`), status (`pass`, `advisory`, `fail`, `unknown`, `not-applicable`), target selector, and reason. | Rule evaluator |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Bounce-easing reports bounce animation names, `animate-bounce` classes, and out-of-range cubic-bezier curves unless readable keyframes only pulse. |
| L2 | Bound | Pulsing-dot reports tiny round indicators running infinite stationary pulse animations and elevates landmark or first-viewport dots to errors. |
| L3 | Bound | Blinking-cursor operates on live browser views only and reports infinite blinking carets inside the first 1200 pixels outside editable regions. |
| L4 | Bound | Marquee reports `<marquee>` markup and infinite horizontal translations of at least 20 percent while filtering contentless browser ornaments. |
| L5 | Atomicity | Motion evaluation reports `unknown` or `not-applicable` with explicit reasons when keyframes, layout geometry, or native motion evidence are absent. |

## Scenarios

```gherkin
Feature: Animation easing and timed sampling

  Rule: Bounce-easing reports bounce animation names, animate-bounce classes, and out-of-range cubic-bezier curves unless readable keyframes only pulse

    Scenario: Flag bounce names, animate-bounce classes, and out-of-range cubic-bezier curves
      Given an element outside safe tags has a visible box at rest
      And the element uses an animation name matching bounce, elastic, wobble, jiggle, or spring, the class animate-bounce, or a cubic-bezier with y1 or y2 outside -0.1 to 1.1
      When I evaluate bounce-easing on a server, HTML, SVG, or browser snapshot
      Then the evaluator reports an advisory finding for each matching condition
      And safe tags or custom-property cubic-bezier declarations that cannot be resolved statically are skipped

    Scenario: Exempt a bounce-named animation when readable keyframes only pulse in place
      Given an element runs a bounce-named animation whose readable keyframes only scale between 0 and 1 or fade opacity without moving
      And another element runs a bounce-named animation whose keyframes translate or exceed end scale, or come from an unreadable cross-origin sheet
      When I evaluate bounce-easing with keyframe visibility
      Then the pulse-only animation passes under the pulse exemption
      And the translating, overshooting, or cross-origin animation keeps its advisory finding

  Rule: Pulsing-dot reports tiny round indicators running infinite stationary pulse animations and elevates landmark or first-viewport dots to errors

    Scenario: Flag tiny round pulsing CSS and Tailwind dots while allowing spinners, large cards, and finite animations
      Given a style rule or Tailwind class defines a 2 to 16 px element with aspect ratio at most 1.5 and round radius running an infinite pulse, blink, or ping animation
      And the page also includes a spinning 14 px circle, a 240 px breathing card, a 3 by 6 px waveform bar, and a finite 3-iteration pulse
      When I evaluate pulsing-dot with reduced-motion blocks stripped
      Then the tiny round infinite pulsing dot produces a finding
      And the spinner, large card, elongated bar, and finite animation pass

    Scenario: Elevate pulsing dots in header or navigation landmarks or the first 900 pixels to error severity
      Given a qualifying pulsing dot sits inside a header or nav landmark or has a browser page top at or below 900 px
      And a second qualifying pulsing dot sits in main body content below 900 px
      When I evaluate pulsing-dot
      Then the landmark or first-viewport dot reports with error severity
      And the body dot reports with warning severity

  Rule: Blinking-cursor operates on live browser views only and reports infinite blinking carets inside the first 1200 pixels outside editable regions

    Scenario: Flag decorative glyph and block carets in the first 1200 pixels and elevate hero carets to warning
      Given a live browser page renders a non-editable glyph cursor or filled or bordered block caret blinking infinitely within 1200 px of the top
      And a second decorative caret sits inside a header, nav, banner, navigation, or within 900 px of the top
      When I evaluate blinking-cursor on the browser surface
      Then the lower first-viewport caret reports as advisory and the hero caret elevates to warning

    Scenario: Exempt editable controls, below-fold carets, and round dots
      Given a blinking element sits inside an editable control or textbox role, sits below 1200 px, or has a round border radius at least 0.4 times its shortest side
      When I evaluate blinking-cursor on the live browser surface
      Then the editable, below-fold, and round-dot elements do not produce blinking-cursor findings

  Rule: Marquee reports `<marquee>` markup and infinite horizontal translations of at least 20 percent while filtering contentless browser ornaments

    Scenario: Flag marquee tags and infinite horizontal loops of at least 20 percent travel
      Given a page includes a marquee element or an infinite animation translating horizontally by at least 20 percent
      And a second keyframe combines a single horizontal translation percentage with scale or opacity
      When I evaluate marquee on server, HTML, SVG, or browser surfaces
      Then the marquee element and 20-percent infinite loop produce warning findings
      And the single-percentage scale or opacity animation is ignored

    Scenario: Filter contentless ornamental loops on live browser surfaces while keeping contentful tickers
      Given a live browser page runs an infinite 50-percent horizontal loop on an ornamental path and on a contentless pseudo-element sheen
      And the page also runs the same loop on a visible text strip and a text-generating pseudo-element ticker
      When I evaluate marquee on the browser surface
      Then the browser evaluator drops the contentless wave and sheen ornaments
      And it retains warning findings for the visible text strip and pseudo-element ticker

  Rule: Motion evaluation reports unknown or not-applicable with explicit reasons when keyframes, layout geometry, or native motion evidence are absent

    Scenario: Return unknown for blinking-cursor on static surfaces and retain unresolved cross-origin bounce findings
      Given a static server, HTML, or SVG file without live browser layout or keyframe resolution
      When I evaluate blinking-cursor on that static target
      Then the result status is unknown and states that blinking-cursor requires live browser layout and computed animations

    Scenario: Return not-applicable when blinking-cursor evaluates a native surface
      Given a native mobile source or view target without web caret semantics
      When I evaluate blinking-cursor on that target
      Then the result status is not-applicable and states that native controls supply platform carets
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Sample motion declarations | Behaviour | A caller inspects a document or running page for animation and transition rules. | Collects animation names, timing curves, iteration counts, dimensions, radii, and keyframe actions. |
| Evaluate easing and timed dots | Behaviour | The evaluator checks `bounce-easing` and `pulsing-dot`. | Applies safe-tag skips, cubic-bezier bounds, pulse-only exemptions, size-aspect-radius gates, and landmark upgrades. |
| Evaluate browser carets and marquees | Behaviour | The evaluator checks `blinking-cursor` and `marquee`. | Checks live caret geometry and editable exemptions, scores horizontal travel, and filters contentless browser ornaments. |

## Scope

This feature owns `bounce-easing`, `pulsing-dot`, `blinking-cursor`, and `marquee` across server, static HTML, static SVG, and live browser surfaces.
It owns keyframe pulse classification, visibility-toggle inspection, reduced-motion block stripping, landmark severity upgrades, and browser marquee content filtering.
It excludes static image source checks, uncaught load-time script exceptions, post-reveal visibility counting, and design-token allowlists.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | `bounce-easing` never exempts a bounce-named animation when keyframe declarations are unreadable or cross-origin. |
| I2 | `pulsing-dot` strips `prefers-reduced-motion: reduce` blocks before evaluating infinite animations and never matches boxes below 2 px or above 16 px. |
| I3 | `blinking-cursor` never runs on static server, HTML, or SVG inputs without returning `unknown`, and never flags controls inside editable or textbox ancestors. |
| I4 | `marquee` never drops a visitor-facing text or media ticker in browser mode and never reports a single-percentage transform paired with `scale()` or `opacity`. |

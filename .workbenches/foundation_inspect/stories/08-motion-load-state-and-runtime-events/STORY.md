---
status: completed
completed: 2026-12-24
---

# Measure motion, load state, and runtime events

## Context

- **Bounce easing** (`bounce-easing`) flags bounce, elastic, wobble, jiggle, or spring animation names, `animate-bounce` classes, and out-of-range cubic-bezier timing curves.
- A **pulsing dot** (`pulsing-dot`) is a tiny round indicator running an infinite stationary pulse, blink, or ping animation.
- A **blinking cursor** (`blinking-cursor`) is a decorative caret shape blinking indefinitely inside the first 1200 pixels (px) outside an editable region.
- A **marquee** (`marquee`) is a `<marquee>` element or an infinite horizontal translation of at least 20 percent width that moves readable or visual content.
- A **broken image** (`broken-image`) is a static `<img>` tag whose declared attributes supply no usable image source or dynamic binding.
- A **script error** (`script-error`) is an uncaught page or worker exception recorded during browser document load.
- **Content hidden at rest** (`content-hidden-at-rest`) measures whether at least 150 of 200 or more visible-eligible characters stay invisible after reveal handlers run.
- A **paint gate** skips elements whose box renders nothing visible at rest unless visibility toggles during animation.
- A **scroll probe** scrolls up to eight hidden text roots into view within a 5000-millisecond budget to verify reveal behavior.
- **HyperText Markup Language (HTML)** defines document structure, and **Scalable Vector Graphics (SVG)** defines vector markup.
- **Cascading Style Sheets (CSS)** defines visual rules, animations, and keyframes.
- **Live-only origin** marks runtime events such as load exceptions that cannot be re-executed from a static snapshot.

## Rust runtime

The confirmed asynchronous Rust runtime is `Valtron`, confirmed by the owner on 23 December 2026.
Asynchronous Rust tests use `#[valtron::test]`.

## Goal

[Inspect the running interface](../../GOAL.md).

## Outcome

As an application author, I detect motion antipatterns, missing static image attributes, uncaught load exceptions, and hidden post-reveal copy across static and live surfaces.
I receive clear exemptions for stationary pulse loaders, editable carets, contentless ornaments, closed containers, and scroll-driven reveals.
I distinguish replayable style and markup findings from live-only browser findings and get explicit `unknown` or `not-applicable` reasons when evidence is missing.

## Example

I inspect a landing page that uses an elastic button curve, a pulsing dot inside the header landmark, a decorative terminal caret, and a scrolling ticker.
On the browser surface, the pulsing dot in the header elevates to error severity, while an in-place scaling loader passes under the pulse exemption.
The blinking cursor fires in the hero terminal while a caret inside a text box passes, and the browser drops a contentless wave animation from marquee findings.

Next, I inspect a static HTML component with an `<img>` missing `src` and a Vue template using `:src`.
The static rule flags the missing `src` without issuing false errors on the dynamic binding.

Finally, I load the live application in a browser with an early error listener and a reveal check.
The load observer deduplicates uncaught script errors, tags ad-tech errors and React hydration codes as advisories, and caps each class at three.
After reveal handlers finish, the visibility check excludes closed drawers and unstarted sliders, probes hidden roots on scroll, and fails if over 30 percent of text stays hidden.

## Activities and narratives

### Activity 1: Evaluate animation easing and timed motion across static and live surfaces

1. I inspect style rules, keyframes, and computed motion properties for bounce names, `animate-bounce`, and out-of-range cubic-bezier curves.
2. I apply the pulse-only keyframe exemption when readable keyframes only scale or fade without moving.
3. I measure tiny round infinite pulsing dots across CSS and Tailwind classes and elevate header, navigation, or first-viewport dots to error severity.
4. I evaluate decorative blinking carets only in live browsers inside the first 1200 px and return `unknown` on static surfaces.
5. I detect `<marquee>` tags and infinite 20-percent horizontal translations while filtering contentless ornaments on the browser surface.

### Activity 2: Verify image sources, post-reveal visibility, and load-time script exceptions

1. I scan static HTML and SVG `<img>` attributes for missing, empty, or `#` sources while honoring framework dynamic bindings.
2. I attach the load exception listener before navigation, decode minified React invariants, classify ad-tech and interrupted-play advisories, and cap each class at three.
3. I measure direct text after reveal handlers, exclude non-visible containers and unstarted sliders, and run up to eight scroll probes within 5000 milliseconds.
4. I return `not-applicable` when `content-hidden-at-rest` is evaluated on static source or native surfaces without post-reveal browser state.

## Features

- [Animation easing and timed sampling](features/01-animation-easing-and-timed-sampling.md)
- [Asset loading, rest visibility, and runtime errors](features/02-asset-loading-rest-visibility-and-errors.md)

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Research approval | during-writing | Confirm owner approval for every research note before planning. |
| 02 | Documentation and style check | during-writing | Verify links, domain language, and Simplified Technical English (STE). |
| 03 | Scenario parity | after-feature | Verify every scenario maps to one named host test on each platform. |
| 04 | Specification lock | after-feature | Freeze confirmed features, plans, and executable specifications together. |
| 05 | Runtime motion and load validation | after-story | Prove easing, dot, cursor, marquee, broken-image, script-error, and visibility checks across surfaces. |

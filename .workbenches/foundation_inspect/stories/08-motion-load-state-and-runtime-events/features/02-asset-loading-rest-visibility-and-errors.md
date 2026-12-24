# Feature: Asset loading, rest visibility, and runtime errors

## Context

**Broken image** (`broken-image`) checks static HyperText Markup Language (HTML) and Scalable Vector Graphics (SVG) `<img>` tags for missing, empty, or `#` placeholder sources when no alternate source attribute or dynamic binding supplies an image.
**Script error** (`script-error`) is a browser-only rule that captures uncaught exceptions on the page and owned workers during load, decodes minified React invariants, separates third-party ad-tech and recoverable advisories from counted errors, and caps each class at three.
**Content hidden at rest** (`content-hidden-at-rest`) is a browser-only rule that measures direct 16-bit Unicode Transformation Format (UTF-16) text characters after reveal handlers finish and fails with error severity when at least `200` characters exist, at least `150` characters stay hidden, and the hidden share exceeds `30` percent.
**Excluded containers** omit hidden tags, `display: none`, `hidden`, `aria-hidden="true"`, `content-visibility: hidden`, closed drawers, dialogs, tabs, accordions, and boxes parked outside ancestor clips.
**Unstarted slider** removes text inside a carousel or slider container whose slides never painted text or media.
**Scroll probe** scrolls up to `8` largest hidden roots into view within `5000` milliseconds to see if scroll triggers reveal opacity.
**Live-only origin** marks runtime script errors that cannot be re-executed when replaying a saved snapshot.
See [Story 08](../STORY.md).

## Domain models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Image source candidate | Captures `<img>` tag window up to 8 kilobytes, normalized source attribute names, static values, and framework dynamic bindings. | Static observer |
| Page script error event | Holds truncated error message (up to 160 characters), decoded React invariant text, top stack frame URL and location, arrival order, error class, and vendor tag. | Browser load listener |
| Reveal visibility tally | Records counted UTF-16 character totals for visible, invisible, excluded, and unstarted-slider subtrees plus up to 3 hidden text samples. | Browser DOM observer |
| Hidden root scroll probe | Tracks up to 8 largest invisible root boxes scrolled into viewport center within 5000 milliseconds and whether each reveals on scroll. | Browser scroll prober |
| Runtime check verdict | Reports rule identity, status (`pass`, `advisory`, `fail`, `unknown`, `not-applicable`), severity, capped findings, and live-only or surface reason. | Rule evaluator |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Completeness | Broken-image reports static `<img>` tags lacking a usable source attribute or dynamic binding without claiming network load status. |
| L2 | Ordering | Script-error collects uncaught browser exceptions before navigation, decodes React invariants, classifies advisory classes, and caps each class at three. |
| L3 | Bound | Content-hidden-at-rest fails browser pages when at least 150 of 200 or more counted characters remain hidden above a 30 percent share after reveal handlers. |
| L4 | Atomicity | Runtime load and visibility checks preserve exact surface applicability and explicit reasons for uncollected or non-replayable evidence. |

## Scenarios

```gherkin
Feature: Asset loading, rest visibility, and runtime errors

  Rule: Broken-image reports static `<img>` tags lacking a usable source attribute or dynamic binding without claiming network load status

    Scenario: Flag img elements with missing, empty, or hash placeholder src and no alternate source attribute
      Given a static HTML, SVG, or server input contains an img tag with no src attribute, an empty src, or src equal to hash
      And another img tag carries a valid srcset, ngSrc, or data-src value
      When I evaluate broken-image on the static input
      Then the evaluator flags the missing, empty, and hash-placeholder img tags with warning severity
      And the img tag with a usable alternate source attribute passes

    Scenario: Honor dynamic template bindings and document that live HTTP 404 checks are excluded
      Given a static template in Svelte, Astro, Vue, JSX, TSX, or JS binds an img source through a shorthand, spread, or directive expression
      When I evaluate broken-image with that file extension
      Then the dynamically bound img tag passes static inspection
      And the check notes that network 404 responses on valid URLs are outside static broken-image detection

  Rule: Script-error collects uncaught browser exceptions before navigation, decodes React invariants, classifies advisory classes, and caps each class at three

    Scenario: Collect and deduplicate uncaught page and worker exceptions with message and URL caps
      Given a browser session attaches an exception listener before loading a page and its owned workers
      And the page throws repeated exceptions, an anonymous script error, and a syntax error
      When the page finishes loading and script-error collects up to 50 unique errors
      Then duplicate errors matching after normalizing promise prefixes are recorded once
      And each message and stack URL respects the 160-character cap with one-based line and column positions

    Scenario: Decode React invariants, classify advisory errors before counted errors, and cap each class at three
      Given captured browser errors include an ad-tech vendor error, a recoverable React hydration error (418, 419, 422, 423, or 425), an interrupted media play error, and four first-party errors
      When script-error classifies and caps the error stream
      Then ad-tech classification runs first and tags the vendor, followed by hydration and interrupted media advisories
      And each of the three classes keeps at most three findings in arrival order, leaving the page failed with error severity on the counted errors

    Scenario: Return unknown on static surfaces and mark script-error as a non-replayable live origin
      Given a server, static HTML, or static SVG target, or a replay request on a previously captured snapshot
      When script-error is evaluated or replayed
      Then static surfaces return unknown explaining that a live browser runtime is required
      And replay preserves the recorded finding origin without claiming fresh script execution

  Rule: Content-hidden-at-rest fails browser pages when at least 150 of 200 or more counted characters remain hidden above a 30 percent share after reveal handlers

    Scenario: Exclude closed containers, parked clips, and unstarted sliders while crediting scroll or animation opacity reveals
      Given a browser page finishes reveal handlers with a closed accordion or drawer, a box parked outside an overflow clip, an unstarted slider, and a scroll-timeline or active opacity reveal
      When I measure rest visibility across document body elements
      Then closed containers, parked clips, and excluded tags do not enter total or hidden character counts
      And unstarted slider text leaves both counts as a capture note while scroll-timeline and active opacity reveals count as visible

    Scenario: Probe up to eight largest hidden roots on scroll and fail only when all three character thresholds hold
      Given measured invisible text initially exceeds 30 percent of at least 200 counted characters and reaches 150 hidden characters
      When the scroll probe scrolls up to 8 largest hidden roots into view within 5000 milliseconds
      Then any root that reveals on scroll moves its text to visible unless a descendant stays at opacity 0.02 or less
      And the check fails with error severity only when remaining hidden text is at least 150 chars, total text is at least 200 chars, and hidden share exceeds 30 percent

    Scenario: Return not-applicable when content-hidden-at-rest runs on static or native surfaces
      Given a server, static HTML, SVG, or native target without post-reveal browser state
      When I evaluate content-hidden-at-rest
      Then the result status is not-applicable and states that live browser post-reveal measurement is required

  Rule: Runtime load and visibility checks preserve exact surface applicability and explicit reasons for uncollected or non-replayable evidence

    Scenario: Prevent missing runtime evidence from producing silent passes
      Given a browser capture lacks load-time error capture or fails to complete post-reveal visibility sampling
      When runtime rules evaluate that incomplete capture
      Then the evaluator reports unknown with the missing evidence reason instead of pass
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Scan static image sources | Behaviour | A caller inspects static HTML, SVG, or server markup. | Parses `<img>` tags up to 8 kilobytes and flags missing, empty, or `#` sources without dynamic bindings. |
| Capture load script errors | Behaviour | A browser session opens a target URL with load monitoring enabled. | Captures page and worker uncaught exceptions, decodes React codes, classifies advisories, and caps each class at three. |
| Measure post-reveal text visibility | Behaviour | A browser page settles after reveal handlers execute. | Classifies subtrees, runs up to 8 scroll probes within 5000 milliseconds, and evaluates the three hidden-text thresholds. |

## Scope

This feature owns `broken-image`, `script-error`, and `content-hidden-at-rest` across their declared surfaces.
It owns static attribute and framework-binding checks for `<img>`, load-time exception classification and capping, and post-reveal UTF-16 character visibility measurement with scroll probing.
It excludes live browser HTTP 404 image-load verification (not part of the static `broken-image` rule), motion easing rules, and design-token checks.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | `broken-image` never flags a dynamically bound template expression and never claims to verify live network image loading. |
| I2 | `script-error` always tests ad-tech vendor attribution before recoverable React hydration and interrupted media play advisories, and caps each class at 3 independently. |
| I3 | `content-hidden-at-rest` never treats closed containers, parked off-clip elements, or unstarted sliders as hidden page text, and never credits scroll-timeline or animation reveals when `visibility` is `hidden` or `collapse`. |
| I4 | Uncollected runtime exception streams or missing post-reveal browser state never produce a silent `pass`. |

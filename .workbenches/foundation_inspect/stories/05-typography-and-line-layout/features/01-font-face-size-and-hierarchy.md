# Feature: Font face, size, and hierarchy checks

## Context

**Primary font face** is the first font family in an element's stack that is not a Cascading Style Sheets (CSS) generic keyword.
**Overused font** (`overused-font`) warns when a page's primary face matches one of 17 overused faces outside brand-domain, share, CJK, and unloaded exemptions.
**Flat type hierarchy** (`flat-type-hierarchy`) warns when three or more settled role sizes lack any adjacent ratio of at least `1.25`.
**Italic serif display** (`italic-serif-display`) warns on an italic serif `h1` or `h2` at `48` pixels (px) or larger.
**Oversized primary heading** (`oversized-h1`) warns on an `h1` of 40 or more characters at `72` px or larger that dominates the viewport.
**Tiny body text** (`tiny-text`) warns on non-exempt body copy under `12` px.
**Undersized interface text** (`undersized-ui-text`) warns on functional text under `11` px or non-interactive smallprint under `10` px.
**Chinese, Japanese, Korean (CJK)**, **Scalable Vector Graphics (SVG)**, **HyperText Markup Language (HTML)**, and **Unicode Transformation Format, 16-bit (UTF-16)** units define script, surface, and length rules.
See [Story 05](../STORY.md) and [Data models](../plans/data-models/01-font-face-size-and-hierarchy.md).

## Domain models

| Model | Purpose | Controlled by |
| --- | --- | --- |
| Font stack observation | Holds normalized primary face, text element count, character share, CJK letter share, host domain, and face-load evidence. | Surface extractor |
| Role size sample | Holds element role (`h1` to `h6` or `body`), rounded font size in px, and numeric font weight for ladder settlement. | Surface extractor |
| Display headline record | Holds heading tag, font style, serif resolution, font size in px, UTF-16 text length, fold position, and viewport coverage ratios. | Surface extractor |
| Micro-text sample | Holds element tag, direct and total UTF-16 lengths, drawn font size in px (including SVG viewBox scale), role flags, and fine-print tier. | Surface extractor |
| Font and size outcome | Reports rule identifier, severity (`warning` or `advisory`), status (`pass`, `fail`, `advisory`, `unknown`, `not-applicable`), values, and reason. | Typography evaluator |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Overused font warns on the unique dominant primary face from the 17-face deny list when element count, 5 percent share, brand-domain, CJK, and load gates hold. |
| L2 | Conservation | Flat type hierarchy warns (or advises when weight separates roles by 200+) when three or more settled roles have a largest adjacent ratio below 1.25. |
| L3 | Bound | Italic serif display warns when an `h1` or `h2` (or its styled text descendant) sets italic serif text at 48 px or larger. |
| L4 | Bound | Oversized primary heading warns when an above-the-fold `h1` of 40 or more UTF-16 units at 72 px or larger meets viewport dominance or lacks box evidence. |
| L5 | Bound | Tiny text and undersized interface text enforce the 12 px body floor, 11 px functional floor, and 10 px smallprint floor within 0.1 px tolerance and exemptions. |
| L6 | Atomicity | Missing style, font-load, cascade, or SVG viewBox scaling evidence yields `unknown`, and inapplicable surfaces return `not-applicable`. |

## Scenarios

```gherkin
Feature: Font face, size, and hierarchy checks

  Rule: Overused font warns on the unique dominant primary face from the 17-face deny list when element count, 5 percent share, brand-domain, CJK, and load gates hold

    Scenario: Flag an overused loaded primary face with at least 20 elements and 5 percent share
      Given a browser page with 20 text elements where "Inter" is the unique top primary face at 60 percent character share on a non-brand domain
      When I evaluate overused-font with loaded face evidence
      Then the rule returns status fail with severity warning and reports "inter"

    Scenario: Stand down on ties, brand domains, low character share, or proven unloaded web fonts
      Given pages where the top two faces tie, "Roboto" runs on a Google domain, a deny-list face sets under 5 percent share, or a web font never drew
      When I evaluate overused-font across those pages
      Then each exempted page returns status pass

  Rule: Flat type hierarchy warns or advises when three or more settled roles have a largest adjacent ratio below 1.25

    Scenario: Flag a flat type ladder below 1.25 and pass at the 1.25 boundary
      Given one page with settled sizes body 16px, h2 16px, and h1 18px and a second page with body 16px, h2 20px, and h1 25px
      When I evaluate flat-type-hierarchy on both pages
      Then the first page fails with largest adjacent step 1.13
      And the second page passes at the 1.25 adjacent step boundary

    Scenario: Demote flat ladder to advisory when heading weights exceed body weight by 200
      Given a page with settled sizes body 16px, h2 16px, and h1 18px where 80 percent of headings sit at weight 600 above body weight 400
      When I evaluate flat-type-hierarchy
      Then the rule returns status advisory noting weight separation

  Rule: Italic serif display warns when an h1 or h2 sets italic serif text at 48 px or larger

    Scenario: Flag a 48px italic serif h1 and pass a 47px italic serif heading or roman serif
      Given one page with a 48px italic Fraunces h1 and a second page with a 47px italic Fraunces h1 and an 88px normal-style Fraunces h1
      When I evaluate italic-serif-display on both pages
      Then the 48px italic serif h1 fails with warning severity
      And both the 47px heading and roman heading pass

  Rule: Oversized primary heading warns when an above-the-fold h1 of 40 or more UTF-16 units at 72 px or larger meets viewport dominance or lacks box evidence

    Scenario: Flag an above-the-fold 72px h1 with 40 characters dominating the viewport and pass 39 characters or 71px
      Given a browser viewport showing a 72px h1 of 40 UTF-16 units covering 28 percent of viewport height and a second h1 with 39 UTF-16 units or 71px size
      When I evaluate oversized-h1 on both headings
      Then the 40-character 72px heading fails with warning severity
      And the 39-character and 71px headings pass

  Rule: Tiny text and undersized interface text enforce the 12 px body floor, 11 px functional floor, and 10 px smallprint floor

    Scenario: Flag 11.9px body prose while passing 12px prose and uppercase labels
      Given a paragraph of 30 characters at 11.9px, a paragraph at 12px, and a 10px uppercase label
      When I evaluate tiny-text
      Then the 11.9px paragraph fails with warning severity
      And the 12px paragraph and uppercase label pass

    Scenario: Enforce 10.9px functional and 9.9px smallprint thresholds within 0.1px tolerance
      Given a 10.9px navigation link, a 9.9px non-interactive footer legal note, and a 10.0px non-interactive footer legal note
      When I evaluate undersized-ui-text
      Then the 10.9px navigation link and 9.9px footer legal note fail with warning severity
      And the 10.0px footer legal note passes

  Rule: Missing style, font-load, cascade, or SVG viewBox scaling evidence yields unknown, and inapplicable surfaces return not-applicable

    Scenario: Return unknown when server regex lacks cascade or static source cannot scale SVG viewBox text
      Given a server response evaluated for flat-type-hierarchy or a static HTML file containing SVG text evaluated for tiny-text
      When I evaluate those rules without full cascade or viewBox layout metrics
      Then the rule returns status unknown with the missing evidence reason

    Scenario: Return not-applicable on surfaces that lack typography semantics for the rule
      Given a standalone SVG asset evaluated for flat-type-hierarchy or overused-font
      When I evaluate those HTML-and-browser rules on the SVG surface
      Then the rule returns status not-applicable with a clear surface reason
```

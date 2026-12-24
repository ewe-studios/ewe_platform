# Feature: Leading, tracking, casing, and alignment checks

## Context

**Tracking** is letter spacing divided by font size in `em` units.
**Crushed letter spacing** (`extreme-negative-tracking`) warns when negative tracking falls below `-0.07em` on body text or `-0.09em` at `40` pixels (px) or larger.
**Wide tracking** (`wide-tracking`) warns when non-exempt body text exceeds `+0.05em` letter spacing.
**Tight leading** (`tight-leading`) warns when wrapped body text under `24` px sets a rounded line-height ratio below `1.3`.
**All-caps body text** (`all-caps-body`) warns when non-heading body text transforms `80` or more own characters to uppercase.
**Justified text** (`justified-text`) warns when unhyphenated multi-line `justify` text sits in a narrow column of `45` characters per line or fewer.
**Chinese, Japanese, Korean (CJK)**, **Unicode Transformation Format, 16-bit (UTF-16)**, and **HyperText Markup Language (HTML)** define script exemptions, string counts, and static surfaces.
See [Story 05](../STORY.md) and [Data models](../plans/data-models/02-leading-tracking-casing-and-alignment.md).

## Domain models

| Model | Purpose | Controlled by |
| --- | --- | --- |
| Tracking measurement | Holds font size in px, signed letter spacing in px, computed `em` ratio, direct and total UTF-16 lengths, label exemption flags, and CJK script ratio. | Surface extractor |
| Leading measurement | Holds element role, font size in px, line pitch in px, rounded two-decimal ratio, wrap line count, weight, and exemption flags. | Surface extractor |
| Casing run record | Holds element heading status, computed `text-transform`, and own trimmed UTF-16 text length. | Surface extractor |
| Justification column record | Holds `text-align`, effective `hyphens`, column measure in px, font size in px, estimated characters per line, line count, and word-space script flag. | Surface extractor |
| Spacing and alignment outcome | Reports rule identifier, severity (`warning` or `advisory`), status (`pass`, `fail`, `advisory`, `unknown`, `not-applicable`), values, and reason. | Typography evaluator |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Crushed letter spacing flags strict negative tracking below `-0.07em` (or `-0.09em` at 40 px and up) on non-CJK text. |
| L2 | Bound | Wide tracking flags body text above `0.05em` while exempting caps labels, single-line control labels, and CJK text. |
| L3 | Bound | Tight leading flags wrapped non-heading text under 24 px with rounded ratio below `1.3` minus lead-text, caps, code, and bold-title exemptions. |
| L4 | Conservation | All-caps body text flags non-heading uppercase runs of 80 or more own UTF-16 units and passes at 79 or fewer. |
| L5 | Bound | Justified text flags multi-line word-spaced `justify` columns at or below 45 estimated characters per line without `hyphens: auto`. |
| L6 | Atomicity | Missing resolved lengths, line heights, or column widths yield `unknown`, and unsupported surfaces return `not-applicable`. |

## Scenarios

```gherkin
Feature: Leading, tracking, casing, and alignment checks

  Rule: Crushed letter spacing flags strict negative tracking below -0.07em or -0.09em at 40 px and up on non-CJK text

    Scenario: Flag -0.08em at 16px and pass -0.07em at 16px or -0.08em at 40px
      Given a 16px paragraph at -0.08em, a 16px paragraph at -0.07em, and a 40px display heading at -0.08em
      When I evaluate extreme-negative-tracking
      Then only the 16px paragraph at -0.08em fails with warning severity
      And both boundary elements pass

    Scenario: Exempt mostly CJK text while flagging mixed text that stays mostly Latin
      Given a mostly CJK paragraph at -0.10em and a Latin sentence containing one CJK character at -0.10em
      When I evaluate extreme-negative-tracking
      Then the mostly CJK paragraph passes and the mostly Latin sentence fails

  Rule: Wide tracking flags body text above 0.05em while exempting caps labels, single-line control labels, and CJK text

    Scenario: Flag 0.06em lowercase body text and pass 0.05em or uppercase labels
      Given a lowercase paragraph at 0.06em, a lowercase paragraph at 0.05em, and an uppercase eyebrow label at 0.18em
      When I evaluate wide-tracking
      Then only the 0.06em lowercase paragraph fails with warning severity
      And the 0.05em paragraph and uppercase label pass

  Rule: Tight leading flags wrapped non-heading text under 24 px with rounded ratio below 1.3 minus exemptions

    Scenario: Flag 1.29 rounded line height on wrapped body text and pass 1.30 or exempt blocks
      Given a wrapped 16px paragraph over 50 characters with ratio 1.294, a second paragraph with ratio 1.296, and a two-line 600-weight bold title at ratio 1.15
      When I evaluate tight-leading
      Then the 1.294 paragraph fails as 1.29x while the 1.296 paragraph rounds to 1.30x and passes
      And the two-line bold title passes under its exemption

  Rule: All-caps body text flags non-heading uppercase runs of 80 or more own UTF-16 units

    Scenario: Flag an 80-character uppercase paragraph while passing 79 characters or an 80-character heading
      Given an uppercase paragraph of 80 own UTF-16 units, an uppercase paragraph of 79 own UTF-16 units, and an uppercase h2 of 80 units
      When I evaluate all-caps-body
      Then the 80-unit paragraph fails with warning severity
      And the 79-unit paragraph and uppercase heading pass

  Rule: Justified text flags multi-line word-spaced justify columns at or below 45 estimated characters per line without hyphens auto

    Scenario: Flag a 45-char-per-line unhyphenated column and pass 46 chars, hyphens auto, single-line, or Arabic text
      Given a two-line justified English paragraph at 45 chars per line without hyphens auto and paragraphs at 46 chars per line, with hyphens auto, on one line, or in Arabic
      When I evaluate justified-text
      Then only the 45-char-per-line multi-line English paragraph fails
      And the wide, hyphenated, single-line, and Arabic paragraphs pass

  Rule: Missing resolved lengths, line heights, or column widths yield unknown, and unsupported surfaces return not-applicable

    Scenario: Return unknown when declared width or line-height metrics cannot resolve on a static or partial capture
      Given a static HTML or server capture with percentage-only width or unresolvable relative line height for justified-text or tight-leading
      When I evaluate the rule without a resolved measure or line height
      Then the rule returns status unknown with the missing metric reason

    Scenario: Return not-applicable on an SVG-only or server regex surface without cascade metrics
      Given an SVG icon asset evaluated for all-caps-body or a server regex run for extreme-negative-tracking
      When I evaluate the rule on that unsupported surface
      Then the rule returns status not-applicable with a surface explanation
```

// SPDX-License-Identifier: Apache-2.0
// Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
// https://github.com/pbakaus/impeccable

import { checkResult } from "./runner.js";

function isHeading(heading) {
  return heading
    && typeof heading.identity === "string" && heading.identity.length > 0
    && Number.isInteger(heading.level) && heading.level >= 1 && heading.level <= 6
    && typeof heading.text === "string"
    && (heading.footer === null || typeof heading.footer === "string");
}

function headingText(text, limit) {
  return text.trim().replace(/\s+/gu, " ").slice(0, limit).replace(/[\ud800-\udfff]/gu, "\ufffd");
}

export class SkippedHeadingCheck {
  get id() { return "skipped-heading"; }
  get snapshotVersion() { return 1; }

  evaluate(snapshot, settings = {}) {
    const severity = "warning";
    const inputs = { heading_count: Array.isArray(snapshot.headings) ? snapshot.headings.length : null };
    if (snapshot.version !== this.snapshotVersion) {
      return checkResult(this.id, snapshot, "unknown", severity, [], inputs, ["Unsupported snapshot version."]);
    }
    if (["gpui", "android", "ios"].includes(snapshot.surface)) {
      return checkResult(this.id, snapshot, "unknown", severity, [], inputs, ["The ordered heading list is unavailable."]);
    }
    if (!["browser", "server", "html"].includes(snapshot.surface)) {
      return checkResult(this.id, snapshot, "not-applicable", severity, [], inputs,
        ["This surface has no numbered document outline."]);
    }
    if (!Array.isArray(snapshot.headings) || !snapshot.headings.every(isHeading)) {
      return checkResult(this.id, snapshot, "unknown", severity, [], inputs, ["The ordered heading list is unavailable."]);
    }

    const limit = settings.heading_text_limit_utf16 ?? 60;
    if (!Number.isInteger(limit) || limit < 0 || limit > 0xffffffff) {
      return checkResult(this.id, snapshot, "unknown", severity, [], inputs, ["The heading text limit is invalid."]);
    }

    const findings = [];
    let previous = null;
    let previousOpensFooter = false;
    for (const heading of snapshot.headings) {
      const opensFooter = heading.footer !== null && heading.footer !== previous?.footer;
      const intoFooter = heading.footer !== null && (opensFooter || previousOpensFooter);
      const skips = previous !== null && heading.level > previous.level + 1;
      if (skips && !intoFooter) {
        const missingLevel = previous.level + 1;
        const text = headingText(heading.text, limit);
        const previousText = headingText(previous.text, limit);
        findings.push({
          check: this.id,
          severity,
          message: `<h${previous.level}> "${previousText}" followed by <h${heading.level}> "${text}" (missing h${missingLevel})`,
          selector: `h${heading.level}`,
          target_identity: heading.identity,
          file: snapshot.surface === "html" ? snapshot.target : null,
          line: 0,
          snippet: text,
          values: { prevLevel: previous.level, level: heading.level, missingLevel },
          advisory: false,
        });
      }
      previousOpensFooter = opensFooter && previous !== null && !skips;
      previous = heading;
    }
    return checkResult(this.id, snapshot, findings.length ? "fail" : "pass", severity, findings, inputs);
  }
}

// SPDX-License-Identifier: Apache-2.0

export class CheckRunner {
  #evaluators;
  #core;

  constructor(evaluators, core = null) {
    this.#evaluators = new Map();
    for (const evaluator of evaluators) {
      if (this.#evaluators.has(evaluator.id)) {
        throw new TypeError(`Duplicate evaluator: ${evaluator.id}`);
      }
      this.#evaluators.set(evaluator.id, evaluator);
    }
    this.#core = core;
  }

  run(ruleId, snapshot, settings = {}) {
    const evaluator = this.#evaluators.get(ruleId);
    if (evaluator?.snapshotVersion === snapshot.version) {
      return evaluator.evaluate(snapshot, settings);
    }
    if (this.#core) {
      return this.#core.evaluate(ruleId, snapshot, settings);
    }
    return checkResult(ruleId, snapshot, "unknown", "warning", [], {},
      ["No evaluator supports this rule and snapshot version."]);
  }
}

export function checkResult(id, snapshot, status, severity, findings, inputs, reasons = []) {
  return {
    check: id,
    surface: snapshot.surface,
    target: snapshot.target,
    status,
    severity,
    findings,
    inputs,
    evidence: { document: snapshot.document ?? null },
    notes: [...(snapshot.notes ?? []), ...reasons],
  };
}

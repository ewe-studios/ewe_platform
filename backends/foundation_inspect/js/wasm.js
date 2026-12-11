// SPDX-License-Identifier: Apache-2.0

/** Evaluate recorded facts through an explicitly loaded Foundation Wasm runtime. */
export class WasmCheckCore {
  #runtime;

  constructor(runtime) {
    this.#runtime = runtime;
  }

  evaluate(rule, snapshot, settings = {}) {
    const { bridge, memory } = this.#runtime;
    const request = new TextEncoder().encode(JSON.stringify({ rule, snapshot, settings }));
    const input = memory.create(request.length);
    try {
      const output = memory.create(0);
      try {
        memory.write(input, request);
        const status = bridge.exports.foundation_inspect_evaluate(input, output);
        if (status !== 0) throw new Error(`Inspection core rejected the request: ${status}`);
        return JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(memory.get(output).bytes));
      } finally {
        memory.dispose(output);
      }
    } finally {
      memory.dispose(input);
    }
  }
}

(async () => {
  const start = performance.now();
  const { BrowserFacts, CheckRunner, SkippedHeadingCheck } = await import("/assets/index.js");
  const direct = new CheckRunner([new SkippedHeadingCheck()]);
  const directStartup = performance.now() - start;

  const beginWasm = performance.now();
  const { WasmCheckCore } = await import("/assets/wasm.js");
  const { WasmLoader } = await import("/assets/foundation-wasm.js");
  const loader = await new WasmLoader().loadURL("/assets/inspect.wasm");
  const compiled = new CheckRunner([], new WasmCheckCore(loader.runtime));
  const wasmStartup = performance.now() - beginWasm;
  const collector = new BrowserFacts(document);

  const fixtures = [];
  const captured = [];
  for (const count of [30, 3000]) {
    const content = document.createDocumentFragment();
    for (let i = 0; i < count; i++) {
      const heading = document.createElement(i % 4 === 3 ? "h4" : "h2");
      heading.textContent = "Account heading " + i;
      content.append(heading);
    }
    document.body.replaceChildren(content);
    const collect = performance.now();
    const snapshot = collector.capture({ target: "benchmark", facts: ["headings"] });
    const collection = performance.now() - collect;

    const id = "skipped-heading";
    const result = direct.run(id, snapshot);
    const coreResult = compiled.run(id, snapshot);
    const normalized = value => Object.fromEntries(Object.entries(value).sort());
    const parity = (left, right) => JSON.stringify(left, (key, value) =>
      value && typeof value === "object" && !Array.isArray(value) ? normalized(value) : value
    ) === JSON.stringify(right, (key, value) =>
      value && typeof value === "object" && !Array.isArray(value) ? normalized(value) : value
    );
    if (!parity(result, coreResult)) throw new Error("Benchmark evaluators disagree");

    for (let warmup = 0; warmup < 5; warmup++) {
      direct.run(id, snapshot);
      compiled.run(id, snapshot);
    }
    const directTimes = [];
    const wasmTimes = [];
    for (let sample = 0; sample < 30; sample++) {
      const beginDirect = performance.now();
      direct.run(id, snapshot);
      directTimes.push(performance.now() - beginDirect);
      const beginCompiled = performance.now();
      compiled.run(id, snapshot);
      wasmTimes.push(performance.now() - beginCompiled);
    }
    const summarize = samples => {
      const sorted = samples.toSorted((a, b) => a - b);
      return { median: (sorted[14] + sorted[15]) / 2, p95: sorted[28] };
    };
    const beginTransfer = performance.now();
    const encoded = new TextEncoder().encode(JSON.stringify(snapshot));
    const serialization = performance.now() - beginTransfer;
    captured.push(snapshot);
    fixtures.push({
      headings: count,
      samples: directTimes.length,
      collection_ms: collection,
      serialization_ms: serialization,
      snapshot_bytes: encoded.length,
      direct_ms: summarize(directTimes),
      wasm_ms: summarize(wasmTimes),
    });
  }

  const directModule = await fetch("/assets/skipped-heading.js");
  const compressed = directModule.body.pipeThrough(new CompressionStream("gzip"));
  const compressedBytes = (await new Response(compressed).arrayBuffer()).byteLength;
  globalThis.headingBenchmarkSnapshots = captured;
  return {
    browser: navigator.userAgent,
    device: { logical_threads: navigator.hardwareConcurrency, viewport: [innerWidth, innerHeight] },
    direct_startup_ms: directStartup,
    wasm_startup_ms: wasmStartup,
    direct_rule_gzip_bytes: compressedBytes,
    fixtures,
  };
})()

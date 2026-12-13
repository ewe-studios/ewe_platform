// The worker owns the resource. Only the elected browser tab creates a worker.
function workerMain() {
  let resource;
  let credit;
  self.onmessage = async ({ data }) => {
    try {
      if (data.kind === "init") {
        const module = await import(data.url);
        await module.default();
        resource = new module[data.adapter](data.options);
        self.postMessage({ kind: "ready" });
      } else if (data.kind === "release") {
        resource.release();
        self.postMessage({ kind: "released" });
      } else if (data.kind === "credit") {
        credit?.resolve(data.more);
      } else {
        const value = await resource.dispatch(data.body, row => {
          credit = Promise.withResolvers();
          self.postMessage({ kind: "row", value: row });
          return credit.promise;
        });
        self.postMessage({ kind: "done", value });
      }
    } catch (error) {
      const fatal = data.kind !== "run" || error instanceof WebAssembly.RuntimeError;
      self.postMessage({ kind: fatal ? "fatal" : "error", value: String(error) });
    }
  };
}

// Keep browser handles in their original realm. Rust owns scheduling and routing.
export function openBridge(path, adapter, options, notify) {
  const module = new URL(path, location.href);
  if (module.origin !== location.origin) throw new Error("Serve the worker on this origin.");
  const stop = new AbortController();
  const released = Promise.withResolvers();
  const started = Promise.withResolvers();
  let channel, worker;
  const failed = reason => {
    notify("fatal", String(reason));
    started.reject(reason);
    released.reject(reason);
  };
  async function lead() {
    const script = new Blob([`(${workerMain.toString()})();`], {type: "text/javascript"});
    const url = URL.createObjectURL(script);
    try {
      worker = new Worker(url, {type: "module"});
      worker.onerror = event => failed(event.message || "Worker failed.");
      worker.onmessageerror = () => failed("Cannot decode the worker reply.");
      worker.onmessage = ({data}) => {
        if (data.kind === "released") released.resolve();
        else if (data.kind === "fatal") failed(data.value);
        else notify(data.kind, data.value);
      };
      worker.postMessage({kind: "init", url: module.href, adapter, options});
      await released.promise;
    } finally {
      worker?.terminate();
      URL.revokeObjectURL(url);
    }
  }
  let term;
  if (options.name) {
    if (!navigator.locks || !navigator.storage?.getDirectory) {
      throw new Error("The browser cannot coordinate private file handles.");
    }
    const name = `foundation-db:worker:${adapter}:${options.name}`;
    channel = new BroadcastChannel(name);
    channel.onmessage = event => notify("channel", event.data);
    term = navigator.locks.request(name, {signal: stop.signal}, lead);
  } else {
    term = lead();
  }
  term.catch(error => {
    if (!stop.signal.aborted) {
      notify("fatal", String(error));
      started.reject(error);
    }
  });
  const timer = setTimeout(() => started.reject("Worker startup timed out."), options.startup_ms);
  return {
    ready() { return started.promise.finally(() => clearTimeout(timer)); },
    accept() { started.resolve(); },
    broadcast(message) { channel?.postMessage(message); },
    run(body) { worker.postMessage({kind: "run", body}); },
    credit(more) { worker.postMessage({kind: "credit", more}); },
    alarm(ms) {
      const id = setTimeout(() => notify("timeout", id), ms);
      return id;
    },
    release() { worker.postMessage({kind: "release"}); },
    async finish() {
      if (!worker) stop.abort();
      try { await term; }
      catch (error) { if (error !== stop.signal.reason) throw error; }
      finally { channel?.close(); }
    },
    abort() { stop.abort(); channel?.close(); released.resolve(); },
  };
}

"""Exercise production, tooling, and explicit module imports from an installed archive."""
import argparse
import functools
import http.server
import json
import os
import pathlib
import shutil
import subprocess
import tempfile
import threading

parser = argparse.ArgumentParser(__doc__)
parser.add_argument("archive", type=pathlib.Path)
parser.add_argument("--chrome", default=os.environ.get("CHROME") or shutil.which("google-chrome") or shutil.which("chromium") or "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
options = parser.parse_args()
archive = options.archive.resolve()
exercise = """
const mount = document.querySelector('output');
if (typeof createApp !== 'function' || typeof WasmLoader !== 'function') throw Error('Missing public export');
const runtime = {
  dispatcher: {setRawHandler() {}},
  callbacks: {invoke(id) {
    if (Number(id) !== 7) throw Error('Unexpected action');
    mount.textContent = 'Updated';
  }}
};
registerFrameApp(runtime, {document});
window.addEventListener('load', async () => {
  const assert = (condition, message) => { if (!condition) throw Error(message); };
  const tools = globalThis.toolsBundle === true;
  assert(('FoundationUiObservation' in globalThis) === tools, 'select the observation global by bundle');
  assert(('__primalTest' in globalThis) === tools, 'select the test global by bundle');
  assert(('FoundationUiInspection' in globalThis) === tools, 'select design inspection by bundle');
  if (tools) {
    const { BrowserFacts, CheckRunner, SkippedHeadingCheck } = FoundationUiInspection;
    const snapshot = new BrowserFacts(document).capture({facts: ['headings']});
    const result = new CheckRunner([new SkippedHeadingCheck()]).run('skipped-heading', snapshot);
    assert(result.findings[0]?.values.missingLevel === 3, 'inspect the live outline from the installed package');
  }
  if (!tools && !globalThis.statsModule) {
    document.querySelector('button').click();
    assert(mount.textContent === 'Updated', 'render the callback without statistics');
    assert(!('FoundationUiObservation' in globalThis), 'normal rendering installs no observer');
    document.body.dataset.verified = 'yes';
    return;
  }
  const {observeElements, waitForTextChange} = tools
    ? globalThis.FoundationUiObservation
    : await import(globalThis.statsModule);
  if (tools) assert(__primalTest.batchLayout(['output']).output.width > 0, 'measure with the test helper');
  const measured = () => observeElements(['output', '#missing']);
  const initial = measured();
  const before = initial.elements[0];
  assert(before.text === 'Initial' && before.bounds.width > 0 && before.bounds.height > 0,
         'measure visible output');
  assert(initial.elements[1] === null, 'report a missing element');

  const NativeObserver = window.MutationObserver;
  let opened = 0;
  let closed = 0;
  window.MutationObserver = class extends NativeObserver {
    observe(...args) { opened++; super.observe(...args); }
    disconnect() { closed++; super.disconnect(); }
  };
  try {
    document.querySelector('button').click();
    const markup = document.body.innerHTML;
    assert(await waitForTextChange('output', 'Initial') === 'Updated', 'observe an early update');
    assert(opened === 0 && closed === 0, 'an early update needs no observer');
    assert(await waitForTextChange('output', 'Updated', {timeoutMs: 5}) === null, 'report timeout');
    assert(opened === 1 && closed === 1, 'disconnect after timeout');
    assert(document.body.innerHTML === markup, 'do not write to the document');

    const pending = waitForTextChange('output', 'Updated', {timeoutMs: 100});
    mount.textContent = 'Later';
    assert(await pending === 'Later', 'observe an update after waiting');
    assert(opened === 2 && closed === 2, 'disconnect after an update');
    const after = measured();
    assert(after.document === initial.document && after.elements[0].identity === before.identity,
           'keep the original document and output identity');

    const replacement = mount.cloneNode(true);
    mount.replaceWith(replacement);
    assert(measured().elements[0].identity !== before.identity, 'detect a replaced element');
  } finally {
    window.MutationObserver = NativeObserver;
  }

  document.body.dataset.verified = 'yes';
});
"""
class Handler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        if self.path.endswith(".js"):
            self.server.scripts.append(self.path)
        super().do_GET()

with tempfile.TemporaryDirectory(prefix="ewe-npm-consumer-") as tmp:
    root = pathlib.Path(tmp)
    (root / "package.json").write_text(json.dumps({"private": True, "type": "module"}))
    subprocess.run(["npm", "install", "--offline", "--ignore-scripts", "--no-audit", "--no-fund", str(archive)], cwd=root, check=True)
    package = root / "node_modules/@ewe-studios/foundation-wasm-ui"
    assert (package / "ui/runtimes/foundation-ui-stats.js").is_file()
    assert (package / "bundle.min.js").stat().st_size < (package / "bundle.js").stat().st_size
    (root / "entry.js").write_text('import {WasmLoader, createApp, registerFrameApp} from "@ewe-studios/foundation-wasm-ui";\n' + exercise)
    (root / "stats-entry.js").write_text('export {observeElements, waitForTextChange} from "@ewe-studios/foundation-wasm-ui/foundation-ui-stats.js";\n')
    subprocess.run(["npx", "--yes", "esbuild@0.28.2", "entry.js", "--bundle", "--outfile=consumer.js"], cwd=root, check=True)
    subprocess.run(["npx", "--yes", "esbuild@0.28.2", "stats-entry.js", "--bundle", "--format=esm", "--outfile=stats-consumer.js"], cwd=root, check=True)
    shutil.copyfile(package / "ui/runtimes/foundation-ui-stats.js", root / "foundation-ui-stats.js")
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Handler, directory=tmp))
    worker = threading.Thread(target=server.serve_forever, daemon=True)
    worker.start()
    try:
        for filename in ["consumer.js", "bundle.js", "bundle.min.js", "bundle.tools.js"]:
            follow = ""
            if filename != "consumer.js":
                shutil.copyfile(package / filename, root / filename)
                follow = "<script>const {createApp, registerFrameApp} = FoundationUiBootstrap; const {WasmLoader} = FoundationWasmRuntime;" + exercise + "</script>"
            tools = filename == "bundle.tools.js"
            if filename != "consumer.js":
                source = (root / filename).read_text()
                assert ("FoundationUiObservation" in source) == tools
                assert ("__primalTest" in source) == tools
                assert ("FoundationUiInspection" in source) == tools
            for enable_stats in ((False,) if tools else (False, True)):
                stats_path = "/stats-consumer.js" if filename == "consumer.js" else "/foundation-ui-stats.js"
                opt_in = f"<script>globalThis.statsModule = {json.dumps(stats_path)}</script>" if enable_stats else ""
                if tools:
                    opt_in = "<script>globalThis.toolsBundle = true</script>"
                (root / "index.html").write_text(
                    '<body><h2>Accounts</h2><h4>Preferences</h4>'
                    '<button primal:onclick="callback-7">Update</button><output>Initial</output>'
                    f'{opt_in}<script src="{filename}"></script>{follow}</body>'
                )
                server.scripts = []
                with tempfile.TemporaryDirectory(dir=root) as profile:
                    run = subprocess.run([options.chrome, "--headless", "--disable-gpu", "--no-sandbox", "--disable-background-networking",
                                          "--user-data-dir=" + profile, "--virtual-time-budget=1000", "--dump-dom", "http://127.0.0.1:" + str(server.server_port)],
                                         capture_output=True, text=True, check=True, timeout=60)
                assert 'data-verified="yes"' in run.stdout, (filename, enable_stats, run.stderr)
                expected = ["/" + filename, stats_path] if enable_stats else ["/" + filename]
                assert server.scripts == expected, (filename, enable_stats, server.scripts)
                mode = "application with tools" if tools else "explicit statistics import" if enable_stats else "production startup without tooling"
                print(filename, "verified", mode)
    finally:
        server.shutdown()
        server.server_close()
        worker.join()

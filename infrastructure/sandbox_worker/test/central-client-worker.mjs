// See ../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md#check-the-central-worker-client-contract-locally.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFile, mkdtemp, readFile, realpath, rm, symlink, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const workerRoot = fileURLToPath(new URL("../", import.meta.url));
assert.ok(process.env.EWE_CENTRAL_CLIENT_FIXTURE_ROOT, "Set EWE_CENTRAL_CLIENT_FIXTURE_ROOT to a directory in the worktree");
assert.ok(process.env.EWE_WRANGLER_BIN, "Set EWE_WRANGLER_BIN to the pinned Wrangler executable");
const fixtureRoot = resolve(process.env.EWE_CENTRAL_CLIENT_FIXTURE_ROOT);
const require = createRequire(await realpath(process.env.EWE_WRANGLER_BIN));
const { Miniflare, convertV4MiniflareOptions } = require("miniflare");
const build = await mkdtemp(join(fixtureRoot, "central-client-"));
let worker;
try {
  const manifest = (await readFile(join(workerRoot, "Cargo.toml"), "utf8"))
    .replace("[dependencies]\n", `[dependencies]
foundation_db = { path = "../../backends/foundation_db", default-features = false, features = ["workers-rs"] }
`)
    .replace('[lib]\ncrate-type', '[lib]\npath = "fixture.rs"\ncrate-type')
    .replaceAll(/path = "(\.\.\/[^"]+)"/g, (_, path) => "path = " + JSON.stringify(resolve(workerRoot, path)));
  await writeFile(join(build, "Cargo.toml"), manifest);
  // Add the direct test dependency to the staged package only. Keep dependency versions locked.
  const sourceLock = await readFile(join(workerRoot, "Cargo.lock"), "utf8");
  const lock = sourceLock
    .replace(/(name = "sandbox_worker"\n[^[]*dependencies = \[[^\]]*"foundation_core",\n)/,
      '$1 "foundation_db",\n');
  assert.notEqual(lock, sourceLock, "The staged Worker lockfile must include the test dependency");
  await writeFile(join(build, "Cargo.lock"), lock);
  await copyFile(resolve(workerRoot, "../../rust-toolchain.toml"), join(build, "rust-toolchain.toml"));
  await copyFile(join(workerRoot, "tests/central_client_worker/fixture.rs"), join(build, "fixture.rs"));
  await symlink(await realpath(join(workerRoot, "target")), join(build, "target"), "dir");
  const modulesRoot = join(build, "build");
  execFileSync("worker-build", [
    "--release", "--no-opt", "--out-dir", modulesRoot, build, "--", "--locked",
    "--no-default-features", "--features",
    "foundation_sandbox/host-registry-do-sql,foundation_sandbox/testing",
  ], { cwd: workerRoot, stdio: "inherit" });
  worker = new Miniflare(convertV4MiniflareOptions({
    name: "central-client-fixture",
    compatibilityDate: "2026-05-12",
    modulesRoot,
    modules: [
      { type: "ESModule", path: join(modulesRoot, "index.js") },
      { type: "CompiledWasm", path: join(modulesRoot, "index_bg.wasm") },
    ],
    durableObjects: { CENTRAL: { className: "CentralClientFixture", useSQLite: true } },
    outboundService() {
      assert.fail("The central client fixture makes no external request");
    },
  }));
  const response = await worker.dispatchFetch("https://fixture.test/", {
    signal: AbortSignal.timeout(30_000),
  });
  assert.equal(response.status, 200, await response.clone().text());
  assert.deepEqual(await response.json(), {
    registered: 2,
    first_launches: 0,
    selected_launches: 1,
    remaining_routes: 0,
  });
  console.log("Workerd verifies separate host and credential stores, selected-plane creation, and cleanup.");
} finally {
  try {
    await worker?.dispose();
  } finally {
    await rm(build, { recursive: true, force: true });
  }
}

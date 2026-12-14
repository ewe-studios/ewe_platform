// See the local check in ../../../backends/foundation_sandbox/docs/guides/how-to-run-a-cloudflare-sandbox.md.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdtemp, readdir, realpath, rm, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { gunzipSync } from "node:zlib";

const { EWE_WRANGLER_BIN, EWE_WORKER_MODULE_DIR, EWE_CLASS_FIXTURE_BASE, DOCKER_HOST } = process.env;
assert.ok(EWE_WRANGLER_BIN && EWE_WORKER_MODULE_DIR && EWE_CLASS_FIXTURE_BASE);
assert.match(DOCKER_HOST, /^unix:\/\/.*\/\.kiri\/run\/docker\.sock$/);
const require = createRequire(await realpath(EWE_WRANGLER_BIN));
const { Miniflare, convertV4MiniflareOptions } = require("miniflare");
const modulesRoot = resolve(EWE_WORKER_MODULE_DIR);
const wasm = (await readdir(modulesRoot)).find((name) => name.endsWith(".wasm"));
assert.ok(wasm);
const docker = (...args) => execFileSync("docker", args, { encoding: "utf8" }).trim();
assert.equal(process.env.DOCKER_CONTEXT, "kiri");
assert.equal(docker("context", "inspect", "kiri", "--format", "{{.Endpoints.docker.Host}}"), DOCKER_HOST);
const dir = await mkdtemp(join(process.cwd(), ".sandbox-classes-"));
const replyFile = join(dir, "reply");
const service = "/ewe.sandbox.control.v1.SandboxService/";
const token = "local-class-fixture";
const archive = join(dir, "image.tar");
const tar = (name) => execFileSync("tar", ["-xOf", archive, name], { maxBuffer: 128 * 1024 * 1024 });
const sha = (bytes) => "sha256:" + createHash("sha256").update(bytes).digest("hex");
const images = [];
let runtime;
try {
  docker("image", "inspect", EWE_CLASS_FIXTURE_BASE);
  for (const reply of ["primary-fixture", "alternate-fixture"]) {
    const tag = `ewe-local-class-check:${process.pid}-${reply}`;
    const staging = docker("create", "--pull=never", "--platform", "linux/amd64", EWE_CLASS_FIXTURE_BASE);
    try {
      await writeFile(replyFile, reply + "\n");
      docker("cp", replyFile, `${staging}:/class-reply`);
      docker("commit", staging, tag);
    } finally {
      docker("container", "rm", staging);
    }
    docker("image", "save", "-o", archive, tag);
    const [saved] = JSON.parse(tar("manifest.json"));
    const config = tar(saved.Config);
    const configDigest = sha(config);
    assert.equal(docker("image", "inspect", "--format", "{{.Id}}", tag), configDigest);
    const { diff_ids: diffIds } = JSON.parse(config).rootfs;
    assert.equal(saved.Layers.length, diffIds.length);
    const layers = saved.Layers.map((layer, index) => {
      const bytes = tar(layer);
      const gzip = bytes[0] === 0x1f && bytes[1] === 0x8b;
      assert.equal(sha(gzip ? gunzipSync(bytes) : bytes), diffIds[index]);
      return {
        mediaType: gzip ? "application/vnd.oci.image.layer.v1.tar+gzip" : "application/vnd.oci.image.layer.v1.tar",
        size: bytes.length, digest: sha(bytes),
      };
    });
    const manifest = JSON.stringify({
      schemaVersion: 2, mediaType: "application/vnd.oci.image.manifest.v1+json",
      config: { mediaType: "application/vnd.oci.image.config.v1+json", size: config.length, digest: configDigest },
      layers,
    });
    images.push({ tag, pin: `ewe-local-class-check@${sha(manifest)}`, configDigest, reply });
  }
  assert.notEqual(images[0].pin, images[1].pin);
  runtime = new Miniflare(convertV4MiniflareOptions({
    name: "sandbox-class-fixture",
    compatibilityDate: "2026-05-12",
    compatibilityFlags: ["enable_request_signal"],
    modulesRoot,
    modules: [
      { type: "ESModule", path: resolve(modulesRoot, "index.js") },
      { type: "CompiledWasm", path: resolve(modulesRoot, wasm) },
    ],
    containerEngine: DOCKER_HOST,
    durableObjects: {
      SANDBOX: { className: "SandboxDo", useSQLite: true, container: { imageName: images[0].tag } },
      SANDBOX_ALTERNATE: { className: "AlternateSandboxDo", useSQLite: true, container: { imageName: images[1].tag } },
      SANDBOX_INDEX: { className: "SandboxIndexDo", useSQLite: true },
    },
    bindings: {
      SANDBOX_TOKEN: token,
      SANDBOX_PRIMARY_IMAGE: images[0].pin,
      SANDBOX_ALTERNATE_IMAGE: images[1].pin,
    },
    outboundService: () => { throw new Error("The fixture allows only local services."); },
  }));
  const ids = [];
  const create = (pin) => stream("Create", { spec: {
        driver: null, rootfs: { ContainerImage: pin }, root_mode: "overlay",
        vcpus: 1, memory_mib: 512, network: "none", dns: [], env: [], mounts: [],
        kernel: null, limits: {
          boot_timeout: 60000, shutdown_grace: 5000, rpc_timeout: 5000,
          max_message_bytes: 4194304, chunk_bytes: 65536, max_exec_sessions: 128,
          max_captured_output: 1048576, max_error_message: 65536, output_drain_timeout: 2000,
          upload_idle_timeout: 60000, input_retry_timeout: 30000, max_unpack_entries: 1000000,
          max_unpack_bytes: 17179869184, max_unpack_path_bytes: 4096,
        },
  } });
  try {
    await assert.rejects(create("ewe-local-class-check@sha256:" + "f".repeat(64)), /does not support this root file system/i);
    for (const image of [...images].reverse()) {
      const frames = await create(image.pin);
      const id = frames.find((message) => message.Created)?.Created.id;
      assert.ok(id, JSON.stringify(frames));
      ids.push(id);
      const containers = docker("ps", "--filter", `ancestor=${image.configDigest}`, "--format", "{{.ID}}");
      assert.ok(containers, `No running container for ${image.pin}`);
      const output = await stream("Exec", {
        sandbox_id: id, exec_id: "0000000000000001", argv: ["cat", "/class-reply"],
        env: [], cwd: null, stdin: false,
      });
      const stdout = output.flatMap(({ event }) => event?.Stdout ? [Buffer.from(event.Stdout.data, "base64")] : []);
      assert.equal(Buffer.concat(stdout).toString(), image.reply + "\n");
      assert.ok(output.some(({ event }) => event?.Exit?.code === 0));
      process.stdout.write(`${image.pin} ${image.reply}\n`);
    }
    assert.notEqual(ids[0], ids[1]);
  } finally {
    for (const id of ids) {
      const response = await runtime.dispatchFetch("http://local" + service + "Stop", {
        method: "POST",
        headers: { authorization: "Bearer " + token, "content-type": "application/json" },
        body: JSON.stringify({ sandbox_id: id }),
      });
      if (response.status !== 200) assert.fail(await response.text());
      await response.body?.cancel();
    }
  }
} finally {
  try {
    await runtime?.dispose();
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}

async function stream(method, body) {
  const message = Buffer.from(JSON.stringify(body));
  const head = Buffer.alloc(5);
  head.writeUInt32BE(message.length, 1);
  const response = await runtime.dispatchFetch("http://local" + service + method, {
    method: "POST",
    headers: { authorization: "Bearer " + token, "content-type": "application/connect+json",
      "connect-protocol-version": "1" },
    body: Buffer.concat([head, message]),
    signal: AbortSignal.timeout(120_000),
  });
  if (response.status !== 200) assert.fail(`${method} returned ${response.status}. ${await response.text()}`);
  let data = Buffer.from(await response.arrayBuffer());
  const messages = [];
  while (data.length >= 5) {
    const size = data.readUInt32BE(1);
    assert.ok(size <= data.length - 5);
    const value = JSON.parse(data.subarray(5, 5 + size));
    if (data[0] === 2) {
      assert.equal(size + 5, data.length);
      assert.equal(value.error, undefined, JSON.stringify(value));
      return messages;
    }
    messages.push(value);
    data = data.subarray(5 + size);
  }
  assert.fail("The response lacks its terminal frame.");
}

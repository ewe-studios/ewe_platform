import { createReadStream } from "node:fs";
import { access, readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { Readable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const directory = fileURLToPath(new URL(".", import.meta.url));
const { values: options } = parseArgs({
  options: {
    bind: { type: "string", default: "127.0.0.1" },
    port: { type: "string", default: "8080" },
    "wasm-dir": { type: "string" },
    "snapshot-endpoint": { type: "string" },
    "folder-depth": { type: "string" },
    "request-timeout-ms": { type: "string", default: "120000" },
  },
});

const wasmDir = resolve(options["wasm-dir"] ?? resolve(directory, "../../../.gallery-acceptance.local/pkg"));
const sqliteDir = resolve(directory, "node_modules/@sqlite.org/sqlite-wasm/dist");
const upstream = options["snapshot-endpoint"] ? new URL(options["snapshot-endpoint"]) : null;
if (upstream && !["http:", "https:"].includes(upstream.protocol)) {
  throw new Error("Use an HTTP snapshot endpoint.");
}
const timeout = Number(options["request-timeout-ms"]);
if (!Number.isSafeInteger(timeout) || timeout <= 0) throw new Error("Use a positive request timeout.");
const depthText = options["folder-depth"];
if (depthText !== undefined && (!/^\d+$/.test(depthText) || Number(depthText) > 4294967295)) {
  throw new Error("Use a non-negative folder depth within the unsigned 32-bit range.");
}
const settings = depthText === undefined ? "" : '<meta name="gallery-folder-depth" content="' + depthText + '">';

const [document, shell] = await Promise.all([
  readFile(resolve(directory, "index.html"), "utf8"),
  readFile(resolve(directory, "gallery.html"), "utf8"),
]);
const files = new Set(["gallery.html", "gallery.css", "app.js", "platform.js", "sqlite-worker.js"]);
const types = new Map([
  [".html", "text/html; charset=utf-8"],
  [".css", "text/css; charset=utf-8"],
  [".js", "text/javascript; charset=utf-8"],
  [".mjs", "text/javascript; charset=utf-8"],
  [".wasm", "application/wasm"],
]);

function answer(response, status, mime, data) {
  response.writeHead(status, { "Content-Type": mime });
  response.end(data);
}

async function sendFile(response, root, name) {
  const path = resolve(root, name);
  const contentType = types.get(extname(path));
  if (!contentType || !path.startsWith(root + sep)) {
    answer(response, 404, "text/plain", "File not found");
    return;
  }
  try {
    await access(path);
  } catch (error) {
    if (error.code !== "ENOENT") throw error;
    answer(response, 404, "text/plain", "File not found");
    return;
  }
  response.writeHead(200, { "Content-Type": contentType });
  await pipeline(createReadStream(path), response);
}

async function relay(request, response, location) {
  const headers = new Headers();
  if (request.headers["if-none-match"]) headers.set("If-None-Match", request.headers["if-none-match"]);
  const abort = new AbortController();
  response.once("close", () => abort.abort());
  const reply = await fetch(location, {
    headers,
    redirect: "error",
    signal: AbortSignal.any([abort.signal, AbortSignal.timeout(timeout)]),
  });
  if (!reply.ok) {
    await reply.body?.cancel();
    const validator = reply.headers.get("ETag");
    if (validator) response.setHeader("ETag", validator);
    response.writeHead(reply.status).end();
    return;
  }
  const responseHeaders = {};
  for (const header of ["content-type", "content-length", "etag", "last-modified"]) {
    const value = reply.headers.get(header);
    if (value && (header !== "content-length" || !reply.headers.has("content-encoding"))) {
      responseHeaders[header] = value;
    }
  }
  response.writeHead(reply.status, responseHeaders);
  if (reply.body) await pipeline(Readable.fromWeb(reply.body), response);
  else response.end();
}

async function route(request, response) {
  const url = new URL(request.url, "http://localhost");
  const path = decodeURIComponent(url.pathname);
  const method = request.method;
  if (method !== "GET") {
    response.setHeader("Allow", "GET");
    answer(response, 405, "text/plain", "Method not allowed");
    return;
  }

  if (path === "/") {
    const view = url.searchParams.get("mode") === "remote" ? shell : "";
    answer(response, 200, "text/html; charset=utf-8",
      document.replace("<!--gallery-settings-->", settings).replace("<!--gallery-shell-->", view));
  } else if (/^\/api\/gallery\/[\w.-]+\/snapshot$/.test(path)) {
    response.setHeader("Cache-Control", "no-store");
    if (upstream) await relay(request, response, upstream);
    else {
      const validator = '"gallery-empty"';
      response.setHeader("ETag", validator);
      if (request.headers["if-none-match"] === validator) response.writeHead(304).end();
      else answer(response, 200, "application/json", '{"images":[]}');
    }
  } else if (upstream && /^\/images\/[\w./-]+$/.test(path) && !path.split("/").includes("..")) {
    await relay(request, response, new URL(url.pathname + url.search, upstream.origin));
  } else if (path.startsWith("/pkg/")) {
    await sendFile(response, wasmDir, path.slice(5));
  } else if (path.startsWith("/sqlite/")) {
    await sendFile(response, sqliteDir, path.slice(8));
  } else if (files.has(path.slice(1))) {
    await sendFile(response, resolve(directory), path.slice(1));
  } else {
    answer(response, 404, "text/plain", "File not found");
  }
}

const server = createServer((request, response) => {
  response.setHeader("Cross-Origin-Opener-Policy", "same-origin");
  response.setHeader("Cross-Origin-Embedder-Policy", "require-corp");
  response.setHeader("Cross-Origin-Resource-Policy", "same-origin");
  response.setHeader("X-Content-Type-Options", "nosniff");
  route(request, response).catch((error) => {
    if (!response.headersSent) answer(response, 502, "text/plain", "Gallery service unavailable");
    else response.destroy(error);
  });
});

server.listen(Number(options.port), options.bind, () => {
  const { address, family, port } = server.address();
  const host = family === "IPv6" ? `[${address}]` : address;
  process.stdout.write(`http://${host}:${port}\n`);
});
